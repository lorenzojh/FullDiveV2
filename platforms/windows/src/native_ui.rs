// Win32 floating tool window. No WPF, PowerShell UI, browser, or external UI runtime.
// UI calls are confined to the main thread. The Rust session lives on a worker thread.
#![cfg(windows)]
use crate::{debug_log,platform,Session};
use full_dive_core::permission::ExecutionMode;
use std::{cell::RefCell,ffi::c_void,ptr, sync::mpsc::{self,Receiver,Sender}};
type Hwnd=*mut c_void;
type Handle=*mut c_void;
type Wparam=usize;
type Lparam=isize;
type Lresult=isize;
type WndProc=unsafe extern "system" fn(Hwnd,u32,Wparam,Lparam)->Lresult;
type TimerProc=unsafe extern "system" fn(Hwnd,u32,usize,u32);
const NULL:Handle=ptr::null_mut();
const WS_CHILD:u32=0x40000000;
const WS_VISIBLE:u32=0x10000000;
const WS_BORDER:u32=0x00800000;
const WS_VSCROLL:u32=0x00200000;
const WS_TABSTOP:u32=0x00010000;
const WS_POPUP:u32=0x80000000;
const WS_CLIPCHILDREN:u32=0x02000000;
const WS_SYSMENU:u32=0x00080000;
const WS_EX_TOPMOST:u32=0x8;
const WS_EX_TOOLWINDOW:u32=0x80;
const WINDOW_STYLE:u32=WS_POPUP|WS_SYSMENU|WS_CLIPCHILDREN;
const WS_EX_LAYERED:u32=0x00080000;
const WINDOW_EX:u32=WS_EX_TOPMOST|WS_EX_TOOLWINDOW|WS_EX_LAYERED;
const WM_DESTROY:u32=0x0002;
const WM_CLOSE:u32=0x0010;
const WM_COMMAND:u32=0x0111;
const WM_TIMER:u32=0x0113;
const WM_SETFONT:u32=0x0030;
const WM_PAINT:u32=0x000F;
const WM_ERASEBKGND:u32=0x0014;
const WM_NCHITTEST:u32=0x0084;
const WM_DRAWITEM:u32=0x002B;
const WM_CTLCOLOREDIT:u32=0x0133;
const WM_CTLCOLORSTATIC:u32=0x0138;
const BS_OWNERDRAW:u32=0x000B;
const EM_SETLIMITTEXT:u32=0x00C5;
const SW_SHOW:u32=5;
const SW_HIDE:u32=0;
const SW_SHOWNOACTIVATE:u32=4;
const SWP_SHOWWINDOW:u32=0x0040;
const SWP_NOACTIVATE:u32=0x0010;
const ID_TALK:usize=101;
const ID_EXPAND:usize=102;
const ID_RUN:usize=103;
const ID_CANCEL:usize=104;
const ID_SPEAK:usize=105;
const ID_DEBUG:usize=106;
const ID_CLOSE:usize=107;
const ID_COMMAND:usize=108;
const ID_RESULT:usize=109;
const ID_MODEL:usize=110;
const ID_STATUS:usize=111;
const ID_MODE:usize=112;
const WIDTH:i32=390;
const SHORT:i32=92;
const TALL:i32=466;
const HEADER:i32=32;
#[repr(C)]
struct Point{x:i32,y:i32}
#[repr(C)]
struct Rect{left:i32,top:i32,right:i32,bottom:i32}
#[repr(C)]
struct Msg{hwnd:Hwnd,message:u32,wparam:Wparam,lparam:Lparam,time:u32,pt:Point,private:u32}
#[repr(C)]
struct PaintStruct{dc:Handle,erase:i32,paint:Rect,restore:i32,inc_update:i32,reserved:[u8;32]}
#[repr(C)]
struct DrawItem{ctl_type:u32,ctl_id:u32,item_id:u32,item_action:u32,item_state:u32,hwnd:Hwnd,dc:Handle,rect:Rect,item_data:usize}
#[repr(C)]
struct Vertex{x:i32,y:i32,r:u16,g:u16,b:u16,a:u16}
#[repr(C)]
struct WndClass{
    style:u32,proc:Option<WndProc>,cls_extra:i32,wnd_extra:i32,instance:Handle,icon:Handle,
    cursor:Handle,background:Handle,menu:*const u16,class:*const u16
}
#[link(name="kernel32")]
extern "system"{
    fn GetModuleHandleW(name:*const u16)->Handle;
    fn GetLastError()->u32;
}
#[link(name="user32")]
extern "system"{
    fn RegisterClassW(class:*const WndClass)->u16;
    fn CreateWindowExW(ex:u32,class:*const u16,title:*const u16,style:u32,x:i32,y:i32,w:i32,h:i32,parent:Hwnd,menu:Handle,instance:Handle,param:*mut c_void)->Hwnd;
    fn DefWindowProcW(hwnd:Hwnd,msg:u32,w:Wparam,l:Lparam)->Lresult;
    fn DestroyWindow(hwnd:Hwnd)->i32;
    fn PostQuitMessage(code:i32);
    fn GetMessageW(msg:*mut Msg,hwnd:Hwnd,min:u32,max:u32)->i32;
    fn TranslateMessage(msg:*const Msg)->i32;
    fn DispatchMessageW(msg:*const Msg)->Lresult;
    fn IsDialogMessageW(hwnd:Hwnd,msg:*mut Msg)->i32;
    fn ShowWindow(hwnd:Hwnd,cmd:i32)->i32;
    fn UpdateWindow(hwnd:Hwnd)->i32;
    fn SetWindowPos(hwnd:Hwnd,after:Hwnd,x:i32,y:i32,cx:i32,cy:i32,flags:u32)->i32;
    fn AdjustWindowRectEx(rect:*mut Rect,style:u32,menu:i32,ex:u32)->i32;
    fn SetTimer(hwnd:Hwnd,id:usize,ms:u32,callback:Option<TimerProc>)->usize;
    fn KillTimer(hwnd:Hwnd,id:usize)->i32;
    fn LoadCursorW(instance:Handle,name:*const u16)->Handle;
    fn SystemParametersInfoW(action:u32,param:u32,data:*mut c_void,flags:u32)->i32;
    fn SetWindowTextW(hwnd:Hwnd,text:*const u16)->i32;
    fn GetWindowTextLengthW(hwnd:Hwnd)->i32;
    fn GetWindowTextW(hwnd:Hwnd,text:*mut u16,count:i32)->i32;
    fn SendMessageW(hwnd:Hwnd,msg:u32,w:Wparam,l:Lparam)->Lresult;
    fn EnableWindow(hwnd:Hwnd,enable:i32)->i32;
    fn GetForegroundWindow()->Hwnd;
    fn SetForegroundWindow(hwnd:Hwnd)->i32;
    fn IsWindow(hwnd:Hwnd)->i32;
    fn IsWindowVisible(hwnd:Hwnd)->i32;
    fn GetWindowRect(hwnd:Hwnd,rect:*mut Rect)->i32;
    fn BeginPaint(hwnd:Hwnd,paint:*mut PaintStruct)->Handle;
    fn EndPaint(hwnd:Hwnd,paint:*const PaintStruct)->i32;
    fn GetClientRect(hwnd:Hwnd,r:*mut Rect)->i32;
    fn FillRect(dc:Handle,r:*const Rect,brush:Handle)->i32;
    fn DrawTextW(dc:Handle,text:*mut u16,count:i32,r:*mut Rect,format:u32)->i32;
    fn GetDlgCtrlID(hwnd:Hwnd)->i32;
    fn GetWindowLongW(hwnd:Hwnd,index:i32)->i32;
    fn SetWindowLongW(hwnd:Hwnd,index:i32,value:i32)->i32;
    fn SetLayeredWindowAttributes(hwnd:Hwnd,key:u32,alpha:u8,flags:u32)->i32;
    fn SetWindowRgn(hwnd:Hwnd,rgn:Handle,redraw:i32)->i32;
    fn InvalidateRect(hwnd:Hwnd,r:*const Rect,erase:i32)->i32;
    fn PostMessageW(hwnd:Hwnd,msg:u32,w:Wparam,l:Lparam)->i32;
    fn MessageBoxW(hwnd:Hwnd,text:*const u16,caption:*const u16,flags:u32)->i32;
}
#[link(name="gdi32")]
extern "system"{
    fn GetStockObject(index:i32)->Handle;
    fn CreateSolidBrush(color:u32)->Handle;
    fn CreatePen(style:i32,width:i32,color:u32)->Handle;
    fn SelectObject(dc:Handle,obj:Handle)->Handle;
    fn DeleteObject(obj:Handle)->i32;
    fn RoundRect(dc:Handle,l:i32,t:i32,r:i32,b:i32,w:i32,h:i32)->i32;
    fn CreateRoundRectRgn(l:i32,t:i32,r:i32,b:i32,w:i32,h:i32)->Handle;
    fn SetTextColor(dc:Handle,color:u32)->u32;
    fn SetBkColor(dc:Handle,color:u32)->u32;
    fn SetBkMode(dc:Handle,mode:i32)->i32;
    fn CreateFontW(height:i32,width:i32,escapement:i32,orientation:i32,weight:i32,italic:u32,
        underline:u32,strike:u32,charset:u32,out:u32,clip:u32,quality:u32,pitch:u32,face:*const u16)->Handle;
}
#[link(name="msimg32")]
extern "system"{fn GradientFill(dc:Handle,vertices:*const Vertex,n:u32,mesh:*const u32,count:u32,mode:u32)->i32;}

// A static native palette; GDI only paints on invalidation (no animation or blur).
const fn rgb(r:u8,g:u8,b:u8)->u32{r as u32|((g as u32)<<8)|((b as u32)<<16)}
const BG:u32=rgb(20,27,40);
const FIELD:u32=rgb(12,19,30);
const TEXT:u32=rgb(232,240,250);
const MUTED:u32=rgb(155,174,197);
const ACCENT:u32=rgb(116,224,220);
const BUTTON:u32=rgb(40,54,73);
const BORDER:u32=rgb(61,78,100);
struct Theme{body:usize,field:usize,font:usize,title:usize}
static THEME:std::sync::OnceLock<Theme>=std::sync::OnceLock::new();
fn theme()->&'static Theme{THEME.get_or_init(||unsafe{
    let face=wide("Segoe UI");
    let make_font=|height,weight|{
        let font=CreateFontW(height,0,0,0,weight,0,0,0,1,0,0,5,0,face.as_ptr());
        if font.is_null(){GetStockObject(17) as usize}else{font as usize}
    };
    let body=CreateSolidBrush(BG);let field=CreateSolidBrush(FIELD);
    Theme{body:if body.is_null(){GetStockObject(4) as usize}else{body as usize},
        field:if field.is_null(){GetStockObject(4) as usize}else{field as usize},
        font:make_font(-14,400),title:make_font(-15,600)}
})}
unsafe fn draw_text(dc:Handle,text:&str,mut r:Rect,color:u32,font:usize,center:bool){
    let old=SelectObject(dc,font as Handle);
    SetBkMode(dc,1);SetTextColor(dc,color);
    let mut buffer=wide(text);
    let flags=0x20|0x04|0x800|0x8000|(if center{1}else{0});
    DrawTextW(dc,buffer.as_mut_ptr(),-1,&mut r,flags);
    SelectObject(dc,old);
}
fn vertex(x:i32,y:i32,r:u8,g:u8,b:u8)->Vertex{
    Vertex{x,y,r:(r as u16)<<8,g:(g as u16)<<8,b:(b as u16)<<8,a:0}
}
unsafe fn paint_window(hwnd:Hwnd){
    let mut ps:PaintStruct=std::mem::zeroed();let dc=BeginPaint(hwnd,&mut ps);
    if !dc.is_null(){
        let t=theme();let mut rect=Rect{left:0,top:0,right:WIDTH,bottom:SHORT};GetClientRect(hwnd,&mut rect);
        FillRect(dc,&rect,t.body as Handle);
        let verts=[vertex(0,0,29,55,72),vertex(rect.right,HEADER,33,39,62)];
        let mesh=[0u32,1u32];
        GradientFill(dc,verts.as_ptr(),2,mesh.as_ptr(),1,0);
        draw_text(dc,"Full Dive Windows",Rect{left:13,top:0,right:WIDTH-44,bottom:HEADER},TEXT,t.title,false);
    }
    EndPaint(hwnd,&ps);
}
unsafe fn draw_button(di:&DrawItem){
    if di.ctl_type!=4{return;} // ODT_BUTTON
    let t=theme();let dc=di.dc;let r=&di.rect;
    let disabled=di.item_state&0x4!=0;
    let pressed=di.item_state&0x1!=0;
    let focused=di.item_state&0x10!=0;
    let title=get_text(di.hwnd);
    let primary=matches!(di.ctl_id as usize,ID_TALK|ID_RUN);
    let active_toggle=matches!(di.ctl_id as usize,ID_DEBUG|ID_SPEAK|ID_MODE)&&title.ends_with("on");
    let close=di.ctl_id as usize==ID_CLOSE;
    let (fill,ink)=if disabled{(rgb(42,49,60),rgb(115,130,148))}
        else if pressed{(rgb(62,92,113),TEXT)}
        else if primary{(ACCENT,rgb(9,37,44))}
        else if active_toggle{(rgb(30,73,77),ACCENT)}
        else if close{(rgb(45,53,75),TEXT)}
        else{(BUTTON,TEXT)};
    FillRect(dc,r,t.body as Handle);
    let brush=CreateSolidBrush(fill);
    let pen=CreatePen(0,1,if focused{ACCENT}else if primary{fill}else{BORDER});
    if !brush.is_null()&&!pen.is_null(){
        let old_brush=SelectObject(dc,brush);let old_pen=SelectObject(dc,pen);
        RoundRect(dc,r.left,r.top,r.right,r.bottom,12,12);
        SelectObject(dc,old_brush);SelectObject(dc,old_pen);
    }
    if !brush.is_null(){DeleteObject(brush);}
    if !pen.is_null(){DeleteObject(pen);}
    draw_text(dc,&title,Rect{left:r.left+3,top:r.top,right:r.right-3,bottom:r.bottom},ink,t.title,true);
}
fn window_finish(hwnd:Hwnd,w:i32,h:i32,expanded:bool){
    unsafe{
        let rgn=CreateRoundRectRgn(0,0,w+1,h+1,19,19);
        if !rgn.is_null()&&SetWindowRgn(hwnd,rgn,1)==0{DeleteObject(rgn);debug_log::detail("theme","Rounded region unavailable");}
        // Constant-alpha composition uses the Windows compositor; no blur shader.
        let alpha=if expanded||std::env::var("FULL_DIVE_OPAQUE").as_deref()==Ok("1"){255}else{242};
        let ex=GetWindowLongW(hwnd,-20) as u32;
        if ex&WS_EX_LAYERED!=0&&SetLayeredWindowAttributes(hwnd,0,alpha,2)==0{
            // A layered window that never receives alpha can remain invisible.
            // Remove the layered style rather than risking a hidden panel.
            debug_log::event("theme","Opacity unavailable; reverting to an opaque window");
            SetWindowLongW(hwnd,-20,(ex&!WS_EX_LAYERED) as i32);
            SetWindowPos(hwnd,(-1isize) as Hwnd,0,0,0,0,0x0001|0x0002|0x0010|0x0020);
        }
        InvalidateRect(hwnd,ptr::null(),0);
    }
}

fn wide(s:&str)->Vec<u16>{s.replace('\0',"�").encode_utf16().chain(Some(0)).collect()}
fn last_error(label:&str)->String{format!("{label} failed (Windows error {}).",unsafe{GetLastError()})}
pub fn error_dialog(text:&str){unsafe{MessageBoxW(NULL,wide(text).as_ptr(),wide("Full Dive Windows – startup error").as_ptr(),0x10);}}
fn set_text(hwnd:Hwnd,text:&str){unsafe{SetWindowTextW(hwnd,wide(text).as_ptr());InvalidateRect(hwnd,ptr::null(),1);}}
fn get_text(hwnd:Hwnd)->String{
    let n=unsafe{GetWindowTextLengthW(hwnd)}.clamp(0,12000);
    let mut buffer=vec![0u16;n as usize+1];
    let actual=unsafe{GetWindowTextW(hwnd,buffer.as_mut_ptr(),n+1)}.max(0) as usize;
    String::from_utf16_lossy(&buffer[..actual.min(n as usize)])
}
fn enable(hwnd:Hwnd,on:bool){unsafe{EnableWindow(hwnd,on as i32);}}
fn show(hwnd:Hwnd,on:bool){unsafe{ShowWindow(hwnd,if on{SW_SHOW as i32}else{SW_HIDE as i32});}}
fn outer_size(height:i32)->(i32,i32){
    let mut r=Rect{left:0,top:0,right:WIDTH,bottom:height};
    unsafe{AdjustWindowRectEx(&mut r,WINDOW_STYLE,0,WINDOW_EX);}
    (r.right-r.left,r.bottom-r.top)
}
fn work_area()->Rect{
    let mut r=Rect{left:0,top:0,right:1024,bottom:768};
    unsafe{SystemParametersInfoW(0x0030,0,(&mut r as *mut Rect).cast(),0);}
    r
}
fn control(parent:Hwnd,instance:Handle,class:&str,text:&str,style:u32,id:usize,x:i32,y:i32,w:i32,h:i32)->Result<Hwnd,String>{
    let handle=unsafe{CreateWindowExW(0,wide(class).as_ptr(),wide(text).as_ptr(),WS_CHILD|WS_VISIBLE|style,x,y,w,h,parent,id as Handle,instance,NULL)};
    if handle.is_null(){return Err(last_error(&format!("Create {class} control")));}
    unsafe{SendMessageW(handle,WM_SETFONT,theme().font,1);}
    Ok(handle)
}

#[derive(Debug)]
enum Request{Listen,Command{ text:String,speak:bool,typed:bool },Automatic{ text:String,speak:bool },Quit}
struct Event{phase:String,detail:String}
fn worker(rx:Receiver<Request>,tx:Sender<Event>){
    let notify=move |phase:&str,detail:&str|{
        let _=tx.send(Event{phase:phase.into(),detail:detail.chars().take(10000).collect()});
    };
    debug_log::event("worker","Session worker started");
    let mut session=Session{speak:true,overlay_mode:true,observer:Some(Box::new(notify)),..Session::default()};
    session.status("idle","Ready. Voice and tools run locally.");
    while let Ok(req)=rx.recv(){
        match req{
            Request::Quit=>break,
            Request::Listen=>{
                debug_log::event("voice","Local speech recognition requested");
                session.status("mic_starting","Initializing offline microphone. Wait for Speak now.");
                let result=platform::listen(|kind,detail|{
                    match kind{
                        "starting"=>session.status("mic_starting",detail),
                        "ready"=>session.status("listening",detail),
                        "capture_ready"=>session.status("capture_ready",detail),
                        "transcribing"=>session.status("transcribing",detail),
                        "gain"=>session.status("mic_gain",detail),
                        "meter"=>{if let Some(ref notify)=session.observer{notify("mic_level",detail);}},
                        "confidence"=>session.status("speech_confidence",detail),
                        "speech_engine"=>session.status("speech_engine",detail),
                        _=>{},
                    }
                });
                match result{
                    Ok(text) if !text.trim().is_empty()=>session.status("transcript",&text),
                    Ok(_)=>session.status("error","No speech recognized. Try again."),
                    Err(e)=>session.status("error",&format!("Offline recognition failed: {e}")),
                }
                session.status("done","");
            }
            Request::Automatic{text,speak}=>{
                session.speak=speak;
                if !session.handle_automatic(&text){
                    session.status("auto_review","Review required. Click Run if the transcript is correct.");
                }
                session.status("done","");
            }
            Request::Command{text,speak,typed}=>{
                if text=="RUN"&&!typed{
                    session.status("error","Type RUN manually to confirm execution.");session.status("done","");continue;
                }
                session.speak=speak;
                let (keep,_)=session.handle(&text,false,true);
                session.status("done","");
                if !keep{session.status("quit","");break;}
            }
        }
    }
}

struct Ui{
    hwnd:Hwnd,talk:Hwnd,expand:Hwnd,status:Hwnd,model:Hwnd,activity:Hwnd,label:Hwnd,
    command:Hwnd,run:Hwnd,cancel:Hwnd,speak:Hwnd,debug:Hwnd,mode_button:Hwnd,meter:Hwnd,result_label:Hwnd,result:Hwnd,
    expanded:bool,busy:bool,discard:bool,voice_on:bool,mode:ExecutionMode,transcript:String,speech_note:String,last_phase:String,previous:Hwnd,
    tx:Sender<Request>,rx:Receiver<Event>,last_heartbeat:std::time::Instant,
}
thread_local!{static UI:RefCell<Option<Ui>>=RefCell::new(None);}
fn browser_label()->String{
    match crate::bridge::selection(){
        crate::bridge::Selection::Auto=>"Local: auto (Chrome)".into(),
        crate::bridge::Selection::Explicit(browser)=>format!("Local: {}",browser.name()),
    }
}
impl Ui{
    fn talk_label(&self)->&'static str {
        if self.mode==ExecutionMode::Automatic{"Auto talk"}else{"Talk"}
    }
    fn set_busy(&mut self,busy:bool){
        self.busy=busy;enable(self.talk,!busy);set_text(self.talk,self.talk_label());enable(self.run,!busy);enable(self.command,!busy);enable(self.mode_button,!busy);
        set_text(self.cancel,if busy{"Discard"}else{"Cancel"});
    }
    fn set_expanded(&mut self,expanded:bool){
        self.expanded=expanded;set_text(self.expand,if expanded{"Less"}else{"Details"});
        for c in [self.activity,self.meter,self.label,self.command,self.run,self.cancel,self.speak,self.debug,self.mode_button,self.result_label,self.result]{show(c,expanded);}
        let (w,h)=outer_size(if expanded{TALL}else{SHORT});
        let mut r=Rect{left:0,top:0,right:0,bottom:0};
        unsafe{
            GetWindowRect(self.hwnd,&mut r);
            let area=work_area();
            let y=r.top.min(area.bottom-h-8).max(area.top);
            SetWindowPos(self.hwnd,(-1isize) as Hwnd,r.left,y,w,h,SWP_NOACTIVATE);
            window_finish(self.hwnd,w,h,expanded);
        }
    }
    fn phase(&mut self,phase:&str,detail:&str){
        self.last_phase=phase.into();
        let label=match phase{
            "idle"|"result"|"done"=>"Ready","mic_starting"=>"Starting microphone","listening"|"capture_ready"=>"Speak now","transcribing"=>"Transcribing locally","routing"=>"Matching local rules",
            "model"=>"Planning with OpenRouter","executing"=>"Working","speaking"=>"Speaking locally",
            "transcript"|"auto_review"=>"Review transcript","auto_dispatched"=>"Working","preview"=>"Review action","error"=>"Needs attention",_=>phase,
        };
        set_text(self.status,label);
        if !detail.is_empty(){set_text(self.activity,&detail.chars().take(170).collect::<String>());}
        if phase=="routing"{set_text(self.model,&browser_label());}
        if phase=="model"{set_text(self.model,"Text API");}
    }
    fn restore_target(&self){
        unsafe{if !self.previous.is_null()&&self.previous!=self.hwnd&&IsWindow(self.previous)!=0{SetForegroundWindow(self.previous);}}
    }
    fn request(&mut self,request:Request){
        self.set_busy(true);
        if self.tx.send(request).is_err(){self.set_busy(false);self.phase("error","Local worker disconnected.");self.set_expanded(true);}
    }
    fn click(&mut self,id:usize){
        debug_log::detail("ui_click",&format!("Control ID={id} busy={}",self.busy));
        match id{
            ID_DEBUG=>{
                let on=!debug_log::enabled();
                debug_log::toggle(on);
                set_text(self.debug,if on{"Logs: on"}else{"Logs: off"});
                set_text(self.activity,if on{"Verbose logging enabled (may contain private text)."}else{"Verbose logging off; basic diagnostics continue."});
                set_text(self.result,&debug_log::path());
            }
            ID_CLOSE=>unsafe{PostMessageW(self.hwnd,WM_CLOSE,0,0);},
            ID_SPEAK=>{self.voice_on=!self.voice_on;set_text(self.speak,if self.voice_on{"Voice: on"}else{"Voice: off"});}
            ID_EXPAND=>self.set_expanded(!self.expanded),
            ID_MODE if !self.busy=>{
                self.mode=if self.mode==ExecutionMode::Manual{ExecutionMode::Automatic}else{ExecutionMode::Manual};
                let auto=self.mode==ExecutionMode::Automatic;
                set_text(self.mode_button,if auto{"Auto: on"}else{"Auto: off"});
                set_text(self.talk,self.talk_label());
                set_text(self.activity,if auto{"Auto runs routine voice commands. Other commands need Run."}else{"Manual: review each transcript, then click Run."});
                debug_log::event("execution_mode",if auto{"automatic"}else{"manual"});
            }
            ID_TALK if self.busy&&self.last_phase=="capture_ready"=>{
                crate::microphone::finish();enable(self.talk,false);set_text(self.talk,self.talk_label());self.phase("transcribing","Finishing capture. Transcribing locally.");
            }
            ID_TALK if !self.busy=>{
                self.set_expanded(true);self.discard=false;self.transcript.clear();self.speech_note.clear();set_text(self.command,"");set_text(self.meter,"Mic: waiting for audio");
                self.phase("mic_starting","Initializing microphone. Wait for Speak now.");
                self.request(Request::Listen);
            }
            ID_RUN if !self.busy=>{
                let text=get_text(self.command).trim().to_owned();
                if text.is_empty(){self.phase("error","Enter a command first.");return;}
                let typed=self.transcript.is_empty()||text!=self.transcript;
                if text=="RUN"&&!typed{self.phase("error","Type RUN manually to confirm execution.");return;}
                let text=if typed{text}else{crate::audio::spoken_command(&text).to_owned()};
                self.transcript.clear();self.discard=false;
                let speak=self.voice_on;
                self.phase("routing","Matching local command rules");
                self.restore_target();self.request(Request::Command{text,speak,typed});
            }
            ID_CANCEL=>{
                if self.busy{self.discard=true;crate::microphone::finish();enable(self.talk,false);set_text(self.talk,self.talk_label());set_text(self.activity,"Discard requested. Dispatched actions cannot be undone.");}
                else{
                    self.transcript.clear();set_text(self.command,"");
                    self.request(Request::Command{text:"cancel command".into(),speak:false,typed:true});
                }
            }
            _=>{}
        }
    }
    // Return true when the worker requests application shutdown.
    fn events(&mut self)->bool{
        if self.busy&&self.last_heartbeat.elapsed().as_secs()>=5{
            debug_log::detail("heartbeat",&format!("UI responsive; waiting for worker in phase {}",self.last_phase));
            self.last_heartbeat=std::time::Instant::now();
        }
        let fg=unsafe{GetForegroundWindow()};
        if !fg.is_null()&&fg!=self.hwnd{self.previous=fg;}
        while let Ok(event)=self.rx.try_recv(){
            let p=event.phase.as_str();let d=event.detail.as_str();
            match p{
                "quit"=>return true,
                "browser_selected"=>{set_text(self.model,&browser_label());self.phase("result",d);}
                "model_info"=>{set_text(self.model,&d.chars().take(70).collect::<String>());set_text(self.activity,d);}
                "capture_ready"=>{if !self.discard{self.phase(p,&format!("{d} Click Finish when done."));enable(self.talk,true);set_text(self.talk,"Finish");}}
                "mic_level"=>{if !self.discard{set_text(self.meter,d);}}
                "mic_gain"=>{set_text(self.result,d);enable(self.talk,false);set_text(self.talk,self.talk_label());}
                "transcribing"=>{self.phase(p,d);enable(self.talk,false);set_text(self.talk,self.talk_label());}
                "speech_confidence"=>{self.speech_note=d.into();}
                "speech_engine"=>{set_text(self.model,d);}
                "transcript"=>{
                    if !self.discard{
                        self.transcript=d.into();set_text(self.command,d);self.set_expanded(true);
                        let note=if self.mode==ExecutionMode::Automatic{"Automatic mode: checking local command.".to_owned()}else if self.speech_note.is_empty(){"Review transcript, then click Run.".to_owned()}else{self.speech_note.clone()};
                        self.phase(p,&note);
                    }
                    else{self.phase("idle","Transcript discarded.");}
                }
                "auto_review"=>{self.phase(p,d);}
                "auto_dispatched"=>{
                    self.transcript.clear();
                    set_text(self.command,"");
                    self.phase(p,d);
                }
                "preview"=>{set_text(self.result,d);self.set_expanded(true);self.phase(p,"Review this proposal. Nothing has run.");}
                "result"=>{
                    if !self.discard{
                        let review=d.contains("Awaiting typed RUN confirmation")||d.contains("Prepared for 120 seconds");
                        if !review&&self.last_phase!="preview"{set_text(self.result,d);}
                        self.phase(if review{"preview"}else{"result"},d);
                    }
                }
                "error"=>{set_text(self.result,d);self.set_expanded(true);self.phase(p,"See result for details.");}
                "done"=>{
                    self.set_busy(false);
                    if self.discard{self.transcript.clear();set_text(self.command,"");set_text(self.result,"Discarded result. An already dispatched action may have occurred.");self.phase("idle","Ready");self.discard=false;}
                    else if self.last_phase=="transcript" && self.mode==ExecutionMode::Automatic && !self.transcript.trim().is_empty(){
                        let text=crate::audio::spoken_command(&self.transcript).to_owned();
                        self.restore_target();
                        self.request(Request::Automatic{text,speak:self.voice_on});
                    }
                    else if matches!(self.last_phase.as_str(),"routing"|"model"|"executing"|"mic_starting"|"listening"|"capture_ready"|"transcribing"|"speaking"){self.phase("idle","Ready");}
                }
                _=>self.phase(p,d),
            }
        }
        false
    }
}
unsafe extern "system" fn wnd_proc(hwnd:Hwnd,msg:u32,w:Wparam,l:Lparam)->Lresult{
    match msg{
        WM_PAINT=>{paint_window(hwnd);0}
        WM_ERASEBKGND=>1,
        WM_NCHITTEST=>{
            let mut r=Rect{left:0,top:0,right:0,bottom:0};
            GetWindowRect(hwnd,&mut r);
            let x=(l as u16 as i16) as i32-r.left;
            let y=((l>>16) as u16 as i16) as i32-r.top;
            if y>=0&&y<HEADER&&x>=0&&x<WIDTH-42{2}else{DefWindowProcW(hwnd,msg,w,l)}
        }
        WM_DRAWITEM=>{
            if l!=0{draw_button(&*(l as *const DrawItem));1}else{0}
        }
        WM_CTLCOLORSTATIC|WM_CTLCOLOREDIT=>{
            let dc=w as Handle;
            let id=GetDlgCtrlID(l as Hwnd) as usize;
            let field=matches!(id,ID_COMMAND|ID_RESULT);
            SetBkColor(dc,if field{FIELD}else{BG});
            SetTextColor(dc,if id==ID_MODEL{MUTED}else if id==ID_STATUS{ACCENT}else{TEXT});
            SetBkMode(dc,2);
            if field{theme().field as isize}else{theme().body as isize}
        }
        WM_COMMAND=>{
            if ((w>>16)&0xffff)==0{
                UI.with(|cell|{if let Ok(mut state)=cell.try_borrow_mut(){if let Some(ui)=state.as_mut(){ui.click(w&0xffff);}}});
            }
            0
        }
        WM_TIMER=>{
            let close=UI.with(|cell|{if let Ok(mut state)=cell.try_borrow_mut(){state.as_mut().map(Ui::events).unwrap_or(false)}else{false}});
            if close{DestroyWindow(hwnd);}
            0
        }
        WM_CLOSE=>{DestroyWindow(hwnd);0}
        WM_DESTROY=>{
            KillTimer(hwnd,1);
            UI.with(|cell|{if let Ok(state)=cell.try_borrow(){if let Some(ui)=state.as_ref(){let _=ui.tx.send(Request::Quit);}}});
            PostQuitMessage(0);0
        }
        _=>DefWindowProcW(hwnd,msg,w,l)
    }
}
pub fn run()->Result<(),String>{
    debug_log::event("overlay","Initializing native Win32 window");
    let previous=unsafe{GetForegroundWindow()};
    let instance=unsafe{GetModuleHandleW(ptr::null())};
    if instance.is_null(){return Err(last_error("GetModuleHandleW"));}
    let class=wide("FullDiveWindowsNativeOverlay");
    let wc=WndClass{style:0,proc:Some(wnd_proc),cls_extra:0,wnd_extra:0,instance,icon:NULL,
        cursor:unsafe{LoadCursorW(NULL,32512usize as *const u16)},background:theme().body as Handle,
        menu:ptr::null(),class:class.as_ptr()};
    if unsafe{RegisterClassW(&wc)}==0{return Err(last_error("RegisterClassW"));}
    debug_log::event("overlay","Window class registered");
    let (w,h)=outer_size(SHORT);let area=work_area();
    debug_log::event("overlay",&format!("Work area {} {} {} {}; dimensions {w}x{h}",area.left,area.top,area.right,area.bottom));
    let hwnd=unsafe{CreateWindowExW(WINDOW_EX,class.as_ptr(),wide("Full Dive Windows").as_ptr(),WINDOW_STYLE,
        (area.right-w-18).max(area.left),(area.bottom-h-18).max(area.top),w,h,NULL,NULL,instance,NULL)};
    if hwnd.is_null(){return Err(last_error("CreateWindowExW"));}
    debug_log::event("overlay","Main window created");
    let (request_tx,request_rx)=mpsc::channel();
    let (event_tx,event_rx)=mpsc::channel();
    let ui=Ui{
        hwnd,
        talk:control(hwnd,instance,"BUTTON","Talk",WS_TABSTOP|BS_OWNERDRAW,ID_TALK,12,40,74,40)?,
        expand:control(hwnd,instance,"BUTTON","Details",WS_TABSTOP|BS_OWNERDRAW,ID_EXPAND,299,40,79,40)?,
        status:control(hwnd,instance,"STATIC","Ready",0,ID_STATUS,100,42,195,19)?,
        model:control(hwnd,instance,"STATIC",&browser_label(),0,ID_MODEL,100,62,195,18)?,
        activity:control(hwnd,instance,"STATIC","Ready. Click Talk or type a command.",0,0,13,96,365,44)?,
        meter:control(hwnd,instance,"STATIC","Mic: idle",0,0,13,141,365,22)?,
        label:control(hwnd,instance,"STATIC","Command / transcript",0,0,13,170,365,20)?,
        command:control(hwnd,instance,"EDIT","",WS_TABSTOP|WS_BORDER|0x80,ID_COMMAND,12,192,366,32)?,
        run:control(hwnd,instance,"BUTTON","Run",WS_TABSTOP|BS_OWNERDRAW,ID_RUN,307,232,71,32)?,
        cancel:control(hwnd,instance,"BUTTON","Cancel",WS_TABSTOP|BS_OWNERDRAW,ID_CANCEL,229,232,72,32)?,
        speak:control(hwnd,instance,"BUTTON","Voice: on",WS_TABSTOP|BS_OWNERDRAW,ID_SPEAK,12,232,101,32)?,
        debug:control(hwnd,instance,"BUTTON",if debug_log::enabled(){"Logs: on"}else{"Logs: off"},WS_TABSTOP|BS_OWNERDRAW,ID_DEBUG,119,232,104,32)?,
        mode_button:control(hwnd,instance,"BUTTON","Auto: off",WS_TABSTOP|BS_OWNERDRAW,ID_MODE,12,271,140,32)?,
        result_label:control(hwnd,instance,"STATIC","Latest result / review",0,0,13,315,366,20)?,
        result:control(hwnd,instance,"EDIT","No command yet.",WS_BORDER|WS_VSCROLL|WS_TABSTOP|0x0004|0x0800|0x0040,ID_RESULT,12,337,366,116)?,
        expanded:false,busy:false,discard:false,voice_on:true,mode:ExecutionMode::Manual,transcript:String::new(),speech_note:String::new(),last_phase:"idle".into(),previous,
        tx:request_tx,rx:event_rx,last_heartbeat:std::time::Instant::now(),
    };
    let _close=control(hwnd,instance,"BUTTON","×",WS_TABSTOP|BS_OWNERDRAW,ID_CLOSE,WIDTH-35,3,29,26)?;
    unsafe{SendMessageW(ui.command,EM_SETLIMITTEXT,12000,0);SendMessageW(ui.command,0x00D3,3,8|(8<<16));}
    debug_log::event("theme","GDI dark gradient theme initialized; no animation");
    UI.with(|cell|{*cell.borrow_mut()=Some(ui);});
    UI.with(|cell|{if let Some(ui)=cell.borrow_mut().as_mut(){ui.set_expanded(false);}});
    if unsafe{SetTimer(hwnd,1,100,None)}==0{return Err(last_error("SetTimer"));}
    debug_log::event("overlay","Controls created; showing topmost window");
    unsafe{
        ShowWindow(hwnd,SW_SHOWNOACTIVATE as i32);
        if SetWindowPos(hwnd,(-1isize) as Hwnd,0,0,0,0,SWP_SHOWWINDOW|SWP_NOACTIVATE|0x0001|0x0002)==0{return Err(last_error("SetWindowPos/show"));}
        UpdateWindow(hwnd);
        if IsWindowVisible(hwnd)==0{return Err("Windows reports that the overlay is hidden after show.".into());}
    }
    debug_log::event("overlay","Window visible; entering message loop");
    println!("Native floating overlay opened. Look at the bottom-right of your desktop.");
    std::thread::spawn(move||worker(request_rx,event_tx));
    let mut msg:Msg=unsafe{std::mem::zeroed()};
    loop{
        let r=unsafe{GetMessageW(&mut msg,NULL,0,0)};
        if r==0{break;}
        if r==-1{return Err(last_error("GetMessageW"));}
        unsafe{if IsDialogMessageW(hwnd,&mut msg)==0{TranslateMessage(&msg);DispatchMessageW(&msg);}}
    }
    UI.with(|cell|{cell.borrow_mut().take();});
    Ok(())
}
