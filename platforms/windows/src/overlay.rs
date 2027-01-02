// Short, user-facing descriptions of actual selected operations, not internal reasoning.
use crate::router::Action;

pub fn summary(action:&Action)->String{
    match action{
        Action::OpenUrl(_)=>"Opening requested website".into(),
        Action::WebSearch(_)=>"Searching the web".into(),
        Action::Launch(_)=>"Opening requested Windows application".into(),
        Action::ActiveWindow=>"Reading the foreground window".into(),
        Action::ListWindows=>"Listing visible windows".into(),
        Action::InspectDesktop=>"Inspecting desktop accessibility controls".into(),
        Action::FocusedElement=>"Reading the focused control".into(),
        Action::InspectActiveWindow=>"Inspecting the active window's accessibility controls".into(),
        Action::ReadScreen=>"Reading screen text using offline Windows OCR".into(),
        Action::DesktopClick(_)=>"Invoking a uniquely named desktop control".into(),
        Action::DesktopSetText(_)=>"Setting the focused desktop field".into(),
        Action::Browser(v)=>{
            if v["op"]=="new_tab" {
                let browser=match v["browser"].as_str(){Some("brave")=>Some("Brave"),Some("chrome")=>Some("Chrome"),Some("edge")=>Some("Edge"),Some("default")=>Some("the default browser"),_=>None};
                if let Some(name)=browser{return format!("Opening a blank tab in {name}");}
            }
            let desc=match v["op"].as_str().unwrap_or(""){
                "navigate"=>"Navigating the browser","new_tab"=>"Opening a new tab","new_window"=>"Opening a browser window",
                "close_tab"=>"Closing active tab","restore_tab"=>"Restoring closed tab","next_tab"|"previous_tab"|"select_tab"|"tab_title"=>"Selecting a browser tab",
                "list_tabs"=>"Listing browser tabs","page_info"=>"Reading page information","read_page"=>"Reading visible page text",
                "inspect_page"=>"Inspecting accessible page controls","click"=>"Finding and clicking an exact control",
                "type"|"type_search"|"paste"=>"Entering text in a field","scroll"|"scroll_edge"=>"Scrolling the page",
                "back"|"forward"=>"Moving through browser history","reload"=>"Reloading the page","zoom"=>"Adjusting page zoom",
                "find_text"=>"Finding text on the page","media"|"play_result"=>"Controlling media playback",
                "copy_url"|"copy_selection"=>"Copying browser text","site_search"=>"Searching the current website",
                "key"=>"Sending a page key","select_all"=>"Selecting page text",_=>"Executing a browser command",
            };
            desc.into()
        }
        Action::CopyBlock(_)=>"Copying requested ChatGPT code block".into(),
        Action::PrepareBlock(_)|Action::PrepareClipboard=>"Preparing PowerShell for review; not executing".into(),
        Action::RunPrepared=>"Reviewing prepared PowerShell command".into(),
        Action::ChangeDir(_)=>"Changing local directory".into(),
        Action::System(_)=>"Running a built-in local system query".into(),
        Action::NeedOpen|Action::NeedSearch=>"Waiting for more information".into(),
        Action::Repeat=>"Repeating last safe action".into(),
        Action::Cancel=>"Cancelling pending work".into(),
        Action::Help=>"Showing available commands".into(),
        Action::Say(_)=>"Responding locally".into(),
        Action::Quit=>"Closing assistant".into(),
    }
}

#[cfg(windows)]
pub fn run()->Result<(),String>{
    let result=crate::native_ui::run();
    if let Err(ref e)=result{crate::native_ui::error_dialog(e);}
    result
}

#[cfg(not(windows))]
pub fn run()->Result<(),String>{Err("The floating panel requires Windows.".into())}

#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn summaries_do_not_leak_payload_or_assert_model_reasoning(){
        assert_eq!(summary(&Action::OpenUrl("https://example.com/private".into())),"Opening requested website");
        assert_eq!(summary(&Action::Browser(serde_json::json!({"op":"click","value":"private"}))),"Finding and clicking an exact control");
    }
}
