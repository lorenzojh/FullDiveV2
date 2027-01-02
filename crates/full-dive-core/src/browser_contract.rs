//! Convert the deterministic router output into the versioned browser contract.
use crate::{BrowserAction as B, Command, Edge, Key, Media, Target};
use crate::router::{self, Action, App};
fn mapped(a: Action) -> Option<(Target, B)> {
    let (target, action) = match a {
        Action::OpenUrl(url) => (Target::Auto, B::Navigate { url }),
        Action::WebSearch(q) => (Target::Auto, B::Navigate { url: format!("https://www.google.com/search?q={}", router::encode_query(&q)) }),
        Action::Launch(App::Chrome) => (Target::Chrome, B::OpenBrowser),
        Action::Launch(App::Brave) => (Target::Brave, B::OpenBrowser),
        Action::Launch(App::Edge) => (Target::Edge, B::OpenBrowser),
        Action::Browser(v) => {
            let text = || v["value"].as_str().map(str::to_owned);
            let target = match v["browser"].as_str() {
                None => Target::Auto, Some("default") => Target::Default, Some("chrome") => Target::Chrome,
                Some("brave") => Target::Brave, Some("edge") => Target::Edge, _ => return None,
            };
            let b = match v["op"].as_str()? {
                "new_tab" => B::NewTab, "new_window" => B::NewWindow, "close_tab" => B::CloseTab,
                "restore_tab" => B::RestoreTab, "next_tab" => B::NextTab, "previous_tab" => B::PreviousTab,
                "select_tab" => B::SelectTab { index: v["value"].as_u64()? },
                "tab_title" => B::TabTitle { title: text()? },
                "list_tabs" => B::ListTabs, "page_info" => B::PageInfo,
                "back" => B::Back, "forward" => B::Forward, "reload" => B::Reload,
                "scroll" => B::Scroll { pixels: v["value"].as_i64()? },
                "scroll_edge" => B::ScrollEdge { edge: match text()?.as_str() { "top" => Edge::Top, "bottom" => Edge::Bottom, _ => return None }},
                "zoom" => B::Zoom { steps: i8::try_from(v["value"].as_i64()?).ok()? },
                "key" => B::Key { key: match text()?.as_str() { "Enter" => Key::Enter, "Escape" => Key::Escape, _ => return None }},
                "read_page" => B::ReadPage, "click" => B::Click { label: text()? },
                "type" => B::TypeText { text: text()? }, "type_search" => B::TypeSearch { text: text()? },
                "media" => B::Media { operation: match text()?.as_str() { "play"=>Media::Play, "pause"=>Media::Pause, "mute"=>Media::Mute, "unmute"=>Media::Unmute, _=>return None }},
                "play_result" => B::PlayResult, _ => return None,
            };
            (target, b)
        }
        _ => return None,
    };
    Some((target, action))
}

/// None means the action is outside v1. Validation failures are not fallback.
pub fn checked_from_action(a: Action) -> Result<Option<Command>, &'static str> {
    mapped(a).map(|(target, action)| Command::new(target, action)).transpose()
}

pub fn from_action(a: Action) -> Option<Command> {
    checked_from_action(a).ok().flatten()
}
