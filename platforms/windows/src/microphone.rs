// Native WinMM microphone capture, active only for a user-initiated test or Talk.
#![cfg(windows)]
use crate::{audio,debug_log};
use std::{cell::UnsafeCell,ffi::c_void,mem,ptr,sync::atomic::{AtomicBool,Ordering},time::{Duration,Instant}};
type Handle=*mut c_void;
const MAPPER:u32=u32::MAX;
const DONE:u32=1;
static FINISH:AtomicBool=AtomicBool::new(false);
pub fn reset_finish(){FINISH.store(false,Ordering::Relaxed);}
pub fn finish(){FINISH.store(true,Ordering::Relaxed);}
#[repr(C)]
struct Format{tag:u16,channels:u16,rate:u32,byte_rate:u32,align:u16,bits:u16,extra:u16}
#[repr(C)]
struct Header{data:*mut i16,length:u32,recorded:u32,user:usize,flags:u32,loops:u32,next:*mut Header,reserved:usize}
#[repr(C)]
struct Caps{mid:u16,pid:u16,version:u32,name:[u16;32],formats:u32,channels:u16,reserved:u16}
#[link(name="winmm")]
extern "system"{
    fn waveInGetNumDevs()->u32;
    fn waveInGetDevCapsW(id:usize,caps:*mut Caps,size:u32)->u32;
    fn waveInOpen(handle:*mut Handle,id:u32,format:*const Format,callback:usize,instance:usize,flags:u32)->u32;
    fn waveInGetID(handle:Handle,id:*mut u32)->u32;
    fn waveInPrepareHeader(handle:Handle,header:*mut Header,size:u32)->u32;
    fn waveInUnprepareHeader(handle:Handle,header:*mut Header,size:u32)->u32;
    fn waveInAddBuffer(handle:Handle,header:*mut Header,size:u32)->u32;
    fn waveInStart(handle:Handle)->u32;
    fn waveInReset(handle:Handle)->u32;
    fn waveInClose(handle:Handle)->u32;
    fn waveInGetErrorTextW(code:u32,text:*mut u16,len:u32)->u32;
}
#[link(name="kernel32")]
extern "system"{
    fn CreateEventW(attrs:Handle,manual:i32,initial:i32,name:*const u16)->Handle;
    fn WaitForSingleObject(handle:Handle,ms:u32)->u32;
    fn CloseHandle(handle:Handle)->i32;
}
fn check(code:u32,operation:&str)->Result<(),String>{
    if code==0{return Ok(());}
    let mut message=[0u16;256];
    unsafe{waveInGetErrorTextW(code,message.as_mut_ptr(),message.len() as u32);}
    let end=message.iter().position(|&x|x==0).unwrap_or(message.len());
    Err(format!("{operation} failed ({code}): {}",String::from_utf16_lossy(&message[..end])))
}
fn name(id:u32)->String{
    let mut c:Caps=unsafe{mem::zeroed()};
    if unsafe{waveInGetDevCapsW(id as usize,&mut c,mem::size_of::<Caps>() as u32)}!=0{return format!("Device {id}");}
    let end=c.name.iter().position(|&x|x==0).unwrap_or(c.name.len());
    String::from_utf16_lossy(&c.name[..end])
}
pub fn devices()->String{
    let n=unsafe{waveInGetNumDevs()};
    let mut lines=vec![format!("Recording devices: {n} (Windows mapper is used unless FULL_DIVE_MIC_DEVICE is set)")];
    for id in 0..n{lines.push(format!("{id}: {}",name(id)));}
    lines.join("\n")
}
struct Buffer{header:Box<UnsafeCell<Header>>,data:Box<[UnsafeCell<i16>]>,prepared:bool}
impl Buffer{
    fn new()->Self{
        let data:Box<[UnsafeCell<i16>]>=(0..audio::FRAME).map(|_|UnsafeCell::new(0i16)).collect::<Vec<_>>().into_boxed_slice();
        let header=Box::new(UnsafeCell::new(Header{data:data.as_ptr() as *mut i16,length:(audio::FRAME*2) as u32,
            recorded:0,user:0,flags:0,loops:0,next:ptr::null_mut(),reserved:0}));
        Self{header,data,prepared:false}
    }
    fn ptr(&self)->*mut Header{self.header.get()}
    fn done(&self)->bool{unsafe{ptr::read_volatile(ptr::addr_of!((*self.ptr()).flags))&DONE!=0}}
    fn copy_samples(&self)->Vec<i16>{
        let count=unsafe{ptr::read_volatile(ptr::addr_of!((*self.ptr()).recorded))} as usize/2;
        self.data.iter().take(count).map(|x|unsafe{ptr::read_volatile(x.get())}).collect()
    }
}
struct Recorder{handle:Handle,event:Handle,buffers:Vec<Buffer>}
impl Drop for Recorder{
    fn drop(&mut self){
        unsafe{
            let reset=waveInReset(self.handle);
            let mut release=reset==0;
            if release{
                for b in &self.buffers{if b.prepared&&waveInUnprepareHeader(self.handle,b.ptr(),mem::size_of::<Header>() as u32)!=0{release=false;}}
            }
            let closed=release&&waveInClose(self.handle)==0;
            if closed{CloseHandle(self.event);}
            else{
                // Never free driver-owned memory on a reset/unprepare failure.
                debug_log::event("microphone","Driver cleanup failed; retaining buffers until process exit");
                mem::forget(mem::take(&mut self.buffers));
            }
        }
    }
}
pub struct Capture {
    pub samples: Vec<i16>,
    pub detected_activity: bool,
    pub endpoint: bool,
    pub stopped: bool,
}
pub fn capture(progress:&mut dyn FnMut(&str,&str), adaptive:bool)->Result<Capture,String>{
    if FINISH.load(Ordering::Relaxed) {
        return Ok(Capture { samples:Vec::new(), detected_activity:false, endpoint:false, stopped:true });
    }
    let count=unsafe{waveInGetNumDevs()};
    if count==0{return Err("Windows reports no recording devices.".into());}
    let selected=match std::env::var("FULL_DIVE_MIC_DEVICE"){
        Ok(s)=>s.parse::<u32>().ok().filter(|n|*n<count).ok_or("Invalid FULL_DIVE_MIC_DEVICE. Run --mic-devices.")?,
        Err(_)=>MAPPER,
    };
    let seconds=std::env::var("FULL_DIVE_RECORD_SECONDS").ok().and_then(|v|v.parse::<u64>().ok()).filter(|n|(2..=20).contains(n)).unwrap_or(7);
    progress("starting","Opening native microphone. Wait for Speak now.");
    let event=unsafe{CreateEventW(ptr::null_mut(),0,0,ptr::null())};
    if event.is_null(){return Err("Could not create microphone event.".into());}
    let format=Format{tag:1,channels:1,rate:audio::RATE as u32,byte_rate:audio::RATE as u32*2,align:2,bits:16,extra:0};
    let mut handle=ptr::null_mut();
    let result=unsafe{waveInOpen(&mut handle,selected,&format,event as usize,0,0x00050000)};
    if let Err(e)=check(result,"Opening 16 kHz microphone"){unsafe{CloseHandle(event);}return Err(e);}
    let mut rec=Recorder{handle,event,buffers:Vec::new()};
    let mut id=MAPPER;
    let chosen=if unsafe{waveInGetID(handle,&mut id)}==0&&id!=MAPPER{format!("{id}: {}",name(id))}else{"Windows recording mapper".into()};
    let message=format!("Input: {chosen} | 16 kHz, mono, 16-bit PCM | {seconds}s window | adaptive={adaptive}");
    debug_log::event("microphone",&message);progress("diagnostic",&message);
    let size=mem::size_of::<Header>() as u32;
    for _ in 0..4{
        rec.buffers.push(Buffer::new());
        let b=rec.buffers.last_mut().unwrap();
        check(unsafe{waveInPrepareHeader(handle,b.ptr(),size)},"Prepare recording buffer")?;
        b.prepared=true;
        check(unsafe{waveInAddBuffer(handle,b.ptr(),size)},"Queue recording buffer")?;
    }
    check(unsafe{waveInStart(handle)},"Start microphone")?;
    let ready=if adaptive {format!("Speak now — {seconds}s to begin; then up to {seconds}s for the command.")}
        else {format!("Speak now — recording for up to {seconds}s.")};
    progress("capture_ready",&ready);
    let start=Instant::now();
    let mut samples=Vec::with_capacity(audio::RATE*seconds as usize);
    let mut budget=full_dive_core::listening::CaptureBudget::new(seconds);
    let mut last_log=Instant::now();
    let mut last_data=Instant::now();
    let mut next=0;
    let mut detector=full_dive_core::listening::EndpointDetector::default();
    let mut endpoint=false;
    'capture: while start.elapsed()<Duration::from_millis(budget.deadline_ms())&&!FINISH.load(Ordering::Relaxed){
        let wait=unsafe{WaitForSingleObject(event,100)};
        if wait==0xffffffff{return Err("Microphone event wait failed.".into());}
        // Buffers were queued in order; process them in recording order.
        while rec.buffers[next].done(){
            let b=&rec.buffers[next];
            let chunk=b.copy_samples();
            let level=audio::rms(&chunk);
            let peak=audio::peak(&chunk);
            let remaining=(audio::RATE*(if adaptive{seconds*2}else{seconds}) as usize).saturating_sub(samples.len());
            samples.extend(chunk.iter().copied().take(remaining));
            last_data=Instant::now();
            let db=audio::db(level);
            let meter=((db+60.0)/60.0*16.0).round().clamp(0.0,16.0) as usize;
            let info=format!("{}{}  {:.0} dBFS","▰".repeat(meter),"▱".repeat(16-meter),db);
            progress("meter",&info);
            if last_log.elapsed()>=Duration::from_secs(1){
                debug_log::detail("mic_level",&format!("RMS {:.1} dBFS; peak {:.1} dBFS",db,audio::db(peak)));last_log=Instant::now();
            }
            // Use raw, complete frames only. Never trim already captured speech.
            if adaptive && chunk.len()==audio::FRAME && remaining>=audio::FRAME {
                endpoint=detector.observe(level);
                if detector.has_activity()&&budget.onset_ms().is_none(){
                    // Use the processed sample timeline (not UI/driver delay).
                    let elapsed_ms=samples.len() as u64*1000/audio::RATE as u64;
                    budget.mark_onset(elapsed_ms);
                    if let Some(onset)=budget.onset_ms(){
                        debug_log::event("microphone",&format!("Plausible onset at {onset} ms; deadline_ms={}",budget.deadline_ms()));
                    }
                }
                if endpoint{break 'capture;}
            }
            check(unsafe{waveInAddBuffer(handle,b.ptr(),size)},"Requeue recording buffer")?;
            next=(next+1)%rec.buffers.len();
            if start.elapsed()>=Duration::from_millis(budget.deadline_ms())||FINISH.load(Ordering::Relaxed){break;}
        }
        if last_data.elapsed()>Duration::from_secs(3){return Err("Windows opened the microphone but returned no audio frames.".into());}
    }
    drop(rec); // device is released before recognition starts
    let stopped=FINISH.load(Ordering::Relaxed);
    let reason=if stopped{"manual_finish"}else if endpoint{"trailing_pause"}else{"time_limit"};
    debug_log::event("microphone",&format!("Capture ended: {reason}; elapsed_ms={}",start.elapsed().as_millis()));
    if endpoint{progress("transcribing","Pause detected. Microphone released; preparing local recognition.");}
    if samples.is_empty()&&!stopped{return Err("No audio frames captured. Try again.".into());}
    // Prevent any unusually slow or busy device from exceeding the requested clip length.
    samples.truncate((audio::RATE as u64*budget.deadline_ms()/1000) as usize);
    debug_log::event("microphone",&format!("Captured {} samples ({:.2}s)",samples.len(),samples.len() as f64/audio::RATE as f64));
    Ok(Capture{samples, detected_activity:detector.has_activity(), endpoint, stopped})
}
