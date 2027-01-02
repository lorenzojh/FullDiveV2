use crate::{bridge, router::{Action, App}};
use full_dive_core::{browser_dispatch::{self, BrowserDispatch}, desktop_contract::{self, DesktopAction, DesktopCommand}, Target};
use serde_json::{json, Value};

pub fn browser(command: &Value) -> Result<Value,String> { bridge::request(command).map_err(bridge::BridgeError::message) }
pub fn display(value: Value) -> String {
    if let Some(s)=value.as_str(){return s.into();}
    serde_json::to_string_pretty(&value).unwrap_or_else(|_|"Invalid response.".into())
}
fn new_browser_tab(target:&str)->Result<String,String>{
    if !matches!(target,"brave"|"chrome"|"edge"|"default"){return Err("Unsupported named browser.".into());}
    crate::debug_log::event("browser_tab",&format!("Local blank tab request; target={target}"));
    browser_launch("browser_new_tab",target)
}
fn navigate(url:&str)->Result<String,String>{
    crate::debug_log::event("navigate","Trying selected browser bridge");
    crate::debug_log::detail("navigate_target",url);
    match bridge::request(&json!({"op":"navigate","value":url})){
        Ok(v)=>Ok(display(v)),
        // Fallback only if not connected, never after a possibly completed action.
        Err(bridge::BridgeError::Unavailable(e)) if bridge::selection()==bridge::Selection::Auto=>{
            crate::debug_log::event("navigate",&format!("Bridge unavailable: {e}; using Windows default browser"));imp::open(url)
        },
        Err(bridge::BridgeError::Unavailable(_)) if bridge::locked_browser().is_some()=>{
            let name=bridge::locked_browser().expect("lock set at startup").name();
            crate::debug_log::event("navigate",&format!("Selected bridge unavailable; launching URL only in {name}"));
            browser_launch("browser_navigate",&json!({"browser":name,"url":url}).to_string())
        },
        Err(e)=>Err(e.message()),
    }
}
fn apply_browser_lock(dispatch:BrowserDispatch,locked:Option<bridge::Browser>)->Result<BrowserDispatch,String>{
    let Some(browser)=locked else{return Ok(dispatch);};
    let allowed=match browser{
        bridge::Browser::Chrome=>Target::Chrome,bridge::Browser::Brave=>Target::Brave,bridge::Browser::Edge=>Target::Edge,
    };
    let choose=|target|match target {
        Target::Auto|Target::Default=>Ok(allowed),
        named if named==allowed=>Ok(allowed),
        _=>Err(format!("Browser is locked to {}; request blocked.",browser.name())),
    };
    match dispatch {
        BrowserDispatch::Launch(target)=>choose(target).map(BrowserDispatch::Launch),
        BrowserDispatch::NewTab(target)=>choose(target).map(BrowserDispatch::NewTab),
        other=>Ok(other),
    }
}
fn execute_browser(dispatch: BrowserDispatch) -> Result<String, String> {
    match dispatch {
        BrowserDispatch::Navigate(url) => navigate(&url),
        BrowserDispatch::Launch(target) => {
            if let Some(browser)=bridge::locked_browser(){
                match bridge::request_for(browser,&json!({"op":"focus_browser"})){
                    Ok(v)=>return Ok(display(v)),
                    Err(bridge::BridgeError::Unavailable(_))=>{},
                    Err(e)=>return Err(e.message()),
                }
            }
            match target {
                Target::Chrome => imp::launch(&App::Chrome),
                Target::Brave => imp::launch(&App::Brave),
                Target::Edge => imp::launch(&App::Edge),
                Target::Auto | Target::Default => browser_launch("browser_launch", "default"),
            }
        },
        BrowserDispatch::NewTab(Target::Default) => new_browser_tab("default"),
        BrowserDispatch::NewTab(target) => {
            let (browser, fallback) = match target {
                Target::Auto => match bridge::selection() {
                    bridge::Selection::Auto => (bridge::Browser::Chrome, "default"),
                    bridge::Selection::Explicit(browser) => (browser, browser.name()),
                },
                Target::Chrome => (bridge::Browser::Chrome, "chrome"),
                Target::Brave => (bridge::Browser::Brave, "brave"),
                Target::Edge => (bridge::Browser::Edge, "edge"),
                Target::Default => unreachable!(),
            };
            // A named target never crosses to another browser. Only fallback
            // after the selected bridge was unavailable BEFORE sending anything.
            match bridge::request_for(browser,&json!({"op":"new_tab"})) {
                Ok(value) => Ok(display(value)),
                Err(bridge::BridgeError::Unavailable(e)) => {
                    crate::debug_log::event("browser_tab", &format!("Bridge unavailable: {e}; local launch of {fallback}"));
                    new_browser_tab(fallback)
                }
                Err(e) => Err(e.message()),
            }
        }
        BrowserDispatch::Extension(value) => browser(&value).map(display),
    }
}

// Local IDs correlate results within this process; never include command payloads.
static NEXT_REQUEST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

fn verified_read(action: &Action) -> bool {
    desktop_contract::from_router(action).ok().flatten().map(|cmd| cmd.is_read_only()).unwrap_or(false) ||
        matches!(action, Action::System("pwd" | "ls" | "git status")) ||
        matches!(action, Action::Browser(v) if matches!(v["op"].as_str(),
            Some("list_tabs" | "page_info" | "read_page" | "inspect_page")))
}

fn classify_result(request_id: String, action: &Action, result: Result<String, String>) -> full_dive_core::ToolResult {
    use full_dive_core::{ResultState as S, ToolResult};
    match result {
        Ok(message) => ToolResult::success(request_id,
            if verified_read(action) { S::Completed } else { S::Dispatched }, message),
        Err(message) if verified_read(action) =>
            ToolResult::error(request_id, S::Failed, "read_failed", message),
        // Legacy mutation helpers return strings, not reliable pre/post-dispatch
        // evidence. Do not infer failure or retry from those strings.
        Err(message) => ToolResult::error(request_id, S::Uncertain, "effect_unconfirmed", message),
    }
}

pub fn execute(action: &Action) -> full_dive_core::ToolResult {
    use full_dive_core::{ResultState, ToolResult};
    use std::sync::atomic::Ordering;
    crate::debug_log::event("tool", &crate::overlay::summary(action));
    let now = std::time::Instant::now();
    let request_id = format!("{}-{}", std::process::id(), NEXT_REQUEST.fetch_add(1, Ordering::Relaxed));
    let result = match browser_dispatch::from_router(action) {
        Err(error) => ToolResult::error(request_id, ResultState::Rejected, "invalid_browser_command", error.into()),
        Ok(Some(dispatch)) => match apply_browser_lock(dispatch,bridge::locked_browser()){
            Ok(dispatch)=>classify_result(request_id,action,execute_browser(dispatch)),
            Err(error)=>ToolResult::error(request_id,ResultState::Rejected,"browser_locked",error),
        },
        Ok(None) if bridge::locked_browser().is_some()&&matches!(action,Action::Launch(App::Registered(_)))=>
            ToolResult::error(request_id,ResultState::Rejected,"browser_locked","Arbitrary registered app launches are disabled in browser-only mode; use a fixed application command.".into()),
        Ok(None) => match desktop_contract::from_router(action) {
            Err(error) => ToolResult::error(request_id, ResultState::Rejected, "invalid_desktop_command", error.into()),
            Ok(Some(command)) => classify_result(request_id, action, execute_desktop(command)),
            Ok(None) if matches!(action, Action::Browser(_) | Action::ChangeDir(_) | Action::System(_)) =>
                classify_result(request_id, action, execute_inner(action)),
            Ok(None) => ToolResult::error(request_id, ResultState::Rejected, "not_platform_action",
                "Not an executable platform action.".into()),
        },
    };
    crate::debug_log::event("tool", &format!("request_id={} status={:?} error_code={:?} elapsed_ms={}",
        result.request_id, result.status, result.error_code, now.elapsed().as_millis()));
    if !result.is_success() { crate::debug_log::detail("tool_error", &result.message); }
    result
}

pub fn capabilities() -> full_dive_core::execution::CapabilityReport {
    use full_dive_core::{execution::{CapabilityReport, CapabilityState as C}, VERSION};
    #[cfg(windows)]
    let (native, bridge, speech, synthesis) = (
        C::Detected,
        if crate::bridge::configured() { C::Detected } else { C::Missing },
        if crate::whisper::locate().is_ok() { C::Detected } else { C::Missing },
        if ps_path().map(|p| p.is_file()).unwrap_or(false) { C::Unverified } else { C::Missing },
    );
    #[cfg(not(windows))]
    let (native, bridge, speech, synthesis) = (C::Unsupported, C::Unsupported, C::Unsupported, C::Unsupported);
    CapabilityReport {
        version: VERSION, platform: std::env::consts::OS.into(),
        desktop: native, browser_bridge: bridge, native_browser_launch: native,
        local_speech_recognition: speech, local_speech_synthesis: synthesis,
    }
}

#[cfg(test)]
mod execution_tests {
    use super::*;
    use full_dive_core::ResultState;
    #[test]
    fn legacy_results_are_conservative() {
        let launch = Action::Launch(App::Notepad);
        assert_eq!(classify_result("1".into(), &launch, Ok("accepted".into())).status, ResultState::Dispatched);
        assert_eq!(classify_result("2".into(), &launch, Err("timeout".into())).status, ResultState::Uncertain);
        assert_eq!(classify_result("3".into(), &Action::ListWindows, Ok("list".into())).status, ResultState::Completed);
        assert_eq!(classify_result("4".into(), &Action::ListWindows, Err("error".into())).status, ResultState::Failed);
    }
    #[test]
    fn capabilities_are_local_data() {
        let report = capabilities();
        assert_eq!(report.platform, std::env::consts::OS);
        assert_eq!(report.version, full_dive_core::VERSION);
    }
    #[test]
    fn browser_lock_blocks_named_other_browsers_and_remaps_default(){
        let lock=Some(bridge::Browser::Brave);
        assert_eq!(apply_browser_lock(BrowserDispatch::Launch(Target::Default),lock).unwrap(),BrowserDispatch::Launch(Target::Brave));
        assert_eq!(apply_browser_lock(BrowserDispatch::NewTab(Target::Auto),lock).unwrap(),BrowserDispatch::NewTab(Target::Brave));
        assert_eq!(apply_browser_lock(BrowserDispatch::NewTab(Target::Default),lock).unwrap(),BrowserDispatch::NewTab(Target::Brave));
        assert!(apply_browser_lock(BrowserDispatch::Launch(Target::Chrome),lock).is_err());
        assert!(apply_browser_lock(BrowserDispatch::NewTab(Target::Edge),lock).is_err());
    }
    #[test]
    fn malformed_browser_action_rejected_before_io() {
        let result = execute(&Action::Browser(json!({"op":"new_tab","browser":"invalid"})));
        assert_eq!(result.status, ResultState::Rejected);
        assert_eq!(result.error_code.as_deref(), Some("invalid_browser_command"));
    }
    #[test]
    fn malformed_desktop_actions_rejected_before_io() {
        for action in [Action::DesktopClick("".into()), Action::DesktopSetText("x".repeat(4097)),
                       Action::Launch(App::Registered("bad\nname".into()))] {
            let result = execute(&action);
            assert_eq!(result.status, ResultState::Rejected);
            assert_eq!(result.error_code.as_deref(), Some("invalid_desktop_command"));
        }
    }
    #[test]
    fn non_platform_action_rejected_without_execution() {
        let result = execute(&Action::Help);
        assert_eq!(result.status, ResultState::Rejected);
        assert_eq!(result.error_code.as_deref(), Some("not_platform_action"));
    }
}
fn execute_desktop(command: DesktopCommand) -> Result<String, String> {
    command.validate().map_err(str::to_owned)?;
    match command.action {
        DesktopAction::Launch { app } => imp::launch(&app),
        DesktopAction::ActiveWindow => imp::active_window(),
        DesktopAction::ListWindows => imp::list_windows(),
        DesktopAction::InspectDesktop => powershell("inspect_desktop", ""),
        DesktopAction::FocusedElement => powershell("focused_element", ""),
        DesktopAction::InspectActiveWindow => desktop("inspect", ""),
        DesktopAction::ReadScreen => desktop("ocr", ""),
        DesktopAction::Click { label } => desktop("click", &label),
        DesktopAction::SetText { text } => desktop("set_text", &text),
    }
}
fn execute_inner(action:&Action)->Result<String,String>{
    match action{
        Action::Browser(cmd)=> {
            if cmd["op"]=="copy_url" || cmd["op"]=="copy_selection" {
                let v=browser(cmd)?;
                return set_clipboard(v.as_str().ok_or("Expected browser text.")?);
            }
            if cmd["op"]=="paste" {
                let content=powershell("read_clipboard","")?;
                return browser(&json!({"op":"paste_text","value":content})).map(display);
            }
            browser(cmd).map(display)
        }
        Action::ChangeDir(path)=>{
            std::env::set_current_dir(path).map_err(|e|e.to_string())?;
            Ok(std::env::current_dir().map_err(|e|e.to_string())?.display().to_string())
        }
        Action::System("pwd")=>Ok(std::env::current_dir().map_err(|e|e.to_string())?.display().to_string()),
        Action::System("ls")=>{
            let mut list=Vec::new();
            for entry in std::fs::read_dir(".").map_err(|e|e.to_string())? {
                let e=entry.map_err(|e|e.to_string())?;
                list.push(format!("{}{}",e.file_name().to_string_lossy(),if e.file_type().map_err(|e|e.to_string())?.is_dir(){"/"}else{""}));
            }
            list.sort();Ok(list.join("\n"))
        }
        Action::System("git status")=>{
            let output=std::process::Command::new("git").args(["--no-optional-locks","status","--short","--branch"]).output().map_err(|e|e.to_string())?;
            if !output.status.success(){return Err(String::from_utf8_lossy(&output.stderr).trim().into());}
            Ok(String::from_utf8_lossy(&output.stdout).into())
        }
        Action::System(s)=>powershell(s,""),
        _=>Err("Not an executable platform action.".into())
    }
}
pub fn set_clipboard(text:&str)->Result<String,String>{powershell("set_clipboard",text)}
pub fn get_clipboard()->Result<String,String>{powershell("read_clipboard","")}
#[cfg(windows)]
fn captured_audio(progress:&mut dyn FnMut(&str,&str), adaptive:bool)->Result<Vec<i16>,String>{
    crate::microphone::reset_finish();
    let samples=crate::microphone::capture(progress,adaptive)?.samples;
    prepare_audio(samples,progress)
}
#[cfg(windows)]
fn prepare_audio(mut samples:Vec<i16>,progress:&mut dyn FnMut(&str,&str))->Result<Vec<i16>,String>{
    let gain_on=std::env::var("FULL_DIVE_GAIN_MODE").as_deref()!=Ok("off");
    let g=crate::audio::normalize(&mut samples,gain_on);
    let summary=format!("Raw peak {:.1} dBFS, strongest RMS {:.1} dBFS; gain {:+.1} dB ({:.1}x); output peak {:.1} dBFS, RMS {:.1} dBFS",
        crate::audio::db(g.peak_before),crate::audio::db(g.rms_before),crate::audio::db(g.factor),g.factor,crate::audio::db(g.peak_after),crate::audio::db(g.rms_after));
    crate::debug_log::event("mic_gain",&summary);progress("gain",&summary);
    if g.peak_before<4.0/32768.0{return Err("Captured audio is effectively silent. Select the correct microphone and check its input gain.".into());}
    Ok(samples)
}
#[cfg(windows)]
pub fn mic_test(mut progress:impl FnMut(&str,&str))->Result<(),String>{captured_audio(&mut progress,false).map(|_|())}
#[cfg(not(windows))]
pub fn mic_test(_:impl FnMut(&str,&str))->Result<(),String>{Err("Microphone capture requires Windows.".into())}
#[cfg(windows)]
pub fn mic_devices()->String{crate::microphone::devices()}
#[cfg(not(windows))]
pub fn mic_devices()->String{"Microphone enumeration requires Windows.".into()}
#[cfg(windows)]
fn windows_recognize(wav:&[u8],progress:&mut dyn FnMut(&str,&str))->Result<String,String>{
    fixed_ps_progress(include_str!("../windows/local-tools.ps1"),"speech_listen",&crate::audio::base64(wav),false,Some(progress))
}
#[cfg(windows)]
pub fn speech_status()->String{
    match crate::whisper::locate(){Ok(dir)=>format!("Whisper Base English ready: {}",dir.display()),Err(e)=>e}
}
#[cfg(not(windows))]
pub fn speech_status()->String{"Offline speech requires Windows.".into()}
#[cfg(windows)]
pub enum ListenOutcome { Transcript { text:String, complete:bool }, Idle, Cancelled }
#[cfg(windows)]
pub fn listen(progress:impl FnMut(&str,&str))->Result<String,String>{
    crate::microphone::reset_finish();
    match listen_overlay(false,progress)? {
        ListenOutcome::Transcript{text,..}=>Ok(text),
        ListenOutcome::Idle|ListenOutcome::Cancelled=>Err("No speech captured.".into()),
    }
}
#[cfg(windows)]
pub fn listen_overlay(continuous:bool,mut progress:impl FnMut(&str,&str))->Result<ListenOutcome,String>{
    // UI resets Finish before enqueueing, rather than after a potential Stop click.
    if std::env::var("FULL_DIVE_DIRECT_SPEECH").as_deref()==Ok("1"){
        if continuous{return Err("Hands-free requires native PCM capture; disable direct SAPI mode.".into());}
        return windows_recognize(&[],&mut progress).map(|text|ListenOutcome::Transcript{text,complete:true});
    }
    let use_windows=std::env::var("FULL_DIVE_SPEECH_ENGINE").as_deref()==Ok("windows");
    let whisper_dir=if use_windows{None}else{Some(crate::whisper::locate()?)};
    let adaptive=std::env::var("FULL_DIVE_ADAPTIVE_LISTENING").as_deref()!=Ok("off");
    if continuous&&!adaptive{return Err("Hands-free requires adaptive listening. Remove the off override.".into());}
    let captured=crate::microphone::capture(&mut progress,adaptive)?;
    if continuous&&captured.stopped{return Ok(ListenOutcome::Cancelled);}
    if continuous&&!captured.detected_activity{return Ok(ListenOutcome::Idle);}
    // In hands-free mode, an utterance cut by the hard limit needs review.
    let complete=!continuous||captured.endpoint;
    let samples=prepare_audio(captured.samples,&mut progress)?;
    let wav=crate::audio::wave(&samples);
    let text=if let Some(dir)=whisper_dir{
        progress("transcribing","Whisper Base English — local CPU recognition. Microphone released.");
        progress("speech_engine","Whisper Base English");
        let started=std::time::Instant::now();
        let text=crate::whisper::transcribe(&dir,&wav)?;
        progress("confidence",&format!("Whisper Base English ({:.1}s). Review transcript; accuracy measured via comparison test.",started.elapsed().as_secs_f64()));
        text
    }else{
        progress("speech_engine","Windows Speech");
        progress("transcribing","Windows Speech — local recognition. Microphone released.");
        windows_recognize(&wav,&mut progress)?
    };
    Ok(ListenOutcome::Transcript{text,complete})
}
#[cfg(windows)]
pub fn whisper_self_test()->Result<String,String>{
    let dir=crate::whisper::locate()?;
    let encoded=powershell("speech_fixture","")?;
    let wav=crate::audio::decode_base64(&encoded)?;
    if wav.len()<44||&wav[..4]!=b"RIFF"||&wav[8..12]!=b"WAVE"{return Err("Offline TTS fixture did not produce a valid WAV header.".into());}
    crate::whisper::transcribe(&dir,&wav)
}
#[cfg(not(windows))]
pub fn whisper_self_test()->Result<String,String>{Err("Whisper self-test requires Windows.".into())}
type CompareResult=Vec<(&'static str,u128,Result<String,String>)>;
#[cfg(windows)]
pub fn compare_speech(mut progress:impl FnMut(&str,&str))->Result<CompareResult,String>{
    let dir=crate::whisper::locate()?;
    let samples=captured_audio(&mut progress,false)?;
    let wav=crate::audio::wave(&samples);
    progress("transcribing","Testing Windows Speech on captured audio...");
    let started=std::time::Instant::now();
    let old=windows_recognize(&wav,&mut progress);
    let old_elapsed=started.elapsed().as_millis();
    progress("transcribing","Testing Whisper Base English on identical audio...");
    let started=std::time::Instant::now();
    let new=crate::whisper::transcribe(&dir,&wav);
    let new_elapsed=started.elapsed().as_millis();
    Ok(vec![("Windows Speech",old_elapsed,old),("Whisper Base English",new_elapsed,new)])
}
#[cfg(not(windows))]
pub fn compare_speech(_:impl FnMut(&str,&str))->Result<CompareResult,String>{Err("Speech comparison requires Windows.".into())}
#[cfg(not(windows))]
pub fn listen(_:impl FnMut(&str,&str))->Result<String,String>{Err("Speech recognition requires Windows.".into())}
pub fn speak(text:&str)->Result<String,String>{powershell("speech_speak",text)}
pub fn voices()->Result<String,String>{powershell("speech_voices","")}
#[cfg(windows)]
pub(crate) fn encode_ps(script:&str)->String{
    let bytes:Vec<u8>=script.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let alphabet=b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out=String::new();
    for c in bytes.chunks(3){
        let n=((c[0] as u32)<<16)|((c.get(1).copied().unwrap_or(0) as u32)<<8)|c.get(2).copied().unwrap_or(0) as u32;
        for i in 0..4 {
            out.push(if (i==2&&c.len()<2)||(i==3&&c.len()<3){'='}else{alphabet[((n>>(18-6*i))&63) as usize] as char});
        }
    }
    out
}
#[cfg(windows)]
pub(crate) fn ps_path()->Result<std::path::PathBuf,String>{
    Ok(std::path::PathBuf::from(std::env::var_os("SystemRoot").ok_or("SystemRoot missing")?).join("System32").join("WindowsPowerShell").join("v1.0").join("powershell.exe"))
}
#[cfg(windows)]
fn powershell(op:&str,value:&str)->Result<String,String>{
    fixed_ps(include_str!("../windows/local-tools.ps1"),op,value,false)
}
#[cfg(windows)]
fn browser_launch(op:&str,value:&str)->Result<String,String>{
    fixed_ps(include_str!("../windows/browser-launch.ps1"),op,value,false)
}
#[cfg(not(windows))]
fn browser_launch(_: &str,_:&str)->Result<String,String>{Err("Browser launch requires Windows.".into())}
#[cfg(windows)]
fn desktop(op:&str,value:&str)->Result<String,String>{
    fixed_ps(include_str!("../windows/desktop.ps1"),op,value,false)
}
#[cfg(not(windows))]
fn desktop(_: &str,_:&str)->Result<String,String>{Err("Desktop automation requires Windows.".into())}
#[cfg(windows)]
fn fixed_ps(script:&str,op:&str,value:&str,remote:bool)->Result<String,String>{
    fixed_ps_progress(script,op,value,remote,None)
}
// A readable UI error; keep raw PowerShell CLIXML only in opt-in diagnostics.
#[cfg(any(windows,test))]
fn clean_helper_error(stderr:&str,op:&str)->String{
    let mut lines=Vec::new();
    for line in stderr.lines(){
        let line=line.trim().trim_start_matches('\u{feff}');
        if line.starts_with("<Objs")||line.starts_with("<?xml"){break;}
        if line.is_empty()||line=="#< CLIXML"||line.starts_with("FDW_SPEECH|"){continue;}
        lines.push(line);
    }
    if lines.is_empty(){format!("Windows helper {op} failed. Enable verbose logs for details.")}
    else{lines.join("\n").chars().take(1800).collect()}
}
#[cfg(windows)]
fn fixed_ps_progress(script:&str,op:&str,value:&str,remote:bool,progress:Option<&mut dyn FnMut(&str,&str)>)->Result<String,String>{
    // Fixed bundled code only, with untrusted text passed via stdin as data.
    use std::{io::{Write,Read,BufRead,BufReader},os::windows::process::CommandExt,process::{Command, Stdio,Output}};
    crate::debug_log::event("helper",&format!("Starting Windows helper: {op}"));
    let started=std::time::Instant::now();
    let encoded=encode_ps(script);
    if encoded.len()>32000{return Err("Windows helper script too long.".into());}
    let mut command=Command::new(ps_path()?);
    command.args(["-NoProfile","-NonInteractive","-STA","-EncodedCommand",&encoded])
        .env("MAX_CONTROL_OP",op).creation_flags(0x08000000)
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    if remote{command.env("OPENROUTER_API_KEY",crate::planner::api_key().ok_or("No OpenRouter API key.")?);}else{command.env_remove("OPENROUTER_API_KEY");}
    let mut child=command.spawn().map_err(|e|e.to_string())?;
    crate::debug_log::event("helper",&format!("{op} PID={}",child.id()));
    child.stdin.take().ok_or("No input pipe")?.write_all(value.as_bytes()).map_err(|e|e.to_string())?;
    let output=if let Some(notify)=progress{
        // Speech sends only tagged status metadata to stderr. Read it live while
        // independently draining stdout, which contains the final transcript.
        let mut stdout=child.stdout.take().ok_or("Missing helper stdout")?;
        let read_stdout=std::thread::spawn(move||{
            let mut data=Vec::new();stdout.read_to_end(&mut data).map(|_|data)
        });
        let mut stderr=BufReader::new(child.stderr.take().ok_or("Missing helper stderr")?);
        let mut raw=Vec::new();
        loop{
            let mut line=Vec::new();
            if stderr.read_until(b'\n',&mut line).map_err(|e|e.to_string())?==0{break;}
            let text=String::from_utf8_lossy(&line);
            if let Some((kind,detail))=text.trim().trim_start_matches('\u{feff}').strip_prefix("FDW_SPEECH|").and_then(|s|s.split_once('|')){
                crate::debug_log::event("speech",&format!("{kind}: {detail}"));
                notify(kind,detail);
            }else{raw.extend_from_slice(&line);}
        }
        let status=child.wait().map_err(|e|e.to_string())?;
        let stdout=read_stdout.join().map_err(|_|"Speech output reader failed".to_string())?.map_err(|e|e.to_string())?;
        Output{status,stdout,stderr:raw}
    }else{child.wait_with_output().map_err(|e|e.to_string())?};
    crate::debug_log::event("helper",&format!("{op} exit={:?} stdout_bytes={} stderr_bytes={} elapsed_ms={}",output.status.code(),output.stdout.len(),output.stderr.len(),started.elapsed().as_millis()));
    if !output.status.success(){crate::debug_log::detail("helper_error",&String::from_utf8_lossy(&output.stderr));return Err(clean_helper_error(&String::from_utf8_lossy(&output.stderr),op));}
    // Clipboard text is returned byte-for-byte; other operations can trim output.
    let s=String::from_utf8(output.stdout).map_err(|e|e.to_string())?;
    Ok(if op=="read_clipboard"{s}else{s.trim_end().into()})
}
#[cfg(windows)]
pub fn remote_request(payload:&Value)->Result<Value,String>{
    let result=fixed_ps(include_str!("../windows/openrouter.ps1"),"openrouter",&payload.to_string(),true)?;
    if result.len()>256*1024{return Err("Remote response was too large.".into());}
    serde_json::from_str(&result).map_err(|_|"Invalid OpenRouter JSON response.".into())
}
#[cfg(not(windows))]
pub fn remote_request(_: &Value)->Result<Value,String>{Err("OpenRouter adapter requires Windows.".into())}
#[cfg(not(windows))]
fn powershell(_: &str,_:&str)->Result<String,String>{Err("This action requires Windows.".into())}
#[cfg(windows)]
pub fn run_reviewed_powershell(code:&str)->Result<String,String>{
    use std::{os::windows::process::CommandExt,process::Command};
    if code.encode_utf16().count()>9000 {return Err("Script too long for the reviewed-command runner; save it manually instead.".into());}
    // Separate visible console; existing execution policy/security settings remain unchanged.
    Command::new(ps_path()?).args(["-NoProfile","-NoExit","-EncodedCommand",&encode_ps(code)])
        .creation_flags(0x10).spawn().map_err(|e|e.to_string())?;
    Ok("Started the reviewed PowerShell command in a new console; inspect its output.".into())
}
#[cfg(not(windows))]
pub fn run_reviewed_powershell(_: &str)->Result<String,String>{Err("This action requires Windows.".into())}

#[cfg(windows)]
mod imp {
    use super::App;
    use std::{ffi::c_void, os::windows::ffi::OsStrExt, path::PathBuf, ptr};
    type Hwnd = *mut c_void;
    #[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteW(hwnd: Hwnd, operation: *const u16, file: *const u16,
                         parameters: *const u16, directory: *const u16, show: i32) -> isize;
    }
    #[link(name = "user32")]
    extern "system" {
        fn GetForegroundWindow() -> Hwnd;
        fn GetWindowTextW(hwnd: Hwnd, text: *mut u16, max: i32) -> i32;
        fn IsWindowVisible(hwnd: Hwnd) -> i32;
        fn EnumWindows(callback: unsafe extern "system" fn(Hwnd, isize) -> i32, context: isize) -> i32;
    }

    fn shell_open(value: &std::ffi::OsStr) -> Result<String, String> {
        let target: Vec<u16> = value.encode_wide().chain(Some(0)).collect();
        if target[..target.len()-1].contains(&0) { return Err("Invalid target.".into()); }
        let verb: Vec<u16> = "open".encode_utf16().chain(Some(0)).collect();
        // One explicit target, no shell command string or user-provided arguments.
        let result = unsafe { ShellExecuteW(ptr::null_mut(), verb.as_ptr(), target.as_ptr(),
            ptr::null(), ptr::null(), 1) };
        crate::debug_log::event("shell_execute",&format!("ShellExecuteW returned {result} (values >32 indicate Windows accepted request, not completion)"));
        if result > 32 { Ok("Windows accepted the open request (not a page-load confirmation).".into()) }
        else { Err(format!("Windows rejected the request (ShellExecute code {result}).")) }
    }
    pub fn open(url: &str) -> Result<String, String> { shell_open(std::ffi::OsStr::new(url)) }
    pub fn launch(app: &App) -> Result<String, String> {
        let root = PathBuf::from(std::env::var_os("SystemRoot").ok_or("SystemRoot not available.")?);
        let path = match app {
            App::Notepad => root.join("System32").join("notepad.exe"),
            App::Calculator => root.join("System32").join("calc.exe"),
            App::Explorer => root.join("explorer.exe"),
            App::PowerShell => root.join("System32").join("WindowsPowerShell").join("v1.0").join("powershell.exe"),
            App::Chrome => {
                // ShellExecute resolves a fixed executable via registered App Paths or a standard install.
                // No user-provided executable or shell arguments.
                for var in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
                    if let Some(base)=std::env::var_os(var) {
                        let chrome=PathBuf::from(base).join("Google").join("Chrome").join("Application").join("chrome.exe");
                        if chrome.is_file(){return shell_open(chrome.as_os_str());}
                    }
                }
                return super::powershell("open_chrome", "");
            }
            App::Brave => return super::browser_launch("browser_launch","brave"),
            App::Edge => return super::browser_launch("browser_launch","edge"),
            App::Registered(name) => return super::powershell("open_app",name),
        };
        shell_open(path.as_os_str())
    }
    fn title(hwnd: Hwnd) -> Option<String> {
        if hwnd.is_null() { return None; }
        let mut buf = [0u16; 1024];
        let count = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
        if count <= 0 { None } else {
            Some(String::from_utf16_lossy(&buf[..count as usize]))
        }
    }
    pub fn active_window() -> Result<String, String> {
        title(unsafe { GetForegroundWindow() }).ok_or_else(|| "No foreground window title available.".into())
    }
    unsafe extern "system" fn collect(hwnd: Hwnd, context: isize) -> i32 {
        if IsWindowVisible(hwnd) != 0 {
            if let Some(name) = title(hwnd) {
                let windows = &mut *(context as *mut Vec<String>);
                windows.push(name);
            }
        }
        1
    }
    pub fn list_windows() -> Result<String, String> {
        let mut windows: Vec<String> = Vec::new();
        // EnumWindows calls back synchronously; the vector outlives the enumeration.
        let ok = unsafe { EnumWindows(collect, (&mut windows as *mut Vec<String>) as isize) };
        if ok == 0 { return Err("Window enumeration failed.".into()); }
        if windows.is_empty() { return Ok("No titled visible windows found.".into()); }
        Ok(windows.into_iter().enumerate().map(|(i, s)| format!("{}: {}", i+1, s)).collect::<Vec<_>>().join("\n"))
    }
}
#[cfg(not(windows))]
mod imp {
    use super::App;
    fn unsupported() -> Result<String, String> { Err("Native actions require Windows. Try --dry-run to inspect routing.".into()) }
    pub fn open(_: &str) -> Result<String, String> { unsupported() }
    pub fn launch(_: &App) -> Result<String, String> { unsupported() }
    pub fn active_window() -> Result<String, String> { unsupported() }
    pub fn list_windows() -> Result<String, String> { unsupported() }
}

#[cfg(test)]
mod helper_error_tests{
    use super::clean_helper_error;
    #[test] fn hides_powershell_progress_xml(){
        assert_eq!(clean_helper_error("#< CLIXML\r\nNo speech recognized.\r\n<Objs Version=\"1.1.0.1\">progress</Objs>","speech_listen"),"No speech recognized.");
        assert!(clean_helper_error("#< CLIXML\n<Objs>progress</Objs>","speech_listen").contains("Enable verbose"));
    }
}
