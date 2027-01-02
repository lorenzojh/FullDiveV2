// Local PCM preprocessing. No external model, no audio files, no networking.
pub const RATE:usize=16000;
pub const FRAME:usize=RATE/10; // 100 ms
pub fn peak(samples:&[i16])->f64{
    samples.iter().map(|&s|(s as f64).abs()).fold(0.0,f64::max)/32768.0
}
pub fn rms(samples:&[i16])->f64{
    if samples.is_empty(){return 0.0;}
    (samples.iter().map(|&s|{let v=s as f64/32768.0;v*v}).sum::<f64>()/samples.len() as f64).sqrt()
}
pub fn db(v:f64)->f64{20.0*v.max(0.00001).log10()}
pub struct Gain{pub factor:f64,pub peak_before:f64,pub rms_before:f64,pub peak_after:f64,pub rms_after:f64}
pub fn normalize(samples:&mut [i16],enabled:bool)->Gain{
    let p=peak(samples);
    let r=samples.chunks(FRAME).map(rms).fold(0.0,f64::max);
    // Target strongest 100ms RMS of -20 dBFS, capped at +30 dB and -1 dBFS peak.
    // Silence remains silence; this is digital gain, not a change to the Windows device.
    let factor=if !enabled||p<4.0/32768.0||r==0.0{1.0}
        else{(0.10/r).clamp(1.0,31.6227766).min(0.89/p)};
    for x in samples.iter_mut(){*x=(*x as f64*factor).round().clamp(-32768.0,32767.0) as i16;}
    Gain{factor,peak_before:p,rms_before:r,peak_after:peak(samples),rms_after:samples.chunks(FRAME).map(rms).fold(0.0,f64::max)}
}
pub fn wave(samples:&[i16])->Vec<u8>{
    let n=(samples.len()*2) as u32;
    let mut out=Vec::with_capacity(n as usize+44);
    out.extend(b"RIFF");out.extend((36+n).to_le_bytes());out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());out.extend(1u16.to_le_bytes());out.extend(1u16.to_le_bytes());
    out.extend((RATE as u32).to_le_bytes());out.extend((RATE as u32*2).to_le_bytes());
    out.extend(2u16.to_le_bytes());out.extend(16u16.to_le_bytes());out.extend(b"data");out.extend(n.to_le_bytes());
    for x in samples{out.extend(x.to_le_bytes());}
    out
}
pub fn base64(bytes:&[u8])->String{
    let alphabet=b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out=String::with_capacity((bytes.len()+2)/3*4);
    for c in bytes.chunks(3){
        let n=((c[0] as u32)<<16)|((c.get(1).copied().unwrap_or(0) as u32)<<8)|c.get(2).copied().unwrap_or(0) as u32;
        for i in 0..4{out.push(if (i==2&&c.len()<2)||(i==3&&c.len()<3){'='}else{alphabet[((n>>(18-6*i))&63) as usize] as char});}
    }
    out
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn quiet_audio_boosted_without_clipping(){
        let mut s=vec![200,-200,300,-300,400,-400];let g=normalize(&mut s,true);
        assert!(g.factor>5.0);assert!(g.peak_after<=0.891);assert!(g.rms_after>g.rms_before);
    }
    #[test] fn gain_caps_and_silence(){
        let mut s=vec![0;FRAME];assert_eq!(normalize(&mut s,true).factor,1.0);assert!(s.iter().all(|&x|x==0));
        let mut tiny=vec![5;FRAME];assert!(normalize(&mut tiny,true).factor<=31.623);
        let mut loud=vec![32767,-32768];assert!(normalize(&mut loud,true).peak_after<=0.891);
    }
    #[test] fn disabling_gain_is_bit_identical(){
        let mut s=vec![123,-321,32767,-32768];let original=s.clone();assert_eq!(normalize(&mut s,false).factor,1.0);assert_eq!(s,original);
    }
    #[test] fn wav_header_and_base64(){
        let w=wave(&[0,-1,42]);assert_eq!(&w[0..4],b"RIFF");assert_eq!(&w[8..12],b"WAVE");
        assert_eq!(u32::from_le_bytes(w[24..28].try_into().unwrap()),16000);
        assert_eq!(&w[36..40],b"data");assert_eq!(w.len(),50);assert_eq!(base64(b"abc"),"YWJj");assert_eq!(base64(b"a"),"YQ==");
    }
}

// Word error rate measures transcription against a known spoken phrase,
// not an engine-specific confidence estimate.
pub fn words(text:&str)->Vec<String>{
    text.to_lowercase().split(|c:char|!c.is_alphanumeric()).filter(|w|!w.is_empty()).map(str::to_owned).collect()
}
pub fn word_errors(reference:&str,hypothesis:&str)->(usize,usize){
    let a=words(reference);let b=words(hypothesis);
    let mut prev:Vec<usize>=(0..=b.len()).collect();
    for (i,w) in a.iter().enumerate(){
        let mut row=vec![i+1;b.len()+1];
        for (j,h) in b.iter().enumerate(){row[j+1]=(prev[j+1]+1).min(row[j]+1).min(prev[j]+(if w!=h{1}else{0}));}
        prev=row;
    }
    (prev[b.len()],a.len())
}
#[cfg(test)]
mod eval_tests{
    use super::*;
    #[test] fn word_distance(){
        assert_eq!(word_errors("Open YouTube","open youtube!"),(0,2));
        assert_eq!(word_errors("open YouTube","open new tube"),(2,2));
        assert_eq!(word_errors("open Notepad",""),(2,2));
    }
}

// ASR often adds sentence punctuation. Remove it only for simple spoken
// launch/navigation/search commands. Never alter typed or edited text.
pub fn spoken_command(text:&str)->&str{
    let t=text.trim();
    let candidate=t.trim_end_matches(['.','!','?']).trim_end();
    // Never strip punctuation from explicit URLs or fields containing paths,
    // query strings, or fragments; preserve literal text-entry payloads.
    if candidate==t||candidate.contains("://")||candidate.contains('/')||candidate.contains('\\')
        ||candidate.contains('?')||candidate.contains('#'){return t;}
    use crate::router::Action;
    match crate::router::route(candidate) {
        Ok(Action::OpenUrl(_)|Action::WebSearch(_)|Action::Launch(_))=>candidate,
        _=>t,
    }
}
#[cfg(test)]
mod spoken_tests{
    use super::*;
    #[test] fn punctuation_only_for_simple_spoken_commands(){
        assert_eq!(spoken_command("Open YouTube."),"Open YouTube");
        assert_eq!(spoken_command("search for weather tomorrow."),"search for weather tomorrow");
        for (spoken,expected) in [
            ("Go to YouTube.","Go to YouTube"),
            ("Take me to Google.","Take me to Google"),
            ("Please visit GitHub.","Please visit GitHub"),
            ("Search YouTube for rust.","Search YouTube for rust"),
            ("Open Brave.","Open Brave"),
        ]{assert_eq!(spoken_command(spoken),expected);}
        assert_eq!(spoken_command("type hello!"),"type hello!");
        assert_eq!(spoken_command("open https://example.com/a?"),"open https://example.com/a?");
    }
}

// Used for the deterministic offline TTS fixture (not for user audio storage).
pub fn decode_base64(text:&str)->Result<Vec<u8>,String>{
    let bytes=text.trim().as_bytes();
    if bytes.len()%4!=0{return Err("Invalid base64 length".into());}
    let mut out=Vec::with_capacity(bytes.len()/4*3);
    fn v(c:u8)->Option<u8>{match c{b'A'..=b'Z'=>Some(c-b'A'),b'a'..=b'z'=>Some(c-b'a'+26),b'0'..=b'9'=>Some(c-b'0'+52),b'+'=>Some(62),b'/'=>Some(63),_=>None}}
    for (i,c) in bytes.chunks_exact(4).enumerate(){
        let last=i+1==bytes.len()/4;
        let a=v(c[0]).ok_or("Invalid base64 digit")?;
        let b=v(c[1]).ok_or("Invalid base64 digit")?;
        let x=if c[2]==b'='&&last&&c[3]==b'='{0}else{v(c[2]).ok_or("Invalid base64 digit")?};
        let y=if c[3]==b'='&&last{0}else{v(c[3]).ok_or("Invalid base64 digit")?};
        out.push((a<<2)|(b>>4));
        if c[2]!=b'='{out.push((b<<4)|(x>>2));}
        if c[3]!=b'='{out.push((x<<6)|y);}
    }
    Ok(out)
}
#[cfg(test)]
mod fixture_tests{
    use super::*;
    #[test] fn fixture_base64_roundtrip(){
        for data in [b"".as_slice(),b"a",b"ab",b"abc",b"abcd"]{assert_eq!(decode_base64(&base64(data)).unwrap().as_slice(),data);}
        assert!(decode_base64("Y=Q=").is_err());
    }
}
