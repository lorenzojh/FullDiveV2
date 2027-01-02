//! Translate validated browser commands to the existing native/extension boundary.
//! This module does not execute, connect to a browser, or retry requests.
use crate::{browser_contract, BrowserAction as B, Command, Edge, Key, Media, Target};
use crate::router::Action;
use serde_json::{json, Value};

#[derive(Debug, Clone, PartialEq)]
pub enum BrowserDispatch {
    Navigate(String),
    Launch(Target),
    NewTab(Target),
    Extension(Value),
}

pub fn target_name(target: Target) -> &'static str {
    match target {
        Target::Auto => "auto", Target::Default => "default",
        Target::Chrome => "chrome", Target::Brave => "brave", Target::Edge => "edge",
    }
}

pub fn plan(command: &Command) -> Result<BrowserDispatch, &'static str> {
    command.validate()?;
    use BrowserDispatch::*;
    let op = |op: &str| json!({"op":op});
    let with = |op: &str, value: Value| json!({"op":op,"value":value});
    Ok(match &command.action {
        B::Navigate { url } => Navigate(url.clone()),
        B::OpenBrowser => Launch(command.target),
        B::NewTab => NewTab(command.target),
        action => Extension(match action {
            B::NewWindow => op("new_window"), B::CloseTab => op("close_tab"),
            B::RestoreTab => op("restore_tab"), B::NextTab => op("next_tab"),
            B::PreviousTab => op("previous_tab"), B::ListTabs => op("list_tabs"),
            B::PageInfo => op("page_info"), B::Back => op("back"),
            B::Forward => op("forward"), B::Reload => op("reload"),
            B::ReadPage => op("read_page"), B::PlayResult => op("play_result"),
            B::SelectTab { index } => with("select_tab", json!(index)),
            B::TabTitle { title } => with("tab_title", json!(title)),
            B::Scroll { pixels } => with("scroll", json!(pixels)),
            B::ScrollEdge { edge } => with("scroll_edge", json!(match edge { Edge::Top => "top", Edge::Bottom => "bottom" })),
            B::Zoom { steps } => with("zoom", json!(steps)),
            B::Key { key } => with("key", json!(match key { Key::Enter => "Enter", Key::Escape => "Escape" })),
            B::Click { label } => with("click", json!(label)),
            B::TypeText { text } => with("type", json!(text)),
            B::TypeSearch { text } => with("type_search", json!(text)),
            B::Media { operation } => with("media", json!(match operation {
                Media::Play => "play", Media::Pause => "pause", Media::Mute => "mute", Media::Unmute => "unmute",
            })),
            B::Navigate { .. } | B::OpenBrowser | B::NewTab => unreachable!(),
        }),
    })
}

/// Check the legacy router output at the execution boundary. For browser JSON,
/// require an exact canonical shape; never pass malformed v1 operations to fallback.
/// A small compatibility allowlist is retained for existing Windows-only actions.
pub fn from_router(action: &Action) -> Result<Option<BrowserDispatch>, &'static str> {
    if let Some(command) = browser_contract::checked_from_action(action.clone())? {
        let dispatch = plan(&command)?;
        if let Action::Browser(raw) = action {
            let canonical = match &dispatch {
                BrowserDispatch::NewTab(Target::Auto) => json!({"op":"new_tab"}),
                BrowserDispatch::NewTab(target) => json!({"op":"new_tab","browser":target_name(*target)}),
                BrowserDispatch::Extension(value) => value.clone(),
                _ => return Err("unsupported browser action shape"),
            };
            if *raw != canonical { return Err("noncanonical browser operation"); }
        }
        return Ok(Some(dispatch));
    }
    if let Action::Browser(raw) = action {
        let object = raw.as_object().ok_or("invalid browser operation")?;
        match raw["op"].as_str() {
            Some("inspect_page" | "copy_url" | "copy_selection" | "paste" | "select_all")
                if object.len() == 1 => Ok(None),
            Some("site_search" | "find_text") if object.len() == 2 => {
                let text = raw["value"].as_str().ok_or("missing browser text")?;
                if text.trim().is_empty() || text.len() > 4096 || text.chars().any(char::is_control) {
                    return Err("invalid browser text");
                }
                Ok(None)
            }
            _ => Err("unsupported or malformed browser operation"),
        }
    } else {
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::router::route;
    #[test]
    fn correct_native_and_extension_routing() {
        for (phrase, expected) in [
            ("open brave", BrowserDispatch::Launch(Target::Brave)),
            ("open new tab in Edge", BrowserDispatch::NewTab(Target::Edge)),
            ("open new tab", BrowserDispatch::NewTab(Target::Auto)),
            ("open github", BrowserDispatch::Navigate("https://github.com".into())),
            ("press enter", BrowserDispatch::Extension(json!({"op":"key","value":"Enter"}))),
            ("scroll up a little", BrowserDispatch::Extension(json!({"op":"scroll","value":-250}))),
        ] {
            assert_eq!(from_router(&route(phrase).unwrap()).unwrap(), Some(expected), "{phrase}");
        }
    }
    #[test]
    fn malformed_actions_are_not_fallback() {
        for raw in [
            json!({"op":"new_tab","browser":"unknown"}),
            json!({"op":"new_tab","browser":1}),
            json!({"op":"scroll","value":5000}),
            json!({"op":"scroll","value":"600"}),
            json!({"op":"close_tab","extra":true}),
            json!({"op":"click","value":"ok","browser":"brave"}),
            json!({"op":"find_text","value":"bad\ntext"}),
            json!({"op":"eval","value":"x"}),
        ] {
            assert!(from_router(&Action::Browser(raw.clone())).is_err(), "{raw}");
        }
        assert!(from_router(&Action::OpenUrl("file:///tmp/test".into())).is_err());
    }
    #[test]
    fn all_original_browser_cases_have_dispatch_plans() {
        let cases: Value = serde_json::from_str(include_str!("../../../protocol/v1/cases.json")).unwrap();
        for case in cases.as_array().unwrap() {
            if case["windows"] == false { continue; }
            let phrase = case["phrase"].as_str().unwrap();
            assert!(from_router(&route(phrase).unwrap()).unwrap().is_some(), "{phrase}");
        }
        assert_eq!(from_router(&route("inspect page").unwrap()).unwrap(), None);
        assert_eq!(from_router(&route("find on page Rust").unwrap()).unwrap(), None);
    }
}
