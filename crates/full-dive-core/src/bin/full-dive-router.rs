//! One-shot local browser and optional desktop parser. No executor, model, microphone, or network.
use std::io::{self, Read};
use full_dive_core::{browser_contract, desktop_contract, router};
use serde_json::{json, Value};

const MAX_INPUT: u64 = 8192;
fn response_with_desktop(text: &str, include_desktop: bool) -> Value {
    match router::route(text) {
        Ok(action) => match browser_contract::checked_from_action(action.clone()) {
            Ok(Some(command)) => json!({"status":"matched","command":command}),
            Ok(None) if include_desktop => match desktop_contract::from_router(&action) {
                Ok(Some(command)) => json!({"status":"desktop_matched","command":command}),
                Ok(None) => json!({"status":"outside_contract"}),
                Err(_) => json!({"status":"rejected"}),
            },
            Ok(None) => json!({"status":"outside_contract"}),
            Err(_) => json!({"status":"rejected"}),
        },
        Err(error) if error.starts_with("Command not recognized") => json!({"status":"unmatched"}),
        Err(_) => json!({"status":"rejected"}),
    }
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let include_desktop = match args.as_slice() {
        [] => false,
        [flag] if flag == "--include-desktop" => true,
        _ => {
            println!("{}", json!({"status":"rejected"}));
            return;
        }
    };
    let mut bytes = Vec::new();
    let result = if io::stdin().lock().take(MAX_INPUT+1).read_to_end(&mut bytes).is_err() ||
        bytes.len() as u64 > MAX_INPUT {
        json!({"status":"rejected"})
    } else {
        match std::str::from_utf8(&bytes) {
            Ok(text) => response_with_desktop(text, include_desktop),
            Err(_) => json!({"status":"rejected"}),
        }
    };
    println!("{result}");
}

#[cfg(test)]
mod tests {
    use super::*;
    fn response(text: &str) -> Value { response_with_desktop(text, false) }
    #[test]
    fn desktop_opt_in_preserves_browser_contract() {
        let desktop = response_with_desktop("inspect active window", true);
        assert_eq!(desktop["status"], "desktop_matched");
        assert_eq!(desktop["command"]["action"]["kind"], "inspect_active_window");
        assert_eq!(response_with_desktop("open calculator", true)["command"]["action"]["app"], "calculator");
        assert_eq!(response_with_desktop("open chrome", true), response("open chrome"));
        assert_eq!(response("inspect active window")["status"], "outside_contract");
        assert_eq!(response_with_desktop("desktop set text a\nb", true)["status"], "rejected");
        assert_eq!(response_with_desktop("git status", true)["status"], "outside_contract");
    }
    #[test]
    fn response_distinguishes_outcomes() {
        assert_eq!(response("open chrome")["command"]["target"], "chrome");
        assert_eq!(response("open brave")["command"]["target"], "brave");
        assert_eq!(response("open notepad")["status"], "outside_contract");
        assert_eq!(response("delete all files")["status"], "unmatched");
        assert_eq!(response("open file:///tmp/test")["status"], "rejected");
        assert_eq!(response("type x\ny")["status"], "rejected");
        assert_eq!(response(&format!("type {}", "x".repeat(4097)))["status"], "rejected");
    }
}
