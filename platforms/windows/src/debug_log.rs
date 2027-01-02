// Local, per-process diagnostic logs. No telemetry or audio capture.
use std::{fs::{self,File,OpenOptions},io::Write,path::PathBuf,sync::{Mutex,OnceLock,atomic::{AtomicBool,Ordering}},time::{SystemTime,UNIX_EPOCH}};
static LOG:OnceLock<(PathBuf,Mutex<File>)>=OnceLock::new();
static VERBOSE:AtomicBool=AtomicBool::new(false);
fn millis()->u128{SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis()}
pub fn init(verbose:bool){
    VERBOSE.store(verbose,Ordering::Relaxed);
    let base=std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("FullDiveWindows").join("logs");
    let name=format!("session-{}-{}.log",millis(),std::process::id());
    for dir in [base,std::env::temp_dir().join("FullDiveWindows").join("logs")]{
        if fs::create_dir_all(&dir).is_err(){continue;}
        let path=dir.join(&name);
        if let Ok(file)=OpenOptions::new().create_new(true).write(true).open(&path){
            let _=LOG.set((path,Mutex::new(file)));break;
        }
    }
    event("startup",&format!("version={} os={} arch={} pid={} verbose={verbose}",env!("CARGO_PKG_VERSION"),std::env::consts::OS,std::env::consts::ARCH,std::process::id()));
    std::panic::set_hook(Box::new(|info|{
        event("panic","Rust panic; process may terminate");
        detail("panic",&info.to_string());
        eprintln!("Full Dive Windows encountered a panic. See diagnostic log.");
    }));
}
pub fn path()->String{LOG.get().map(|(p,_)|p.display().to_string()).unwrap_or("Log file unavailable (check folder permissions).".into())}
pub fn enabled()->bool{VERBOSE.load(Ordering::Relaxed)}
pub fn toggle(on:bool){VERBOSE.store(on,Ordering::Relaxed);event("logging",if on{"Verbose logging enabled; may contain private text."}else{"Verbose logging disabled."});}
fn redact(s:&str)->String{
    let mut text=s.to_owned();
    if let Some(key)=crate::planner::api_key(){if !key.is_empty(){text=text.replace(key,"[REDACTED API KEY]");}}
    text.chars().take(12000).collect()
}
pub fn event(tag:&str,message:&str){
    if let Some((_,file))=LOG.get(){
        if let Ok(mut f)=file.lock(){
            let line=redact(message);
            let _=writeln!(f,"{} [{}] [{}] {:?}",millis(),std::process::id(),tag,line);
            let _=f.flush();
        }
    }
}
pub fn detail(tag:&str,message:&str){if enabled(){event(tag,message);}}
