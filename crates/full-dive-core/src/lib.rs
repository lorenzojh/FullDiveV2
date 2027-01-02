//! Versioned, platform-independent browser command vocabulary.
//! This crate never executes commands, accesses microphones, or calls models.
use serde::{Deserialize, Serialize};

pub const VERSION: u8 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Target { Auto, Default, Chrome, Brave, Edge }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind", deny_unknown_fields)]
pub enum BrowserAction {
    Navigate { url: String },
    OpenBrowser,
    NewTab, NewWindow, CloseTab, RestoreTab, NextTab, PreviousTab,
    SelectTab { index: u64 },
    TabTitle { title: String },
    ListTabs, PageInfo, Back, Forward, Reload,
    Scroll { pixels: i64 },
    ScrollEdge { edge: Edge },
    Zoom { steps: i8 },
    Key { key: Key },
    ReadPage, Click { label: String },
    TypeText { text: String }, TypeSearch { text: String },
    Media { operation: Media },
    PlayResult,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Edge { Top, Bottom }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Key { Enter, Escape }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Media { Play, Pause, Mute, Unmute }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Command {
    pub version: u8,
    pub target: Target,
    pub action: BrowserAction,
}
impl Command {
    pub fn new(target: Target, action: BrowserAction) -> Result<Self, &'static str> {
        let c = Self { version: VERSION, target, action };
        c.validate()?;
        Ok(c)
    }
    pub fn validate(&self) -> Result<(), &'static str> {
        use BrowserAction::*;
        if self.version != VERSION { return Err("unsupported protocol version"); }
        // Explicit targets are supported by the initial launch/new-tab contract only.
        if self.target != Target::Auto && !matches!(&self.action, OpenBrowser | NewTab) {
            return Err("explicit target unsupported for action");
        }
        let text_ok = |s: &str| !s.trim().is_empty() && s.len() <= 4096 && !s.chars().any(char::is_control);
        match &self.action {
            Navigate { url } => {
                let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://")).ok_or("HTTP(S) URL required")?;
                let host = rest.split(['/', '?', '#']).next().unwrap_or("");
                if !text_ok(url) || host.is_empty() || url.chars().any(|c| c.is_whitespace() || matches!(c, '@' | '\\' | '<' | '>' | '"' | '\'' | '[' | ']')) {
                    return Err("invalid or credential-bearing URL");
                }
            }
            SelectTab { index } if !(1..=10000).contains(index) => return Err("invalid tab index"),
            Scroll { pixels } if *pixels == 0 || !(-1200..=1200).contains(pixels) => return Err("invalid scroll amount"),
            Zoom { steps } if !(-1..=1).contains(steps) => return Err("invalid zoom step"),
            TabTitle { title } if !text_ok(title) => return Err("invalid tab title"),
            Click { label } if !text_ok(label) => return Err("invalid label"),
            TypeText { text } | TypeSearch { text } if !text_ok(text) => return Err("invalid text"),
            _ => {}
        }
        Ok(())
    }
    /// Validate at the contract boundary before passing data to a platform adapter.
    /// Platform executors must still check URLs, capabilities, focus, and ambiguity.
    pub fn from_json(s: &str) -> Result<Self, String> {
        let c: Self = serde_json::from_str(s).map_err(|e| e.to_string())?;
        // Explicit shape comparison also rejects extra fields on unit variants.
        let original: serde_json::Value = serde_json::from_str(s).map_err(|e| e.to_string())?;
        let canonical = serde_json::to_value(&c).map_err(|e| e.to_string())?;
        if original != canonical { return Err("noncanonical or extra fields".into()); }
        c.validate().map_err(str::to_owned)?;
        Ok(c)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResultState { Completed, Dispatched, Rejected, Failed, Uncertain, Unsupported }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolResult {
    pub version: u8,
    pub request_id: String,
    pub status: ResultState,
    pub message: String,
    pub error_code: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_invalid_and_unknown_inputs() {
        for s in [
            r#"{"version":2,"target":"auto","action":{"kind":"new_tab"}}"#,
            r#"{"version":1,"target":"auto","action":{"kind":"shell","command":"calc"}}"#,
            r#"{"version":1,"target":"auto","action":{"kind":"select_tab","index":0}}"#,
            r#"{"version":1,"target":"auto","action":{"kind":"navigate","url":"file:///test"}}"#,
            r#"{"version":1,"target":"auto","action":{"kind":"navigate","url":"https://user@example.com"}}"#,
            r#"{"version":1,"target":"brave","action":{"kind":"close_tab"}}"#,
            r#"{"version":1,"target":"auto","action":{"kind":"scroll","pixels":999999}}"#,
            r#"{"version":1,"target":"auto","action":{"kind":"key","key":"F12"}}"#,
            r#"{"version":1,"target":"auto","action":{"kind":"new_tab","other":true}}"#,
        ] { assert!(Command::from_json(s).is_err(), "{s}"); }
    }
    #[test]
    fn roundtrip() {
        let c = Command::new(Target::Brave, BrowserAction::NewTab).unwrap();
        assert_eq!(Command::from_json(&serde_json::to_string(&c).unwrap()).unwrap(), c);
    }
}

// Shared deterministic parser; execution remains in platform adapters.
pub mod router;

pub mod context;

pub mod execution;

pub mod permission;

pub mod browser_contract;

mod aliases;

pub mod browser_dispatch;

pub mod desktop_contract;

pub mod listening;

pub mod hands_free;
