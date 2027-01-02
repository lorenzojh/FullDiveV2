// CPU-only whisper.cpp CLI adapter. Model and runtime are installed separately.
#![cfg(windows)]
use std::{io::{Read,Write},os::windows::process::CommandExt,path::PathBuf,process::{Command,Stdio},time::{Duration,Instant}};
use crate::debug_log;
const MODEL:&str="ggml-base.en-q5_1.bin";
const EXE:&str="whisper-cli.exe";
pub fn locate()->Result<PathBuf,String>{
    let mut candidates=Vec::new();
    if let Some(dir)=std::env::var_os("FULL_DIVE_WHISPER_DIR"){candidates.push(PathBuf::from(dir));}
    else{
        if let Ok(exe)=std::env::current_exe(){if let Some(parent)=exe.parent(){candidates.push(parent.join("speech").join("whisper-base-en"));}}
        if let Some(base)=std::env::var_os("LOCALAPPDATA"){candidates.push(PathBuf::from(base).join("FullDiveWindows").join("speech").join("whisper-base-en"));}
    }
    for dir in candidates{
        if dir.join(EXE).is_file()&&dir.join(MODEL).is_file(){return dir.canonicalize().map_err(|e|format!("Cannot resolve Whisper directory: {e}"));}
    }
    Err("Whisper Base English is not installed. Run setup-whisper.cmd once, then retry. Typed commands still work.".into())
}
pub fn transcribe(dir:&std::path::Path,wav:&[u8])->Result<String,String>{
    let threads=std::env::var("FULL_DIVE_WHISPER_THREADS").ok().and_then(|v|v.parse::<usize>().ok()).filter(|n|(1..=16).contains(n))
        .unwrap_or_else(||std::thread::available_parallelism().map(|n|n.get().min(4)).unwrap_or(2));
    let now=Instant::now();
    debug_log::event("whisper",&format!("Starting Base English q5_1 CPU; threads={threads}; WAV bytes={}; output=plain text stdout",wav.len()));
    let mut command=Command::new(dir.join(EXE));
    // With stdin as "-", this whisper.cpp release also defaults the output path to "-".
    // An explicit output format is REQUIRED; otherwise the callback is disabled and stdout is empty.
    command.current_dir(dir).args(["-m",MODEL,"-f","-","-otxt","-of","-","-l","en","-ng","-nt","-sns","-nf","-t",&threads.to_string()]);
    if !debug_log::enabled(){command.arg("-np");}
    let mut child=command
        .env_remove("OPENROUTER_API_KEY").env_remove("WHISPER_COMMON_MINIAUDIO_SKIP")
        .creation_flags(0x08000000).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().map_err(|e|format!("Cannot start whisper-cli.exe: {e}. Check the CPU runtime installation."))?;
    debug_log::event("whisper",&format!("Process PID={}",child.id()));
    let mut stdin=child.stdin.take().ok_or("Whisper stdin unavailable")?;
    let mut stdout=child.stdout.take().ok_or("Whisper stdout unavailable")?;
    let mut stderr=child.stderr.take().ok_or("Whisper stderr unavailable")?;
    let input=wav.to_vec();
    let writer=std::thread::spawn(move||stdin.write_all(&input));
    let out_reader=std::thread::spawn(move||{let mut b=Vec::new();stdout.read_to_end(&mut b).map(|_|b)});
    let err_reader=std::thread::spawn(move||{let mut b=Vec::new();stderr.read_to_end(&mut b).map(|_|b)});
    let status=loop{
        match child.try_wait(){
            Ok(Some(s))=>break Ok(s),
            Ok(None) if now.elapsed()<Duration::from_secs(120)=>std::thread::sleep(Duration::from_millis(100)),
            Ok(None)=>{let _=child.kill();let _=child.wait();break Err("Whisper exceeded the 120 second CPU timeout.".to_owned());}
            Err(e)=>{let _=child.kill();let _=child.wait();break Err(format!("Whisper process wait failed: {e}"));}
        }
    };
    let write_result=writer.join().map_err(|_|"Whisper audio writer failed.".to_owned())?;
    let out=out_reader.join().map_err(|_|"Whisper stdout reader failed.".to_owned())?.map_err(|e|e.to_string())?;
    let err=err_reader.join().map_err(|_|"Whisper stderr reader failed.".to_owned())?.map_err(|e|e.to_string())?;
    let stderr=String::from_utf8_lossy(&err);
    debug_log::detail("whisper_stderr",&stderr);
    let status=status?;
    debug_log::event("whisper",&format!("Exit={:?}; elapsed_ms={}; text bytes={}",status.code(),now.elapsed().as_millis(),out.len()));
    if !status.success(){let tail=stderr.lines().rev().filter(|l|!l.trim().is_empty()).take(3).collect::<Vec<_>>().join(" | ");
        return Err(format!("Whisper exited with code {:?}. {}. See verbose log.",status.code(),tail.chars().take(500).collect::<String>()));}
    write_result.map_err(|e|format!("Whisper could not read audio: {e}"))?;
    if stderr.contains("used without any other '--output-*'"){
        return Err("Whisper output-format configuration error; audio reached the decoder but transcript output was not enabled.".into());
    }
    let text=String::from_utf8_lossy(&out).split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty(){return Err("Whisper produced an empty transcript. Check the verbose decoder log; the output channel was explicitly enabled.".into());}
    if matches!(text.to_ascii_lowercase().as_str(),"[blank_audio]"|"[silence]"|"[no speech]"|"[music]"){
        return Err("Whisper returned no speech. Check the microphone meter and try a short command.".into());
    }
    if text.len()>8000{return Err("Whisper returned an unexpectedly long transcript. Try a shorter recording.".into());}
    Ok(text)
}
