//! Exact, cross-platform browser aliases migrated from the Mac intent table.
use crate::router::Action;
use serde_json::json;

pub(crate) fn parse(phrase: &str) -> Option<Action> {
    let value = match phrase {
        "scroll back up" | "move up the page" | "go higher" | "scroll upwards" | "move further up" => json!({"op":"scroll","value":-600}),
        "scroll further down" | "move down the page" | "scroll down some more" | "go lower" | "scroll downwards" => json!({"op":"scroll","value":600}),
        "scroll a little down" | "move down a bit" | "scroll slightly down" => json!({"op":"scroll","value":250}),
        "scroll a little up" | "move up a bit" | "scroll slightly up" => json!({"op":"scroll","value":-250}),
        "jump to the top" | "go to the beginning" | "scroll all the way up" => json!({"op":"scroll_edge","value":"top"}),
        "jump to the bottom" | "go to the end" | "scroll all the way down" => json!({"op":"scroll_edge","value":"bottom"}),
        "close active tab" | "close the active tab" | "remove this tab" | "get rid of this tab" => json!({"op":"close_tab"}),
        "restore tab" | "undo close tab" | "bring back the closed tab" | "reopen closed tab" => json!({"op":"restore_tab"}),
        "give me a new tab" | "create a tab" | "start a fresh tab" | "open blank tab" => json!({"op":"new_tab"}),
        "tab right" | "move one tab right" | "next browser tab" | "switch right a tab" => json!({"op":"next_tab"}),
        "tab left" | "move one tab left" | "previous browser tab" | "switch left a tab" => json!({"op":"previous_tab"}),
        "create a window" | "open another window" | "new browser window" => json!({"op":"new_window"}),
        "previous page" | "return to the previous page" | "back a page" | "go to the last page" => json!({"op":"back"}),
        "next page in history" | "forward a page" | "go forward in history" => json!({"op":"forward"}),
        "refresh the website" | "reload current page" | "refresh current tab" | "reload this website" => json!({"op":"reload"}),
        "increase zoom" | "make the page bigger" | "enlarge the page" | "zoom in a lot" => json!({"op":"zoom","value":1}),
        "decrease zoom" | "make the page smaller" | "shrink the page" | "zoom out a lot" => json!({"op":"zoom","value":-1}),
        "restore normal zoom" | "reset page size" | "actual size" => json!({"op":"zoom","value":0}),
        "resume playback" | "start playback" | "play visible media" | "continue the video" => json!({"op":"media","value":"play"}),
        "pause playback" | "pause the audio" | "stop playback" | "pause the media" => json!({"op":"media","value":"pause"}),
        "mute audio" | "mute media" | "silence the video" => json!({"op":"media","value":"mute"}),
        "unmute audio" | "unmute media" | "restore video sound" => json!({"op":"media","value":"unmute"}),
        "play the first video" | "open the first video" | "play a visible video" => json!({"op":"play_result"}),
        "list tab" | "show open tabs" | "tell me my tabs" | "which tabs are open" => json!({"op":"list_tabs"}),
        "what page is this" | "tell me the page title" | "which website is this" => json!({"op":"page_info"}),
        "read the current page" | "read this website" | "read page text" => json!({"op":"read_page"}),
        "hit return" | "press return key" | "hit enter key" => json!({"op":"key","value":"Enter"}),
        "press escape key" | "hit escape" | "escape key" => json!({"op":"key","value":"Escape"}),
        "keep scrolling down" | "continue scrolling down" => json!({"op":"scroll","value":600}),
        "keep scrolling up" | "continue scrolling up" => json!({"op":"scroll","value":-600}),
        _ => return None,
    };
    Some(Action::Browser(value))
}

#[cfg(test)]
mod tests {
    use crate::router::{route, Action};
    use serde_json::Value;
    #[test]
    fn migrated_aliases_match_shared_router() {
        let cases: Value = serde_json::from_str(include_str!("../../../protocol/v1/shared_aliases.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let phrase = case["phrase"].as_str().unwrap();
            assert_eq!(route(phrase).unwrap(), Action::Browser(case["browser"].clone()), "{phrase}");
        }
    }
    #[test]
    fn alias_matching_is_exact() {
        assert!(route("scroll further down and close this tab").is_err());
    }
}
