use serde_json::{json, Value};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum App { Notepad, Calculator, Explorer, PowerShell, Chrome, Brave, Edge, Registered(String) }
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    OpenUrl(String),
    WebSearch(String),
    Launch(App),
    ActiveWindow,
    ListWindows,
    InspectDesktop,
    FocusedElement,
    InspectActiveWindow,
    ReadScreen,
    DesktopClick(String),
    DesktopSetText(String),
    Browser(Value),
    CopyBlock(Option<usize>),
    PrepareBlock(Option<usize>),
    PrepareClipboard,
    RunPrepared,
    Cancel,
    Repeat,
    NeedOpen,
    NeedSearch,
    Say(&'static str),
    ChangeDir(String),
    System(&'static str),
    Help,
    Quit,
}
impl Action {
    pub fn repeatable(&self) -> bool {
        matches!(self, Self::Browser(v) if matches!(v["op"].as_str(), Some("scroll" | "reload" | "zoom" | "back" | "forward")))
    }
}
fn after<'a>(s: &'a str, p: &str) -> Option<&'a str> {
    if s.get(..p.len())?.eq_ignore_ascii_case(p) { Some(s.get(p.len()..)?.trim()) } else { None }
}
fn before<'a>(s: &'a str, suffix: &str) -> Option<&'a str> {
    let i = s.len().checked_sub(suffix.len())?;
    if s.get(i..)?.eq_ignore_ascii_case(suffix) { Some(s.get(..i)?.trim()) } else { None }
}
fn first_after<'a>(s: &'a str, options: &[&str]) -> Option<&'a str> {
    options.iter().find_map(|p| after(s,p))
}
fn strip_article(s: &str) -> &str { after(s,"the ").unwrap_or(s) }
fn nonempty(s: &str) -> Result<String, String> {
    if s.is_empty() || s.chars().any(char::is_control) { Err("Enter a nonempty single-line value.".into()) }
    else { Ok(s.to_owned()) }
}
fn normalize(mut s: &str) -> &str {
    s=s.trim();
    loop {
        let next=first_after(s,&["okay ", "okay, ", "ok ", "ok, ", "please ", "please, ", "hey ", "now ", "then ", "can you ", "could you ", "would you "]);
        match next { Some(n) => s=n, None => return s }
    }
}
/// Generic browser launch wording, separate from an explicit browser name.
/// Platform preferences can resolve this without changing the v1 Mac contract.
pub fn generic_browser_launch(raw: &str) -> bool {
    let normalized=normalize(raw).trim_end_matches(['.','!','?']).trim().to_ascii_lowercase();
    if matches!(normalized.as_str(),"browser"|"the browser"|"switch to the browser"){return true;}
    first_after(&normalized,&["open up ","open ","launch ","start ","navigate to ","navigate ","go to ","visit ","take me to ","pull up ","load "])
        .map(|arg|strip_article(arg)=="browser").unwrap_or(false)
}
fn browser(op: &str) -> Action { Action::Browser(json!({"op":op})) }
fn with(op: &str, value: impl Into<Value>) -> Action { Action::Browser(json!({"op":op,"value":value.into()})) }
fn number(s: &str) -> Option<usize> {
    let n=match s {
        "first"|"one"=>1, "second"|"two"=>2, "third"|"three"=>3, "fourth"|"four"=>4, "fifth"|"five"=>5,
        "sixth"|"six"=>6, "seventh"|"seven"=>7, "eighth"|"eight"=>8, "ninth"|"nine"=>9,
        _=>s.parse().ok()?,
    };
    (n>0 && n<=10000).then_some(n)
}
fn alias(s: &str) -> Option<&'static str> {
    Some(match s.to_ascii_lowercase().as_str() {
        "youtube"=>"youtube.com", "wikipedia"=>"wikipedia.org", "google"=>"google.com", "yahoo"=>"yahoo.com",
        "github"=>"github.com", "reddit"=>"reddit.com", "amazon"=>"amazon.com", "facebook"=>"facebook.com",
        "instagram"=>"instagram.com", "gmail"=>"gmail.com", "chatgpt"|"chat gpt"=>"chatgpt.com",
        "stackoverflow"|"stack overflow"=>"stackoverflow.com", "netflix"=>"netflix.com", "twitter"|"x"=>"x.com",
        _=>return None,
    })
}
pub fn normalize_url(raw: &str) -> Result<String,String> {
    // Voice-style spelling is only normalized in the URL field; typed text is unaffected.
    let mut text=raw.trim().to_owned();
    for (word, replacement) in [(" dot ","."),(" slash ","/")] {
        while let Some(i)=text.to_ascii_lowercase().find(word) { text.replace_range(i..i+word.len(),replacement); }
    }
    text=text.replace(" .",".").replace(". ",".");
    if let Some(domain)=alias(&text) { text=domain.into(); }
    let raw=text.as_str();
    if raw.is_empty() || raw.chars().any(|c| c.is_control() || c.is_whitespace() || matches!(c,'\\'|'<'|'>'|'"'|'\''|'@'|'['|']')) {
        return Err("Use an explicit HTTP(S) URL with no whitespace or credentials.".into());
    }
    let url=if let Some(rest)=after(raw,"https://") { format!("https://{rest}") }
        else if let Some(rest)=after(raw,"http://") { format!("http://{rest}") }
        else if raw.contains("://") { return Err("Only HTTP and HTTPS are permitted.".into()); }
        else { format!("https://{raw}") };
    let authority=url.split_once("://").unwrap().1.split(['/', '?', '#']).next().unwrap_or("");
    let host=if let Some((h,p))=authority.rsplit_once(':') {
        if p.parse::<u16>().ok().filter(|n|*n>0).is_none() { return Err("Invalid URL port.".into()); }
        h
    } else { authority };
    let valid_dns=host.contains('.') && host.split('.').all(|l| !l.is_empty() && l.len()<=63 && !l.starts_with('-') && !l.ends_with('-') && l.bytes().all(|b|b.is_ascii_alphanumeric() || b==b'-')) &&
        host.rsplit('.').next().unwrap_or("").bytes().any(|b|b.is_ascii_alphabetic());
    if !host.eq_ignore_ascii_case("localhost") && !valid_dns && host.parse::<std::net::Ipv4Addr>().is_err() { return Err("Enter a valid website domain, localhost, or IPv4 address.".into()); }
    Ok(url)
}
pub fn encode_query(q: &str) -> String {
    use std::fmt::Write;
    let mut result=String::new();
    for b in q.bytes() { if b.is_ascii_alphanumeric() || matches!(b,b'-'|b'_'|b'.'|b'~') { result.push(b as char); } else { write!(&mut result,"%{b:02X}").unwrap(); } }
    result
}
fn search(site:&str,q:&str)->Result<Action,String>{
    let query=nonempty(q)?;
    let base=match site { "youtube"=>"https://www.youtube.com/results?search_query=", "wikipedia"=>"https://en.wikipedia.org/wiki/Special:Search?search=", _=>return Ok(Action::WebSearch(query)) };
    Ok(Action::OpenUrl(format!("{base}{}",encode_query(&query))))
}
pub fn route(raw:&str)->Result<Action,String>{
    let input=normalize(raw);
    if input.chars().any(char::is_control) { return Err("Use a single-line command.".into()); }
    // Preserve punctuation and case of payloads. Punctuation stripping is only used for fixed aliases.
    let fixed=input.trim_end_matches(['.','!','?']).trim().to_ascii_lowercase();
    let mut cmd=input;
    for suffix in [" on this tab"," in this tab"," on the current tab"," in the current tab"," on the active tab"," in the active tab"," on the tab"," in the tab"] {
        if let Some(s)=before(cmd,suffix) { cmd=s;break; }
    }
    let lower=cmd.trim_end_matches(['.','!','?']).trim().to_ascii_lowercase();
    let f=lower.as_str();
    // Resolve named tab requests before the generic "open <url>" rule.
    // The target is a fixed browser identifier, never a free-form executable.
    for (name, id) in [("brave browser","brave"),("brave","brave"),("google chrome","chrome"),("chrome browser","chrome"),("chrome","chrome"),("microsoft edge","edge"),("edge browser","edge"),("edge","edge"),("browser","default")] {
        for prep in [" in the ", " in ", " on the ", " on "] {
            if let Some(base)=before(f,&format!("{prep}{name}")) {
                if matches!(base,"open tab"|"open a tab"|"new tab"|"open a new tab"|"open another tab"|"create a tab"|"create a new tab"|"make a new tab"|"create another tab"|"make another tab"|"start a new tab"|"open new tab"|"create new tab"|"make new tab"|"give me another tab"|"start a fresh tab"|"i need a blank tab") {
                    return Ok(Action::Browser(json!({"op":"new_tab","browser":id})));
                }
            }
        }
    }
    match f {
        "open wiki"|"open up wiki"=>return Ok(Action::OpenUrl("https://en.wikipedia.org/".into())),
        "help"|""=>return Ok(Action::Help), "quit"|"exit"=>return Ok(Action::Quit),
        "hello"|"hear me"|"can you hear me"=>return Ok(Action::Say("Listening.")),
        "cancel"|"never mind"|"cancel the command"|"cancel command"|"discard the command"|"stop talking"|"be quiet"=>return Ok(Action::Cancel),
        "again"|"do that again"|"one more time"=>return Ok(Action::Repeat),
        "open"|"open up"=>return Ok(Action::NeedOpen),
        "search"|"search for"|"search on google"|"search in the google bar"=>return Ok(Action::NeedSearch),
        "active app"|"active window"|"current window"|"what window is active"=>return Ok(Action::ActiveWindow),
        "list windows"|"show windows"=>return Ok(Action::ListWindows),
        "inspect desktop"=>return Ok(Action::InspectDesktop), "focused element"=>return Ok(Action::FocusedElement),
        "inspect active window"|"inspect current window"=>return Ok(Action::InspectActiveWindow),
        "read screen text"|"ocr screen"|"read active window"=>return Ok(Action::ReadScreen),
        "pwd"=>return Ok(Action::System("pwd")), "ls"|"dir"=>return Ok(Action::System("ls")),
        "whoami"=>return Ok(Action::System("whoami")), "uptime"=>return Ok(Action::System("uptime")),
        "df"=>return Ok(Action::System("df")), "git status"=>return Ok(Action::System("git status")),
        "open terminal"|"switch to terminal"|"open powershell"|"launch powershell"=>return Ok(Action::Launch(App::PowerShell)),
        "switch to finder"|"switch to file explorer"=>return Ok(Action::Launch(App::Explorer)),
        "open brave"|"open brave browser"|"open the brave browser"|"launch brave"|"start brave"|"switch to brave"|"switch to the brave browser"=>return Ok(Action::Launch(App::Brave)),
        "open edge"|"open microsoft edge"|"launch edge"|"start edge"|"switch to edge"=>return Ok(Action::Launch(App::Edge)),
        "open browser"|"open the browser"|"open chrome"|"open google chrome"|"launch chrome"|"launch browser"|"launch the browser"|"start chrome"|"start browser"|"switch to chrome"|"switch to the browser"|"open up chrome"|"open up the browser"|"launch google chrome"|"start google chrome"=>return Ok(Action::Launch(App::Chrome)),
        "open tab"|"open a tab"|"new tab"|"open a new tab"|"open another tab"|"create a new tab"|"make a new tab"|"create another tab"|"make another tab"|"start a new tab"|"open new tab"|"create new tab"|"make new tab"|"give me another tab"|"start a fresh tab"|"i need a blank tab"|"open a new tab in chrome"|"open a new tab in the browser"=>return Ok(browser("new_tab")),
        "new window"|"open a new window"=>return Ok(browser("new_window")),
        "close tab"|"close the tab"|"close this tab"|"close current tab"|"close the current tab"|"remove this tab"|"remove current tab"|"remove the tab"|"close it"|"close this"|"remove the current browser tab"|"i am done with this tab"=>return Ok(browser("close_tab")),
        "restore tab"|"reopen tab"|"restore last tab"|"reopen last tab"|"restore closed tab"|"reopen closed tab"|"reopen the last tab"|"restore the last tab"|"reopen the last closed tab"|"restore the last closed tab"|"restore last closed tab"|"reopen last closed tab"=>return Ok(browser("restore_tab")),
        "next tab"|"switch to next tab"|"switch to the next tab"|"go to next tab"|"go to the next tab"|"move one tab to the right"|"show me the following tab"=>return Ok(browser("next_tab")),
        "previous tab"|"last tab"|"switch to previous tab"|"switch to the previous tab"|"go to previous tab"|"go to the previous tab"|"switch to the last tab"|"go to the last tab"|"move one tab to the left"|"show me the preceding tab"=>return Ok(browser("previous_tab")),
        "back"|"go back"|"go back a page"|"navigate back"|"navigate back a page"|"return to the previous webpage"|"take me back to the last page"=>return Ok(browser("back")),
        "forward"|"go forward"|"go forward a page"|"navigate forward"|"navigate forward a page"|"move forward in browser history"|"take me to the next page"=>return Ok(browser("forward")),
        "reload"|"refresh"|"reload page"|"reload the page"|"reload this page"|"refresh page"|"refresh the page"|"refresh this page"|"refresh this tab"|"reload this tab"|"refresh the website"|"reload the website"|"refresh website"|"reload website"|"load this page again"|"update the current webpage"=>return Ok(browser("reload")),
        "zoom in"|"make the webpage bigger"|"increase the page size"=>return Ok(with("zoom",1)),
        "zoom out"|"make the webpage smaller"|"decrease the page size"=>return Ok(with("zoom",-1)),
        "reset zoom"|"normal zoom"=>return Ok(with("zoom",0)),
        "list tabs"|"show my tabs"|"what tabs are open"|"list my browser tabs"|"chrome tabs"=>return Ok(browser("list_tabs")),
        "page info"|"what website am i on"|"what page am i on"|"what is the title of this page"|"tell me the current page title"|"which webpage is this"|"chrome url"=>return Ok(browser("page_info")),
        "read page"|"read this page"|"read the page"=>return Ok(browser("read_page")),
        "inspect page"|"inspect this page"|"inspect the page"=>return Ok(browser("inspect_page")),
        "press enter"|"hit enter"|"press return"|"hit return"=>return Ok(with("key","Enter")),
        "press escape"|"hit escape"=>return Ok(with("key","Escape")),
        "scroll to the top"|"go to the top"|"top of the page"=>return Ok(with("scroll_edge","top")),
        "scroll to the bottom"|"go to the bottom"|"bottom of the page"=>return Ok(with("scroll_edge","bottom")),
        "a little further"|"further down"|"keep scrolling"|"scroll some more"|"move further down"|"let me see what is below"=>return Ok(with("scroll",600)),
        "a little higher"|"further up"|"move higher on the page"|"let me see what is above"=>return Ok(with("scroll",-600)),
        "play one of the videos"|"play the first video"|"play a video"|"play the first videos"=>return Ok(browser("play_result")),
        "play the video"|"play it"|"resume it"|"resume the video"|"keep playing"=>return Ok(with("media","play")),
        "pause"|"pause the video"|"pause it"|"stop the video"|"stop playing"=>return Ok(with("media","pause")),
        "mute the video"=>return Ok(with("media","mute")), "unmute the video"=>return Ok(with("media","unmute")),
        "copy this page url"|"copy the link"=>return Ok(browser("copy_url")),
        "copy selected text"=>return Ok(browser("copy_selection")),
        "paste"=>return Ok(browser("paste")), "select all"=>return Ok(browser("select_all")),
        "find on page"=>return Ok(browser("find")),
        "copy the latest code block"|"copy the last code block"|"copy the latest command"|"copy the code"=>return Ok(Action::CopyBlock(None)),
        "run the latest terminal command"|"run the latest command from chatgpt"|"prepare the latest command"|"run the latest code block"|"prepare the latest code block"=>return Ok(Action::PrepareBlock(None)),
        "prepare clipboard powershell"=>return Ok(Action::PrepareClipboard),
        "run the command"|"execute the command"|"run prepared command"=>return Ok(Action::RunPrepared),
        _=>{}
    }
    if fixed=="?" { return Ok(Action::Help); }
    if let Some(action)=crate::aliases::parse(f) { return Ok(action); }
    // Only explicit bounded modifiers are accepted, never commands appended to a scroll.
    for (prefix,sign) in [("scroll down",1),("go down",1),("scroll up",-1),("go up",-1)] {
        if f==prefix { return Ok(with("scroll",sign*600)); }
        if let Some(modifier)=after(f,&format!("{prefix} ")) {
            let amount=match modifier {"a little"|"a bit"|"slightly"=>250,"a lot"|"much further"=>1200,_=>continue};
            return Ok(with("scroll",sign*amount));
        }
    }
    if let Some(p)=after(cmd,"desktop click "){return Ok(Action::DesktopClick(nonempty(p)?));}
    if let Some(p)=after(cmd,"desktop set text "){return Ok(Action::DesktopSetText(nonempty(p)?));}
    if let Some(p)=after(cmd,"cd ") { return Ok(Action::ChangeDir(nonempty(p)?)); }
    if let Some(p)=after(cmd,"open app ") { return Ok(Action::Launch(App::Registered(nonempty(p)?))); }
    if let Some(p)=first_after(f,&["prepare code block ","prepare block ","run code block ","run block "]) {
        return number(p).map(|n|Action::PrepareBlock(Some(n))).ok_or("Enter a valid code-block number.".into());
    }
    if let Some(p)=after(f,"copy ") {
        if let Some(n)=before(strip_article(p)," code block").and_then(number) { return Ok(Action::CopyBlock(Some(n))); }
    }
    if let Some(p)=first_after(cmd,&["switch to ","go to ","select ","find "]) {
        let p=strip_article(p);
        if let Some(n)=after(p,"tab ").and_then(|s|number(&s.to_ascii_lowercase())).or_else(||before(p," tab").and_then(|s|number(&s.to_ascii_lowercase()))) {
            return Ok(with("select_tab",n as u64));
        }
        if let Some(title)=before(p," tab") { return Ok(with("tab_title",nonempty(title)?)); }
    }
    if let Some(q)=first_after(cmd,&["search this site for ","search here for "]) { return Ok(with("site_search",nonempty(q)?)); }
    if let Some(q)=after(cmd,"find on page ") { return Ok(with("find_text",nonempty(q)?)); }
    if let Some(q)=first_after(cmd,&["type ","enter ","put "]) {
        let mut p=q;
        if let Some(r)=first_after(p,&["into ","in "]) { p=r; }
        p=strip_article(p);
        p=after(p,"google ").unwrap_or(p);
        if let Some(r)=first_after(p,&["search bar ","search box ","search field "]) {return Ok(with("type_search",nonempty(r)?));}
        for suffix in [" into the google search bar"," into the search bar"," into the search box"," into the search field"," into search box"," in the search bar"," in the search box"," in the search field"," in the google search bar"] {
            if let Some(text)=before(q,suffix) {return Ok(with("type_search",nonempty(text)?));}
        }
        if !cmd.to_ascii_lowercase().starts_with("put ") { return Ok(with("type",nonempty(q)?)); }
    }
    for (site, prefixes) in [
        ("youtube", &["search youtube for ","search on youtube for ","find videos about ","look up on youtube ","search youtube ","find youtube "] [..]),
        ("wikipedia",&["search wikipedia for ","search on wikipedia for ","open wikipedia and search for ","search wikipedia ","look up wikipedia "] [..]),
        ("google",&["search google for ","search on google for ","google ","search google ","look up google "] [..]),
    ] {
        if let Some(q)=first_after(cmd,prefixes){return search(site,q);}
    }
    if let Some(q)=first_after(cmd,&["search the web for ","search for ","look up ","find me ","show me results for ","search ","find "]) {
        for site in ["google","youtube","wikipedia"] {
            if let Some(query)=before(q,&format!(" on {site}")){return search(site,query);}
            if let Some(query)=after(q,&format!("on {site} ")){return search(site,after(query,"for ").unwrap_or(query));}
        }
        return search("google",q);
    }
    if let Some(target)=first_after(cmd,&["click on ","click ","press "]) {
        let target=strip_article(target);
        let target=before(target," button").or_else(||before(target," link")).unwrap_or(target);
        return Ok(with("click",nonempty(target)?));
    }
    if let Some(arg)=first_after(cmd,&["open up ","open ","launch ","start ","navigate to ","navigate ","go to ","visit ","take me to ","pull up ","load "]) {
        let arg=strip_article(arg);
        let app=match arg.to_ascii_lowercase().as_str() {
            "notepad"=>Some(App::Notepad),"calculator"|"calc"=>Some(App::Calculator),"explorer"|"file explorer"|"finder"=>Some(App::Explorer),"terminal"|"powershell"=>Some(App::PowerShell),"browser"|"chrome"|"google chrome"=>Some(App::Chrome),"brave"|"brave browser"=>Some(App::Brave),"edge"|"microsoft edge"|"edge browser"=>Some(App::Edge),_=>None,
        };
        if let Some(a)=app {return Ok(Action::Launch(a));}
        return normalize_url(arg).map(Action::OpenUrl);
    }
    // Bare domain only (not app names or free-form prose).
    if cmd.contains('.') && !cmd.contains(char::is_whitespace) { return normalize_url(cmd).map(Action::OpenUrl); }
    Err("Command not recognized; no action taken and no AI call made.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn routes_url() {
        for (input, expected) in [("Go to GitHub.com/Example","https://GitHub.com/Example"),("Please open github","https://github.com"),("take me to example dot com slash page","https://example.com/page"),("https://example.org","https://example.org"),("open localhost:8080","https://localhost:8080")] {
            assert_eq!(route(input).unwrap(),Action::OpenUrl(expected.into()),"{input}");
        }
    }
    #[test] fn rejects_ambiguous_or_dangerous_input(){
        for cmd in ["don't open example.com","open file:///C:/test","open javascript:alert(1)","open https://user@site.com","open https://site.com/bad path","delete all files","open example.com;calc.exe","go to https://","scroll down and close this tab","open https://example.com:99999","type x\ny"]{assert!(route(cmd).is_err(),"{cmd}");}
    }
    #[test] fn common_browser_commands(){
        for (cmd, op) in [("close it","close_tab"),("open another tab","new_tab"),("reopen the last closed tab","restore_tab"),("switch to the third tab","select_tab"),("switch to Gmail tab","tab_title"),("what tabs are open","list_tabs"),("scroll down a little","scroll"),("scroll to the bottom","scroll_edge"),("inspect page","inspect_page"),("copy this page URL","copy_url"),("type Cats into the search box","type_search"),("play the first video","play_result"),("mute the video","media"),("search this site for Rust","site_search"),("click the Submit button","click"),("press enter","key"),("find on page Rust","find_text"),("read this page","read_page"),("zoom out","zoom"),("paste","paste"),("select all","select_all")]{
            let Action::Browser(v)=route(cmd).unwrap() else {panic!("{cmd}")}; assert_eq!(v["op"].as_str(),Some(op),"{cmd}");
        }
    }
    #[test] fn named_browser_tabs_route_before_urls(){
        for (phrase,id) in [("Open a tab in the Brave Browser.","brave"),("please open a new tab in Brave","brave"),("open another tab in Google Chrome","chrome"),("create a new tab in Microsoft Edge","edge"),("open a tab in the browser","default")]{
            assert_eq!(route(phrase).unwrap(),Action::Browser(json!({"op":"new_tab","browser":id})),"{phrase}");
        }
        assert_eq!(route("open brave").unwrap(),Action::Launch(App::Brave));
        assert_eq!(route("open a new tab").unwrap(),browser("new_tab"));
        assert!(route("open a tab in Brave and run powershell").is_err());
    }
    #[test] fn searches_and_payloads(){
        assert_eq!(route("search for cats on YouTube").unwrap(),Action::OpenUrl("https://www.youtube.com/results?search_query=cats".into()));
        assert_eq!(route("search wikipedia for Rust").unwrap(),Action::OpenUrl("https://en.wikipedia.org/wiki/Special:Search?search=Rust".into()));
        assert_eq!(route("search for rust & café").unwrap(),Action::WebSearch("rust & café".into()));
        assert_eq!(route("type Hello?!").unwrap(),with("type","Hello?!"));
        assert_eq!(encode_query("rust & café"),"rust%20%26%20caf%C3%A9");
    }
    #[test] fn desktop_commands(){
        assert_eq!(route("inspect active window").unwrap(),Action::InspectActiveWindow);
        assert_eq!(route("read screen text").unwrap(),Action::ReadScreen);
        assert_eq!(route("desktop click Save").unwrap(),Action::DesktopClick("Save".into()));
        assert_eq!(route("desktop set text Hello World").unwrap(),Action::DesktopSetText("Hello World".into()));
        assert!(route("desktop click").is_err());
    }
    #[test] fn commands_are_staged(){
        assert_eq!(route("run the latest code block").unwrap(),Action::PrepareBlock(None));
        assert_eq!(route("prepare block 2").unwrap(),Action::PrepareBlock(Some(2)));
        assert_eq!(route("copy the third code block").unwrap(),Action::CopyBlock(Some(3)));
        assert_eq!(route("run the command").unwrap(),Action::RunPrepared);
        assert_eq!(route("cancel command").unwrap(),Action::Cancel);
    }
}
