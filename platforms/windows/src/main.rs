mod bridge;
mod audio;
#[cfg(windows)]
mod microphone;
#[cfg(windows)]
mod whisper;
mod debug_log;
mod platform;
mod router;
mod overlay;
#[cfg(windows)]
mod native_ui;
mod planner;
use router::Action;
use full_dive_core::context::{Context, Pending};
use std::io::{self,Write};
use std::time::{Duration,Instant};
use serde_json::json;

const HELP:&str=include_str!("../COMMANDS.txt");
const EXPIRY:Duration=Duration::from_secs(120);
struct Prepared { code:String, at:Instant }
#[derive(Default)]
struct Session {
    speak:bool,
    observer:Option<Box<dyn Fn(&str,&str)>>,
    overlay_mode:bool,
    awaiting_run:bool,
    remote_task:Option<planner::Task>,
    prepared:Option<Prepared>,
    context:Context,
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
enum AutoReview { PendingApproval, ExplicitReview, NoDeterministicMatch, OutsideRoutinePolicy }
impl AutoReview {
    fn code(self)->&'static str {
        match self {
            Self::PendingApproval=>"pending_approval",
            Self::ExplicitReview=>"explicit_review",
            Self::NoDeterministicMatch=>"no_deterministic_match",
            Self::OutsideRoutinePolicy=>"outside_routine_policy",
        }
    }
    fn message(self)->&'static str {
        match self {
            Self::PendingApproval=>"Review required: an earlier approval is pending. Resolve or cancel it first.",
            Self::ExplicitReview=>"Review required: this command needs explicit manual control.",
            Self::NoDeterministicMatch=>"Review required: no valid local command matched the transcript. Check the wording.",
            Self::OutsideRoutinePolicy=>"Review required: this action is outside the routine automatic allowlist.",
        }
    }
}
fn prefer_browser_launch(input:&str,action:Action,selection:bridge::Selection)->Action{
    if action==Action::Launch(router::App::Chrome)&&full_dive_core::router::generic_browser_launch(input){
        if let bridge::Selection::Explicit(browser)=selection{
            return Action::Launch(match browser{
                bridge::Browser::Chrome=>router::App::Chrome,
                bridge::Browser::Brave=>router::App::Brave,
                bridge::Browser::Edge=>router::App::Edge,
            });
        }
    }
    action
}
fn get_block(index:Option<usize>)->Result<(String,String),String>{
    let value=platform::browser(&json!({"op":"code_block","value":index}))?;
    let code=value["code"].as_str().ok_or("Code block did not contain text.")?.to_owned();
    let language=value["language"].as_str().unwrap_or("").to_owned();
    Ok((code,language))
}
fn is_powershell(language:&str)->bool{
    language.split_whitespace().any(|s|matches!(s.to_ascii_lowercase().as_str(),"powershell"|"language-powershell"|"language-ps1"|"ps1"|"language-pwsh"|"pwsh"|"lang-powershell"))
}
fn preview(code:&str){
    // Debug-format each line to keep control codes from writing directly to the terminal.
    // The exact original string, not this presentation, is retained for execution.
    println!("--- REVIEW POWERSHELL COMMAND (exact text, escaped for display) ---");
    for line in code.split('\n') { println!("{line:?}"); }
    println!("--- END PREVIEW ---");
}
impl Session {
    fn status(&self, phase:&str, detail:&str){
        debug_log::event("phase",phase);
        // Full text only with explicit verbose opt-in.
        debug_log::detail(phase,detail);
        if let Some(observer)=&self.observer{observer(phase,detail);}
    }
    fn respond(&self,text:&str){
        println!("{text}");
        self.status("result",text);
        if self.speak && !text.trim().is_empty(){
            // The complete response remains in the console; long UI dumps are not read aloud.
            let spoken=if text.chars().count()>1200 {"Long result displayed in the console."}else{text};
            self.status("speaking","Speaking locally");
            if let Err(e)=platform::speak(spoken){eprintln!("Local speech output unavailable: {e}");self.status("error",&format!("Local speech output unavailable: {e}"));}
            else{self.status("result",text);}
        }
    }
    fn reply_ai(&self,text:&str){
        println!("{text}");
        self.status("result",text);
        if self.speak && !text.trim().is_empty(){
            self.status("speaking","Speaking model response locally");
            if let Err(e)=platform::speak(text){self.status("error",&format!("Local speech output unavailable: {e}"));}
            else{self.status("result",text);}
        }
    }
    fn ask_remote(&mut self,mut task:planner::Task)->(bool,bool){
        self.context.clear();
        let result=planner::plan(&task,|phase,detail|self.status(phase,detail));
        match result{
            Ok(reply)=>{
                let info=format!("{} · {} tokens",reply.model,reply.tokens.map(|v|v.to_string()).unwrap_or("unknown".into()));
                println!("[OpenRouter | {info}]");
                self.status("model_info",&info);
                match reply.decision{
                    planner::Decision::Answer(text)=>{task.finished=true;self.reply_ai(&text);}
                    planner::Decision::Escalate(text)=>{
                        task.finished=true;self.reply_ai(&format!("The configured models need more information: {text}"));
                    }
                    planner::Decision::Action(proposal)=>{
                        let detail=format!("Proposed action: {}\n\n{}\n\nModel: {info}\n\nType 'approve action' to run this one command, or 'reject action' to cancel. Expires in two minutes.",proposal.command,proposal.explanation);
                        self.status("preview",&detail);
                        println!("{detail}");
                        if self.speak{
                            self.status("speaking","Speaking action proposal locally");
                            if let Err(e)=platform::speak(&format!("Proposed command: {}. {}. Approve or reject this action.",proposal.command,proposal.explanation)){self.status("error",&format!("Offline speech unavailable: {e}"));}
                            self.status("preview",&detail);
                        }
                        task.pending=Some(proposal);
                    }
                }
                self.remote_task=Some(task);
                (true,true)
            }
            Err(e)=>{eprintln!("{e}");self.status("error",&e);self.remote_task=Some(task);(true,false)}
        }
    }
    fn approve_remote(&mut self)->(bool,bool){
        let Some(mut task)=self.remote_task.take() else{self.status("error","No remote action is pending.");return (true,false)};
        let Some(proposal)=task.pending.take() else{self.remote_task=Some(task);self.status("error","No remote action is pending.");return (true,false)};
        if !proposal.valid(){self.remote_task=Some(task);self.status("error","Remote proposal expired. Ask again.");return (true,false);}
        self.status("executing",&overlay::summary(&proposal.action));
        match platform::execute(&proposal.action).into_legacy(){
            Ok(result)=>{
                task.record(&proposal.command,&result);
                let message=if task.finished{format!("{result}\n\nTask reached the six-step limit. Start a new request if needed.")}
                    else{format!("{result}\n\nTo share this text result with OpenRouter and plan the next step, type 'ai continue'.")};
                self.remote_task=Some(task);self.respond(&message);(true,true)
            }
            Err(e)=>{
                task.record(&proposal.command,&format!("FAILED: {e}"));
                self.remote_task=Some(task);
                self.status("error",&format!("{e}\nInspect manually; type 'ai continue' only if you want to share the failure text and plan the next step."));
                (true,false)
            }
        }
    }
    fn resolve(&mut self,input:&str)->Result<Action,String>{
        self.context.resolve(input).map(|action|prefer_browser_launch(input,action,bridge::selection()))
    }
    fn handle(&mut self,input:&str,dry:bool,interactive:bool)->(bool,bool){
        debug_log::event("command","Received command");
        debug_log::detail("input",input);
        let started=Instant::now();
        let outcome=self.handle_inner(input,dry,interactive);
        debug_log::event("command",&format!("completed success={} keep_running={} elapsed_ms={}",outcome.1,outcome.0,started.elapsed().as_millis()));
        outcome
    }
    fn handle_inner(&mut self,input:&str,dry:bool,interactive:bool)->(bool,bool){
        self.status("routing","Matching local command rules");
        let lower=input.to_ascii_lowercase();
        if let Some(name)=lower.strip_prefix("use browser "){
            let Some(selected)=bridge::Selection::parse(name.trim()) else {
                self.status("error","Use browser auto, chrome, brave or edge.");
                return (true,false);
            };
            if dry{
                self.status("result","Dry run: browser selection unchanged.");
                return (true,true);
            }
            if let Err(error)=bridge::select(selected){self.status("error",&error);return (true,false);}
            self.context.clear();
            self.remote_task=None;
            self.status("browser_selected",selected.name());
            self.respond(&format!("Browser selection: {}. Earlier AI task cleared.",selected.name()));
            return (true,true);
        }
        if lower=="ai status"{self.respond(&planner::configuration());return (true,true);}
        if lower=="ai reset"||lower=="reject action"{
            self.remote_task=None;self.respond("Remote proposal and task cleared. Nothing executed.");return (true,true);
        }
        if lower=="approve action"{
            if dry{self.status("result","Dry run: no remote action executed.");return (true,true);}
            return self.approve_remote();
        }
        if lower=="ai continue"{
            if dry{self.status("result","Dry run: no text sent to OpenRouter.");return (true,true);}
            if let Some(task)=self.remote_task.take(){
                if task.can_continue(){return self.ask_remote(task);}
                self.remote_task=Some(task);
            }
            self.status("error","No approved tool result to continue, or a proposal is awaiting review or task is finished.");
            return (true,false);
        }
        if lower.starts_with("ask ai "){
            let goal=input[7..].trim();
            if goal.is_empty(){self.status("error","Enter a question or task after ask ai.");return (true,false);}
            if dry{self.status("result","Dry run: no text sent to OpenRouter.");return (true,true);}
            return self.ask_remote(planner::Task::new(goal));
        }
        // Overlay confirmation is always typed separately. No shell is launched from a transcript.
        if self.overlay_mode && input=="RUN" && self.awaiting_run {
            self.awaiting_run=false;
            let result=self.prepared.take().ok_or("No command is prepared.".to_owned()).and_then(|task|{
                if task.at.elapsed()>EXPIRY{return Err("Prepared command expired.".into());}
                self.status("executing","Running reviewed PowerShell in a separate console");
                platform::run_reviewed_powershell(&task.code)
            });
            match result{Ok(text)=>{self.respond(&text);return (true,true);},Err(e)=>{self.status("error",&e);return (true,false);}}
        }
        let action=match self.resolve(input){
            Ok(a)=>a,
            Err(e)=>{
                if !dry && planner::auto_fallback() && e.starts_with("Command not recognized") && !input.trim().is_empty(){
                    debug_log::event("router","No local rule matched; falling back to configured model");
                    return self.ask_remote(planner::Task::new(input));
                }
                debug_log::event("router_error",&e);
                eprintln!("{e}");self.status("error",&e);return (true,false);
            }
        };
        self.handle_resolved(action,dry,interactive)
    }
    // Probe a copy so a transcript requiring review cannot consume a pending fragment
    // or mutate the live context. This path never invokes AI fallback or shell review.
    fn automatic_candidate(&self,input:&str)->Result<(Context,Action),AutoReview>{
        if self.prepared.is_some() || self.awaiting_run ||
            self.remote_task.as_ref().and_then(|task|task.pending.as_ref()).is_some() {
            return Err(AutoReview::PendingApproval);
        }
        let lower=input.trim().trim_end_matches(['.','!','?']).trim().to_ascii_lowercase();
        if lower.starts_with("use browser ") || lower.starts_with("ask ai") || lower.starts_with("ai ") ||
            matches!(lower.as_str(),"run"|"approve action"|"reject action") {
            return Err(AutoReview::ExplicitReview);
        }
        let mut context=self.context.clone();
        let action=context.resolve(input).map_err(|_|AutoReview::NoDeterministicMatch)?;
        let action=prefer_browser_launch(input,action,bridge::selection());
        if matches!(&action,Action::Browser(v) if v["op"]=="close_tab") &&
            !matches!(lower.as_str(),"close tab"|"close the tab"|"close this tab"|"close current tab"|"close the current tab"|"remove this tab"|"remove the current browser tab"){
            return Err(AutoReview::OutsideRoutinePolicy);
        }
        if !full_dive_core::permission::ExecutionMode::Automatic.allows_voice_action(&action){
            return Err(AutoReview::OutsideRoutinePolicy);
        }
        Ok((context,action))
    }
    #[cfg(windows)]
    fn handle_automatic(&mut self,input:&str)->Result<(),AutoReview>{
        let (context,action)=self.automatic_candidate(input)?;
        self.context=context;
        self.status("auto_dispatched","Automatic mode accepted a local command.");
        // Execute exactly the action that passed policy, without routing the text again.
        let _=self.handle_resolved(action,false,true);
        Ok(())
    }
    fn handle_resolved(&mut self,action:Action,dry:bool,interactive:bool)->(bool,bool){
        debug_log::event("router",&overlay::summary(&action));
        debug_log::detail("router",&format!("Selected rule: {action:?}"));
        if !matches!(&action,Action::Help|Action::Cancel|Action::Quit) && self.remote_task.as_ref().and_then(|task|task.pending.as_ref()).is_some(){
            self.remote_task=None;
            self.status("result","Earlier model proposal cleared because another command was selected.");
        }
        match &action {
            Action::Quit=>return (false,true),
            Action::Help=>{println!("{HELP}");self.status("result",HELP);return (true,true);}
            Action::NeedOpen=>{self.context.prompt(Pending::Open);self.respond("What should I open?");return (true,true);}
            Action::NeedSearch=>{self.context.prompt(Pending::Search);self.respond("Search for what?");return (true,true);}
            Action::Say(s)=>{self.respond(s);return (true,true);}
            Action::Cancel=>{self.context.clear();self.prepared=None;self.awaiting_run=false;self.remote_task=None;self.respond("Cancelled. No pending command.");return (true,true);}
            Action::Browser(v) if v["op"]=="find" => {self.context.prompt(Pending::Find);self.respond("Find what on this page?");return (true,true);}
            _=>{}
        }
        if dry{
            println!("[rules | AI tokens: 0] {action:?}\nDry run: no action executed.");
            self.status("result",&format!("Dry run: {}. No action taken.",overlay::summary(&action)));
            self.context.record(&action);
            return (true,true);
        }
        println!("[rules | AI tokens: 0]");
        self.status("executing",&overlay::summary(&action));
        let outcome=match &action{
            Action::CopyBlock(index)=>get_block(*index).and_then(|(code,_)|platform::set_clipboard(&code)),
            Action::PrepareBlock(index)=>{
                self.prepared=None;self.awaiting_run=false;
                if !interactive { Err("Preparing code requires the interactive session.".into()) }
                else{get_block(*index).and_then(|(code,language)|{
                    if !is_powershell(&language) {
                        return Err("Only explicitly labeled PowerShell blocks can be run on Windows. Copy/review the block manually, then use 'prepare clipboard powershell' if it is valid PowerShell.".into());
                    }
                    self.prepare(code)
                })}
            }
            Action::PrepareClipboard=>{
                self.prepared=None;self.awaiting_run=false;
                if !interactive{Err("Preparing code requires the interactive session.".into())}
                else{platform::get_clipboard().and_then(|code|self.prepare(code))}
            }
            Action::RunPrepared=>{
                if !interactive{Err("Running a prepared command requires the interactive session.".into())}
                else if self.overlay_mode{
                    if let Some(task)=self.prepared.as_ref().filter(|task|task.at.elapsed()<=EXPIRY){
                        self.awaiting_run=true;
                        self.status("preview",&format!("Review PowerShell carefully. Type RUN in the command box to confirm.\n\n{}",task.code));
                        Ok("Awaiting typed RUN confirmation.".into())
                    }else{self.prepared=None;self.awaiting_run=false;Err("No unexpired prepared command.".into())}
                }
                else{self.run_prepared()}
            }
            _=>platform::execute(&action).into_legacy()
        };
        match outcome{
            Ok(result)=>{self.respond(&result);self.context.record(&action);(true,true)}
            Err(e)=>{eprintln!("Action failed: {e}");self.status("error",&e);self.context.clear();(true,false)}
        }
    }
    fn prepare(&mut self,code:String)->Result<String,String>{
        if code.trim().is_empty(){return Err("Code is empty.".into());}
        if code.encode_utf16().count()>9000{return Err("Code is too long for the reviewed-command runner.".into());}
        platform::set_clipboard(&code)?;
        preview(&code);
        self.status("preview",&code);
        self.prepared=Some(Prepared{code,at:Instant::now()});
        Ok("Prepared for 120 seconds. Review carefully. Type 'run the command' or 'cancel command'.".into())
    }
    fn run_prepared(&mut self)->Result<String,String>{
        let task=self.prepared.take().ok_or("No command is prepared.")?;
        if task.at.elapsed()>EXPIRY{return Err("Prepared command expired.".into());}
        preview(&task.code);
        print!("This executes code with your Windows account permissions. Type RUN to confirm: ");
        io::stdout().flush().map_err(|e|e.to_string())?;
        let mut answer=String::new();
        io::stdin().read_line(&mut answer).map_err(|e|e.to_string())?;
        if answer.trim()!="RUN"||task.at.elapsed()>EXPIRY{return Err("Command cancelled or expired.".into());}
        platform::run_reviewed_powershell(&task.code)
    }
}
// Small key=value settings file. Only known preferences, never credentials.
fn config_entries(text:&str)->Result<Vec<(&'static str,String)>,String>{
    let mut entries=Vec::new();
    if text.len()>16384{return Err("config.txt exceeds 16 KiB.".into());}
    for (index,line) in text.trim_start_matches('\u{feff}').lines().enumerate(){
        let line=line.trim();
        if line.is_empty()||line.starts_with('#'){continue;}
        let (key,value)=line.split_once('=').ok_or_else(||format!("config.txt line {} needs key=value.",index+1))?;
        let key=key.trim().to_ascii_lowercase();
        let value=value.trim();
        let lower=value.to_ascii_lowercase();
        let on_off=matches!(lower.as_str(),"on"|"off");
        let digit=|min,max|value.parse::<u32>().ok().filter(|n|*n>=min&&*n<=max).is_some();
        let (name,valid,converted)=match key.as_str(){
            "browser"=>("FULL_DIVE_BROWSER",bridge::Selection::parse(&lower).is_some(),lower.clone()),
            "auto_run"=>("FULL_DIVE_AUTO_RUN",on_off,lower.clone()),
            "continuous_listening"=>("FULL_DIVE_CONTINUOUS",on_off,lower.clone()),
            "voice_responses"=>("FULL_DIVE_VOICE_RESPONSES",on_off,lower.clone()),
            "adaptive_listening"=>("FULL_DIVE_ADAPTIVE_LISTENING",on_off,lower.clone()),
            "verbose_logging"=>("FULL_DIVE_DEBUG",on_off,if lower=="on"{"1"}else{"0"}.into()),
            "mic_gain"=>("FULL_DIVE_GAIN_MODE",on_off,lower.clone()),
            "record_seconds"=>("FULL_DIVE_RECORD_SECONDS",digit(2,20),value.into()),
            "microphone_device"=>("FULL_DIVE_MIC_DEVICE",digit(0,65535),value.into()),
            "whisper_threads"=>("FULL_DIVE_WHISPER_THREADS",digit(1,16),value.into()),
            "speech_engine"=>("FULL_DIVE_SPEECH_ENGINE",matches!(lower.as_str(),"whisper"|"windows"),lower.clone()),
            "speech_voice"=>("FULL_DIVE_SPEECH_VOICE",!value.is_empty(),value.into()),
            "speech_culture"=>("FULL_DIVE_SPEECH_CULTURE",!value.is_empty(),value.into()),
            "opaque_overlay"=>("FULL_DIVE_OPAQUE",on_off,if lower=="on"{"1"}else{"0"}.into()),
            "ai_models"=>("FULL_DIVE_MODELS",true,value.into()),
            "ai_advanced_models"=>("FULL_DIVE_ADVANCED_MODELS",true,value.into()),
            "ai_auto_fallback"=>("FULL_DIVE_AUTO_AI",on_off,if lower=="on"{"1"}else{"0"}.into()),
            _=>return Err(format!("Unknown config.txt setting on line {}.",index+1)),
        };
        if !valid||value.chars().any(char::is_control){return Err(format!("Invalid config.txt value on line {}.",index+1));}
        entries.push((name,converted));
    }
    Ok(entries)
}
fn load_config()->Result<(),String>{
    let Some(base)=std::env::var_os("LOCALAPPDATA") else{return Ok(());};
    let path=std::path::PathBuf::from(base).join("FullDiveWindows").join("config.txt");
    let text=match std::fs::read_to_string(&path){
        Ok(text)=>text,
        Err(e) if e.kind()==std::io::ErrorKind::NotFound=>return Ok(()),
        Err(e)=>return Err(format!("Cannot read config.txt: {e}")),
    };
    // Parse all entries before applying any. Startup is still single-threaded.
    for (key,value) in config_entries(&text)?{std::env::set_var(key,value);}
    Ok(())
}
fn main(){
    let mut args:Vec<String>=std::env::args().skip(1).collect();
    const EXT_ID:&str=include_str!("../windows/extension-id.txt");
    let origin=format!("chrome-extension://{}/",EXT_ID.trim());
    let host_mode=args.first().map(String::as_str)==Some("--native-host") ||
        args.first().map(|s|s.trim_end_matches('/'))==Some(origin.trim_end_matches('/'));
    // Native hosts use their own fixed identity, independent of user overlay preferences.
    if !host_mode{
        if let Err(error)=load_config(){eprintln!("{error}");std::process::exit(2);}
        if let Ok(name)=std::env::var("FULL_DIVE_BROWSER"){
            let Some(selected)=bridge::Selection::parse(&name) else {eprintln!("Invalid browser setting.");std::process::exit(2);};
            if let Err(error)=bridge::select(selected){eprintln!("{error}");std::process::exit(2);}
        }
    }
    planner::init_credentials();
    let mut verbose=std::env::var("FULL_DIVE_DEBUG").as_deref()==Ok("1");
    if args.first().map(String::as_str)==Some("--debug"){verbose=true;args.remove(0);}
    if args.first().map(String::as_str)==Some("--browser"){
        let Some(selected)=args.get(1).and_then(|name|bridge::Selection::parse(name)) else {
            eprintln!("Use --browser auto|chrome|brave|edge before other options.");
            std::process::exit(2);
        };
        if let Err(error)=bridge::select(selected){eprintln!("{error} Edit config.txt and restart to change browsers.");std::process::exit(2);}
        args.drain(..2);
    }
    if args.first().map(String::as_str)==Some("--overlay") && args.get(1).map(String::as_str)==Some("--debug"){verbose=true;args.remove(1);}
    debug_log::init(verbose);
    // Chrome invokes this same executable with its extension origin as argv[1].
    // The installer registers a dedicated launcher batch-free via native host manifest,
    // so the origin itself is the native-host mode selector.
    if host_mode{
        debug_log::event("startup","Browser native host mode");
        if let Err(e)=bridge::host(){debug_log::detail("host_error",&e);eprintln!("{e}");std::process::exit(1);}
        return;
    }
    if args.first().map(String::as_str)==Some("--overlay") || (cfg!(windows) && args.is_empty()){
        debug_log::event("startup","Overlay mode");
        println!("Diagnostic log: {}",debug_log::path());
        if let Err(e)=overlay::run(){debug_log::event("overlay_error",&e);eprintln!("Overlay failed: {e}");std::process::exit(1);}
        debug_log::event("shutdown","Overlay message loop exited normally");
        return;
    }
    if args.first().map(String::as_str)==Some("--cli"){args.remove(0);}
    let mut dry=false;
    let mut voice=false;
    let mut speak=false;
    loop {
        match args.first().map(String::as_str) {
            Some("--dry-run")=>dry=true,
            Some("--voice")=>{voice=true;speak=true;},
            Some("--speak")=>speak=true,
            Some("--mic-devices")=>{println!("{}",platform::mic_devices());return;},
            Some("--mic-test")=>{
                println!("Capture and gain test only. Audio is not saved or transcribed.");
                match platform::mic_test(|_,detail|println!("{detail}")){
                    Ok(())=>println!("Microphone capture completed."),
                    Err(e)=>{eprintln!("{e}");std::process::exit(1);}
                }
                return;
            },
            Some("--whisper-self-test")=>{
                println!("Known local TTS sample: Open YouTube.\nNo microphone access, no actions executed, no audio saved.");
                match platform::whisper_self_test(){
                    Ok(text)=>{
                        let (errors,count)=audio::word_errors("open YouTube",&text);
                        println!("Whisper recognized: {text}\nWord errors: {errors}/{count}");
                        debug_log::detail("self_test_transcript",&text);
                        if errors!=0{std::process::exit(1);}
                    }
                    Err(e)=>{eprintln!("Whisper self-test failed: {e}");std::process::exit(1);}
                }
                return;
            },
            Some("--browser-status")=>{println!("{}",serde_json::to_string_pretty(&bridge::status()).expect("serializable bridge status"));return;},
            Some("--capabilities")=>{println!("{}",serde_json::to_string_pretty(&platform::capabilities()).expect("serializable capability report"));return;},
            Some("--speech-status")=>{println!("{}",platform::speech_status());return;},
            Some("--speech-compare")=>{
                let reference=args.get(1..).unwrap_or(&[]).join(" ");
                let reference=if reference.trim().is_empty(){"open YouTube"}else{reference.trim()};
                println!("Speak exactly: {reference}\nWait for Speak now. Neither transcript will be executed.");
                match platform::compare_speech(|_,detail|println!("{detail}")){
                    Ok(results)=>{
                        for (engine,elapsed,result) in results{
                            match result{
                                Ok(text)=>{
                                    let (errors,count)=audio::word_errors(reference,&text);
                                    let wer=if count==0{0.0}else{100.0*errors as f64/count as f64};
                                    let route_match=match(router::route(reference),router::route(audio::spoken_command(&text))){(Ok(a),Ok(b))=>a==b,_=>false};
                                    println!("\n{engine}: {text}\nWord errors: {errors}/{count} (WER {wer:.0}%) | Local rule match: {route_match} | Decode: {elapsed} ms");
                                    debug_log::event("speech_compare",&format!("{engine}: errors={errors}/{count} route_match={route_match} elapsed_ms={elapsed}"));
                                    debug_log::detail("transcript",&text);
                                }
                                Err(e)=>{println!("\n{engine}: FAILED: {e} ({elapsed} ms)");debug_log::detail("speech_compare_error",&e);}
                            }
                        }
                    }
                    Err(e)=>{eprintln!("{e}");std::process::exit(1);}
                }
                return;
            },
            Some("--check-automatic")=>{
                let text=args.get(1..).unwrap_or(&[]).join(" ");
                let session=Session::default();
                match session.automatic_candidate(audio::spoken_command(&text)){
                    Ok((_,action))=>println!("Automatic eligible: {} (no action executed).",overlay::summary(&action)),
                    Err(reason)=>println!("{} ({}) No action executed.",reason.message(),reason.code()),
                }
                return;
            },
            Some("--speech-test")=>{
                println!("Testing offline microphone only. No command will be executed.");
                match platform::listen(|_,detail|println!("{detail}")){
                    Ok(text)=>{debug_log::detail("transcript",&text);println!("Recognized: {text}");}
                    Err(e)=>{eprintln!("Offline recognition failed: {e}");std::process::exit(1);}
                }
                return;
            },
            Some("--voices")=>{match platform::voices(){Ok(v)=>println!("{v}"),Err(e)=>{eprintln!("{e}");std::process::exit(1);}}return;},
            _=>break,
        }
        args.remove(0);
    }
    if dry && voice { eprintln!("Dry run cannot access the microphone. Type commands instead."); return; }
    if dry {speak=false;}
    let mut delay=0u64;
    if args.first().map(String::as_str)==Some("--delay-ms"){
        delay=args.get(1).and_then(|s|s.parse::<u64>().ok()).filter(|v|*v<=10000).unwrap_or_else(||{eprintln!("Delay must be 0–10000 ms.");std::process::exit(2)});
        args.drain(..2);
    }
    if args.first().map(String::as_str)==Some("--help"){println!("{HELP}");return;}
    let mut session=Session{ speak, ..Session::default() };
    if !args.is_empty(){
        if !dry && delay>0{std::thread::sleep(Duration::from_millis(delay));}
        let (_,success)=session.handle(&args.join(" "),dry,false);
        if !success{std::process::exit(1);}
        return;
    }
    println!("Full Dive Windows v0.4.7 | Local commands only | Type help or quit.");
    if voice { println!("Offline voice: press Enter to listen, or type a command. Transcripts require review before execution."); }
    loop{
        print!("> ");if io::stdout().flush().is_err(){break;}
        let mut line=String::new();
        match io::stdin().read_line(&mut line){
            Ok(0)|Err(_)=>break,
            Ok(_) if line.trim().is_empty() && voice=>{
                println!("Initializing microphone. Wait for Speak now.");
                match platform::listen(|_,detail|println!("{detail}")){
                    Ok(transcript) if !transcript.trim().is_empty()=>{
                        println!("Heard: {transcript}");
                        print!("Press Enter to execute, or type anything to discard: ");
                        if io::stdout().flush().is_err(){break;}
                        let mut confirm=String::new();
                        match io::stdin().read_line(&mut confirm) {
                            Ok(n) if n>0 && confirm.trim().is_empty()=>{
                                if delay>0{std::thread::sleep(Duration::from_millis(delay));}
                                if !session.handle(audio::spoken_command(&transcript),false,true).0 {break;}
                            }
                            _=>println!("Discarded transcript."),
                        }
                    }
                    Ok(_)=>eprintln!("No transcript."),
                    Err(e)=>eprintln!("Offline recognition failed: {e}"),
                }
            },
            Ok(_) if line.trim().is_empty()=>continue,
            Ok(_)=>{
                if !dry && delay>0{std::thread::sleep(Duration::from_millis(delay));}
                if !session.handle(line.trim_end_matches(['\r','\n']),dry,true).0 {break;}
            }
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn pending_followups(){
        let mut s=Session::default();assert!(s.handle("open",true,true).1);
        assert_eq!(s.resolve("github").unwrap(),Action::OpenUrl("https://github.com".into()));
        assert!(s.handle("find on page",true,true).1);
        assert_eq!(s.resolve("Rust").unwrap(),Action::Browser(json!({"op":"find_text","value":"Rust"})));
        assert!(s.handle("search",true,true).1);
        assert_eq!(s.resolve("cancel").unwrap(),Action::Cancel);
    }
    #[test] fn dry_run_never_stages(){
        let mut s=Session::default();assert!(s.handle("prepare block 1",true,true).1);
        assert!(s.prepared.is_none());assert!(s.handle("run the command",true,true).1);
    }
    #[test] fn plain_text_configuration_is_bounded_and_validated(){
        let settings=config_entries("\u{feff}# preferences\nbrowser=brave\nauto_run=on\nvoice_responses=off\nrecord_seconds=10\n").unwrap();
        assert_eq!(settings[0],("FULL_DIVE_BROWSER","brave".into()));
        assert_eq!(settings[1],("FULL_DIVE_AUTO_RUN","on".into()));
        assert_eq!(settings[2],("FULL_DIVE_VOICE_RESPONSES","off".into()));
        assert_eq!(settings[3],("FULL_DIVE_RECORD_SECONDS","10".into()));
        assert!(config_entries("browser=chromee").is_err());
        assert!(config_entries("record_seconds=1000").is_err());
        assert!(config_entries("OPENROUTER_API_KEY=secret").is_err());
    }
    #[test] fn generic_browser_launch_uses_selected_browser(){
        let selected=bridge::Selection::Explicit(bridge::Browser::Brave);
        for phrase in ["open browser","open the browser","Please launch the browser.","switch to the browser","go to browser"]{
            let action=router::route(phrase).unwrap();
            assert_eq!(prefer_browser_launch(phrase,action,selected),Action::Launch(router::App::Brave),"{phrase}");
        }
        let chrome=Action::Launch(router::App::Chrome);
        assert_eq!(prefer_browser_launch("open chrome",chrome.clone(),selected),chrome);
    }
    #[test] fn automatic_candidates_preserve_context_and_never_plan(){
        let mut s=Session::default();
        for phrase in ["open notepad", "Go to YouTube.", "take me to Google.", "reload",
            "go back", "go forward", "play the first video", "pause the video"] {
            assert!(s.automatic_candidate(audio::spoken_command(phrase)).is_ok(),"{phrase}");
        }
        assert_eq!(s.automatic_candidate("ask ai open notepad").err(),Some(AutoReview::ExplicitReview));
        assert_eq!(s.automatic_candidate("use browser brave").err(),Some(AutoReview::ExplicitReview));
        assert_eq!(s.automatic_candidate("open powershell").err(),Some(AutoReview::OutsideRoutinePolicy));
        assert_eq!(s.automatic_candidate("click Submit").err(),Some(AutoReview::OutsideRoutinePolicy));
        assert!(s.automatic_candidate("close tab").is_ok());
        assert_eq!(s.automatic_candidate("close it").err(),Some(AutoReview::OutsideRoutinePolicy));
        assert_eq!(s.automatic_candidate("run the command").err(),Some(AutoReview::OutsideRoutinePolicy));
        assert_eq!(s.automatic_candidate("unrecognized words").err(),Some(AutoReview::NoDeterministicMatch));
        s.context.prompt(Pending::Open);
        assert!(s.automatic_candidate("open powershell").is_err());
        assert_eq!(s.context.resolve("notepad").unwrap(),Action::Launch(router::App::Notepad));
        s.context.prompt(Pending::Search);
        assert!(s.automatic_candidate("approve action").is_err());
        s.awaiting_run=true;
        assert_eq!(s.automatic_candidate("open notepad").err(),Some(AutoReview::PendingApproval));
    }
    #[test] fn shell_language_allowlist(){
        assert!(is_powershell("language-powershell"));assert!(is_powershell("language-ps1"));
        assert!(!is_powershell("language-bash"));assert!(!is_powershell(""));assert!(!is_powershell("language-python"));
    }
}
