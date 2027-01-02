// Browser-specific native messaging relay. No model calls, no web server or remote listener.
use serde_json::{json, Value};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::time::Duration;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Browser { Chrome, Brave, Edge }
impl Browser {
    pub fn name(self) -> &'static str { match self { Self::Chrome=>"chrome",Self::Brave=>"brave",Self::Edge=>"edge" } }
    fn port(self) -> u16 { match self { Self::Chrome=>38741,Self::Brave=>38742,Self::Edge=>38743 } }
    fn address(self) -> std::net::SocketAddr { std::net::SocketAddr::from(([127,0,0,1],self.port())) }
    fn key_file(self) -> &'static str { match self { Self::Chrome=>"bridge.key",Self::Brave=>"bridge-brave.key",Self::Edge=>"bridge-edge.key" } }
    pub fn parse(name:&str)->Option<Self>{match name { "chrome"=>Some(Self::Chrome),"brave"=>Some(Self::Brave),"edge"=>Some(Self::Edge),_=>None }}
    fn from_executable(stem:&str)->Self{match stem { "full-dive-native-brave"=>Self::Brave,"full-dive-native-edge"=>Self::Edge,_=>Self::Chrome }}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Selection { Auto, Explicit(Browser) }
impl Selection {
    pub fn parse(name:&str)->Option<Self>{ if name=="auto"{Some(Self::Auto)}else{Browser::parse(name).map(Self::Explicit)} }
    pub fn name(self)->&'static str{match self{Self::Auto=>"auto",Self::Explicit(b)=>b.name()}}
    fn browser(self)->Browser{match self{Self::Auto=>Browser::Chrome,Self::Explicit(b)=>b}}
    fn code(self)->u8{match self{Self::Auto=>0,Self::Explicit(Browser::Chrome)=>1,Self::Explicit(Browser::Brave)=>2,Self::Explicit(Browser::Edge)=>3}}
}
static SELECTION:std::sync::atomic::AtomicU8=std::sync::atomic::AtomicU8::new(0);
// A named selection is strict until restart. Reuse the existing selection.
pub fn locked_browser()->Option<Browser>{
    match selection(){Selection::Explicit(browser)=>Some(browser),Selection::Auto=>None}
}
pub fn select(value:Selection)->Result<(),String>{
    if let Some(browser)=locked_browser(){
        if value!=Selection::Explicit(browser){return Err(format!("Browser locked to {}; selection unchanged.",browser.name()));}
    }
    SELECTION.store(value.code(),std::sync::atomic::Ordering::Relaxed);
    Ok(())
}
pub fn selection()->Selection{
    match SELECTION.load(std::sync::atomic::Ordering::Relaxed){
        1=>Selection::Explicit(Browser::Chrome),2=>Selection::Explicit(Browser::Brave),3=>Selection::Explicit(Browser::Edge),_=>Selection::Auto,
    }
}
const MAX: usize = 512 * 1024;
const WAIT: Duration = Duration::from_secs(20);
#[derive(Debug)]
pub enum BridgeError { Unavailable(String), Failed(String) }
impl BridgeError {
    pub fn message(self)->String { match self { Self::Unavailable(s)|Self::Failed(s)=>s } }
}
fn secret(browser:Browser)->Result<String,String>{
    let p=PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA missing.")?).join("FullDiveWindows").join(browser.key_file());
    let s=std::fs::read_to_string(p).map_err(|_|"Browser bridge not installed. See README.".to_string())?;
    let s=s.trim();
    if s.len()!=64 || !s.bytes().all(|b|b.is_ascii_hexdigit()) {return Err("Invalid bridge key; rerun setup-browser.ps1.".into());}
    Ok(s.into())
}
#[cfg(windows)]
pub fn configured() -> bool { secret(selection().browser()).is_ok() }
fn read_line<R:Read>(r:R)->Result<Value,String>{
    let mut reader=BufReader::new(r.take((MAX+1) as u64));
    let mut bytes=Vec::new();
    reader.read_until(b'\n', &mut bytes).map_err(|e|e.to_string())?;
    if bytes.len()>MAX || bytes.last()!=Some(&b'\n') {return Err("Invalid or oversized bridge message.".into());}
    serde_json::from_slice(&bytes).map_err(|e|e.to_string())
}
fn write_line<W:Write>(mut w:W,v:&Value)->Result<(),String>{
    let mut bytes=serde_json::to_vec(v).map_err(|e|e.to_string())?;
    bytes.push(b'\n');
    if bytes.len()>MAX {return Err("Bridge message too large.".into());}
    w.write_all(&bytes).and_then(|_|w.flush()).map_err(|e|e.to_string())
}
pub fn request(command:&Value)->Result<Value,BridgeError>{
    request_for(selection().browser(),command)
}
pub fn request_for(browser:Browser,command:&Value)->Result<Value,BridgeError>{
    if let Some(locked)=locked_browser(){
        if browser!=locked{return Err(BridgeError::Failed(format!("Browser locked to {}; other browser blocked.",locked.name())));}
    }
    crate::debug_log::event("browser",&format!("Request browser={} op={} (local native messaging)",browser.name(),command["op"].as_str().unwrap_or("unknown")));
    let started=std::time::Instant::now();
    let key=secret(browser).map_err(BridgeError::Unavailable)?;
    let address=browser.address();
    let mut stream=TcpStream::connect_timeout(&address,Duration::from_secs(1)).map_err(|_|BridgeError::Unavailable(format!("{} bridge is not connected. Load its extension and click Connect.",browser.name())))?;
    stream.set_read_timeout(Some(WAIT+Duration::from_secs(2))).map_err(|e|BridgeError::Failed(e.to_string()))?;
    stream.set_write_timeout(Some(Duration::from_secs(2))).map_err(|e|BridgeError::Failed(e.to_string()))?;
    crate::debug_log::event("browser","Connected; sending command (authentication never logged)");
    write_line(&mut stream,&json!({"key":key,"browser":browser.name(),"command":command})).map_err(BridgeError::Failed)?;
    let result=read_line(&mut stream).map_err(|e|BridgeError::Failed(format!("Browser response uncertain: {e}; do not automatically repeat.")))?;
    crate::debug_log::event("browser",&format!("Reply ok={:?} elapsed_ms={}",result["ok"].as_bool(),started.elapsed().as_millis()));
    if result["ok"].as_bool()==Some(true){Ok(result["result"].clone())}
    else {Err(BridgeError::Failed(result["error"].as_str().unwrap_or("Browser command failed.").to_owned()))}
}
/// Explicit, authenticated, read-only diagnostic; never opens or changes a tab.
pub fn status() -> Value {
    let selected=selection();
    let browser=selected.browser();
    let mut report=match secret(browser) {
        Err(error)=>json!({"configured":false,"connection":"missing_configuration","detail":error}),
        Ok(_)=>status_from_reply(browser,request_for(browser,&json!({"op":"bridge_status"}))),
    };
    report["browser"]=json!(browser.name());
    report["selection"]=json!(selected.name());
    report["locked"]=json!(locked_browser().is_some());
    report
}
fn status_from_reply(browser:Browser,reply: Result<Value, BridgeError>) -> Value {
    match reply {
        Ok(value) if value == json!({"protocol":1,"ready":true,"browser":browser.name()}) =>
            json!({"configured":true,"connection":"connected","protocol":1}),
        Ok(_) => json!({"configured":true,"connection":"not_verified","detail":"Unexpected browser identity or health response. Reload the correct Full Dive extension."}),
        Err(BridgeError::Unavailable(_)) =>
            json!({"configured":true,"connection":"unavailable","detail":"Open the selected browser, load its Full Dive extension and click Connect."}),
        Err(BridgeError::Failed(_)) =>
            json!({"configured":true,"connection":"not_verified","detail":"Health request failed. Reload the extension and reconnect."}),
    }
}
fn read_frame<R:Read>(r:&mut R)->io::Result<Value>{
    let mut size=[0;4];r.read_exact(&mut size)?;
    let n=u32::from_le_bytes(size) as usize;
    if n==0 || n>MAX {return Err(io::Error::new(io::ErrorKind::InvalidData,"Invalid native frame size"));}
    let mut bytes=vec![0;n];r.read_exact(&mut bytes)?;
    serde_json::from_slice(&bytes).map_err(|e|io::Error::new(io::ErrorKind::InvalidData,e))
}
fn write_frame<W:Write>(w:&mut W,v:&Value)->io::Result<()>{
    let bytes=serde_json::to_vec(v).map_err(|e|io::Error::new(io::ErrorKind::InvalidData,e))?;
    if bytes.len()>MAX {return Err(io::Error::new(io::ErrorKind::InvalidData,"Native frame too large"));}
    w.write_all(&(bytes.len() as u32).to_le_bytes())?;w.write_all(&bytes)?;w.flush()
}
fn request_targets(browser:Browser,value:&Value)->bool{
    value["browser"].as_str()==Some(browser.name()) ||
        (browser==Browser::Chrome && value.get("browser").is_none())
}
fn same_key(a:&str,b:&str)->bool{
    a.len()==b.len() && a.bytes().zip(b.bytes()).fold(0u8,|d,(a,b)|d|(a^b))==0
}
pub fn host()->Result<(),String>{
    let exe=std::env::current_exe().map_err(|e|e.to_string())?;
    let stem=exe.file_stem().and_then(|s|s.to_str()).unwrap_or("");
    let browser=Browser::from_executable(stem);
    let key=secret(browser)?;
    crate::debug_log::event("browser_host",&format!("Starting {} native host listener",browser.name()));
    let listener=TcpListener::bind(browser.address()).map_err(|e|format!("Cannot bind {} local browser bridge: {e}",browser.name()))?;
    let (tx,rx)=std::sync::mpsc::channel::<Value>();
    std::thread::spawn(move||{
        let mut input=io::stdin().lock();
        while let Ok(v)=read_frame(&mut input){if tx.send(v).is_err(){break;}}
        // Browser closed its native port. Do not leave a listening process.
        std::process::exit(0);
    });
    let mut output=io::stdout().lock();
    let mut next=0u64;
    for stream in listener.incoming(){
        let mut stream=stream.map_err(|e|e.to_string())?;
        let _=stream.set_read_timeout(Some(Duration::from_secs(2)));
        let _=stream.set_write_timeout(Some(Duration::from_secs(3)));
        let result=match read_line(&mut stream){
            Ok(v) if v["key"].as_str().map(|s|same_key(s,&key))==Some(true) && v["command"].is_object() && request_targets(browser,&v)=>{
                next+=1;
                crate::debug_log::event("browser_host",&format!("Authorized request id={next} op={}",v["command"]["op"].as_str().unwrap_or("unknown")));
                write_frame(&mut output,&json!({"id":next,"command":v["command"]})).map_err(|e|e.to_string())?;
                let deadline=std::time::Instant::now()+WAIT;
                loop {
                    match rx.recv_timeout(deadline.saturating_duration_since(std::time::Instant::now())){
                        Ok(reply) if reply["id"].as_u64()==Some(next)=>break reply,
                        Ok(_)=>continue,
                        Err(_)=>break json!({"ok":false,"error":"Browser timed out; result may be uncertain. Check the selected browser before repeating."}),
                    }
                }
            },
            _=>json!({"ok":false,"error":"Unauthorized or invalid bridge request."})
        };
        let _=write_line(&mut stream,&result);
    }
    Ok(())
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn frame_roundtrip(){
        let data=json!({"id":2,"command":{"op":"type","value":"café"}});
        let mut buf=Vec::new();write_frame(&mut buf,&data).unwrap();
        assert_eq!(read_frame(&mut buf.as_slice()).unwrap(),data);
    }
    #[test] fn health_reply_requires_exact_protocol(){
        assert_eq!(status_from_reply(Browser::Chrome,Ok(json!({"protocol":1,"ready":true,"browser":"chrome"})))["connection"],"connected");
        assert_eq!(status_from_reply(Browser::Brave,Ok(json!({"protocol":1,"ready":true,"browser":"chrome"})))["connection"],"not_verified");
        assert_eq!(status_from_reply(Browser::Edge,Ok(json!({"protocol":2,"ready":true,"browser":"edge"})))["connection"],"not_verified");
        assert_eq!(status_from_reply(Browser::Chrome,Err(BridgeError::Unavailable("not connected".into())))["connection"],"unavailable");
        assert_eq!(status_from_reply(Browser::Chrome,Err(BridgeError::Failed("timeout".into())))["connection"],"not_verified");
    }
    #[test] fn browser_routes_and_authentication_are_isolated(){
        assert_eq!(Browser::from_executable("full-dive-native-brave"),Browser::Brave);
        assert_eq!(Browser::from_executable("full-dive-native-edge"),Browser::Edge);
        assert_ne!(Browser::Chrome.address(),Browser::Brave.address());
        assert_ne!(Browser::Brave.address(),Browser::Edge.address());
        assert_ne!(Browser::Chrome.key_file(),Browser::Edge.key_file());
        assert_eq!(Selection::parse("auto"),Some(Selection::Auto));
        assert_eq!(Selection::parse("edge"),Some(Selection::Explicit(Browser::Edge)));
        assert_eq!(Selection::parse("unknown"),None);
        assert!(request_targets(Browser::Chrome,&json!({})));
        assert!(!request_targets(Browser::Brave,&json!({})));
        assert!(!request_targets(Browser::Brave,&json!({"browser":"chrome"})));
        assert!(request_targets(Browser::Brave,&json!({"browser":"brave"})));
    }
    #[test] fn line_roundtrip(){
        let data=json!({"ok":true,"result":"hello"});
        let mut buf=Vec::new();write_line(&mut buf,&data).unwrap();assert_eq!(read_line(buf.as_slice()).unwrap(),data);
    }
}
