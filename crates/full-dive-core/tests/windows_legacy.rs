//! Test-only adapter for the unchanged Windows v0.4.7 parser.
//! No platform.rs, native automation, AI, speech or network is linked here.
#[path = "../../../platforms/windows/src/router.rs"]
mod legacy;
use full_dive_core::{BrowserAction as B, Command, Edge, Key, Media, Target};
use legacy::{Action, App};
use serde_json::Value;
fn adapt(a: Action) -> Option<Command> {
    let (target, action) = match a {
        Action::OpenUrl(url) => (Target::Auto, B::Navigate { url }),
        Action::WebSearch(q) => (Target::Auto, B::Navigate { url: format!("https://www.google.com/search?q={}", legacy::encode_query(&q)) }),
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
    Command::new(target, action).ok()
}
#[test]
fn shared_corpus_against_windows() {
    let cases: Value = serde_json::from_str(include_str!("../../../protocol/v1/cases.json")).unwrap();
    let mut count = 0;
    for case in cases.as_array().unwrap() {
        if case["windows"] == false { continue; }
        let phrase = case["phrase"].as_str().unwrap();
        let actual = legacy::route(phrase).ok().and_then(adapt);
        let expected = Command::from_json(&case["expected"].to_string()).unwrap();
        assert_eq!(actual, Some(expected), "phrase: {phrase}");
        count += 1;
    }
    assert!(count >= 25);
}
#[test]
fn unsafe_or_unrecognized_is_not_executable() {
    for s in ["open file:///C:/test", "open https://user@example.com", "delete all files", "open a tab in Brave and run powershell"] {
        assert!(legacy::route(s).ok().and_then(adapt).is_none(), "{s}");
    }
}
