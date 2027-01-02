//! Shared policy for automatically executing a user-initiated voice transcript.
//! This is an allowlist, not a general permission grant or an AI policy.
use crate::router::{Action, App};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum ExecutionMode {
    #[default]
    Manual,
    Automatic,
}

impl ExecutionMode {
    pub fn allows_voice_action(self, action: &Action) -> bool {
        if self != Self::Automatic { return false; }
        match action {
            Action::Launch(App::Notepad | App::Calculator | App::Explorer |
                App::Chrome | App::Brave | App::Edge) => true,
            Action::OpenUrl(_) | Action::WebSearch(_) | Action::NeedOpen |
                Action::NeedSearch | Action::Say(_) | Action::ActiveWindow |
                Action::ListWindows => true,
            Action::Browser(v) => matches!(v["op"].as_str(), Some(
                "new_tab" | "new_window" | "next_tab" | "previous_tab" |
                "select_tab" | "tab_title" | "list_tabs" | "page_info" |
                "scroll" | "scroll_edge" | "zoom" | "find" | "find_text" |
                "back" | "forward" | "reload" | "restore_tab" | "media" |
                "play_result" | "site_search" | "read_page" | "inspect_page" |
                "close_tab" | "type_search" | "copy_url"
            )),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::router::route;
    #[test]
    fn manual_is_default_and_requires_review() {
        assert_eq!(ExecutionMode::default(), ExecutionMode::Manual);
        assert!(!ExecutionMode::Manual.allows_voice_action(&route("open notepad").unwrap()));
    }
    #[test]
    fn routine_actions_allowed() {
        for phrase in ["open notepad", "open calculator", "open github",
            "search for rust", "open a new tab in Brave", "scroll down",
            "next tab", "zoom in", "open", "find on page", "go back", "go forward",
            "reload", "reopen the last closed tab", "pause the video",
             "play the first video", "search this site for rust", "read page", "inspect page",
            "close tab", "type cats into the search box", "copy this page URL"] {
            assert!(ExecutionMode::Automatic.allows_voice_action(&route(phrase).unwrap()), "{phrase}");
        }
    }
    #[test]
    fn sensitive_and_unknown_actions_not_allowed() {
        for phrase in ["open powershell", "open app Other", "run the command",
            "prepare clipboard powershell", "run the latest code block", "click Submit",
            "desktop click Save", "type hello", "paste", "press enter",
            "copy the latest code block", "quit", "git status"] {
            assert!(!ExecutionMode::Automatic.allows_voice_action(&route(phrase).unwrap()), "{phrase}");
        }
        assert!(!ExecutionMode::Automatic.allows_voice_action(&Action::Browser(serde_json::json!({"op":"unknown"}))));
    }
}
