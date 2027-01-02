//! One-shot local browser parser. No executor, model, microphone, or network.
use std::io::{self, Read};
use full_dive_core::{browser_contract, router};
use serde_json::{json, Value};

const MAX_INPUT: u64 = 8192;
fn response(text: &str) -> Value {
    match router::route(text) {
        Ok(action) => match browser_contract::checked_from_action(action) {
            Ok(Some(command)) => json!({"status":"matched","command":command}),
            Ok(None) => json!({"status":"outside_contract"}),
            Err(_) => json!({"status":"rejected"}),
        },
        Err(error) if error.starts_with("Command not recognized") => json!({"status":"unmatched"}),
        Err(_) => json!({"status":"rejected"}),
    }
}
fn main() {
    let mut bytes = Vec::new();
    let result = if io::stdin().lock().take(MAX_INPUT+1).read_to_end(&mut bytes).is_err() ||
        bytes.len() as u64 > MAX_INPUT {
        json!({"status":"rejected"})
    } else {
        match std::str::from_utf8(&bytes) {
            Ok(text) => response(text),
            Err(_) => json!({"status":"rejected"}),
        }
    };
    println!("{result}");
}

#[cfg(test)]
mod tests {
    use super::*;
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
