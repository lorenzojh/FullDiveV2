//! Session-local command continuity; never executes actions or calls a model.
use crate::router::{route, Action};
use serde_json::json;
use std::time::{Duration, Instant};

const TTL: Duration = Duration::from_secs(30);
#[derive(Clone, Copy)]
pub enum Pending { Open, Search, Find }
#[derive(Default, Clone)]
pub struct Context {
    pending: Option<(Pending, Instant)>,
    last: Option<(Action, Instant)>,
}
impl Context {
    pub fn clear(&mut self) { self.pending = None; self.last = None; }
    pub fn prompt(&mut self, kind: Pending) {
        self.last = None;
        self.pending = Some((kind, Instant::now()));
    }
    pub fn record(&mut self, action: &Action) {
        self.pending = None;
        self.last = if action.repeatable() || matches!(action, Action::Browser(v) if matches!(v["op"].as_str(), Some("next_tab" | "previous_tab"))) {
            Some((action.clone(), Instant::now()))
        } else { None };
    }
    pub fn resolve(&mut self, input: &str) -> Result<Action, String> {
        let parsed = route(input);
        if matches!(&parsed, Ok(Action::Cancel | Action::Quit | Action::Help)) {
            self.clear(); return parsed;
        }
        if let Some((kind, at)) = self.pending.take() {
            if at.elapsed() > TTL { self.clear(); return Err("Pending command expired; say the complete command again.".into()); }
            // A complete recognized command supersedes a fragment, rather than becoming its payload.
            if parsed.is_ok() { return parsed; }
            if input.trim().is_empty() || input.chars().any(char::is_control) { return Err("Enter a nonempty single-line value.".into()); }
            return match kind {
                Pending::Open => route(&format!("open {input}")),
                Pending::Search => route(&format!("search for {input}")),
                Pending::Find => Ok(Action::Browser(json!({"op":"find_text","value":input}))),
            }.map_err(|e| format!("Incomplete command: {e}"));
        }
        let phrase = input.trim().trim_end_matches(['.', '!', '?']).trim().to_ascii_lowercase();
        let repeat = matches!(&parsed, Ok(Action::Repeat));
        let contextual = matches!(phrase.as_str(), "next" | "previous" | "a little more" | "a bit more");
        if repeat || contextual {
            let (last, _) = self.last.as_ref().filter(|(_, at)| at.elapsed() <= TTL).ok_or("No recent repeatable action.")?;
            if repeat { return Ok(last.clone()); }
            if let Action::Browser(v) = last {
                let op = v["op"].as_str();
                match (phrase.as_str(), op) {
                    ("next", Some("next_tab" | "previous_tab")) => return Ok(Action::Browser(json!({"op":"next_tab"}))),
                    ("previous", Some("next_tab" | "previous_tab")) => return Ok(Action::Browser(json!({"op":"previous_tab"}))),
                    ("a little more" | "a bit more", Some("scroll")) => {
                        if let Some(n) = v["value"].as_i64().filter(|n| *n != 0) { return Ok(Action::Browser(json!({"op":"scroll","value":250*n.signum()}))); }
                    }
                    _ => {}
                }
            }
            return Err("Follow-up is ambiguous; say the complete command.".into());
        }
        if parsed.is_err() { self.clear(); }
        parsed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn fragments_and_cancel() {
        let mut c = Context::default();
        c.prompt(Pending::Open);
        assert_eq!(c.resolve("notepad").unwrap(), route("open notepad").unwrap());
        c.prompt(Pending::Search);
        assert_eq!(c.resolve("Rust language").unwrap(), route("search for Rust language").unwrap());
        c.prompt(Pending::Find);
        assert_eq!(c.resolve("Rust").unwrap(), Action::Browser(json!({"op":"find_text","value":"Rust"})));
        c.prompt(Pending::Open);
        assert_eq!(c.resolve("cancel").unwrap(), Action::Cancel);
        assert!(c.resolve("notepad").is_err());
    }
    #[test] fn contextual_navigation() {
        let mut c = Context::default();
        c.record(&route("scroll up").unwrap());
        assert_eq!(c.resolve("a little more").unwrap(), route("scroll up a little").unwrap());
        assert_eq!(c.resolve("again").unwrap(), route("scroll up").unwrap());
        c.record(&route("next tab").unwrap());
        assert_eq!(c.resolve("previous").unwrap(), route("previous tab").unwrap());
        c.record(&route("close tab").unwrap());
        assert!(c.resolve("again").is_err());
    }
    #[test] fn expiry_and_override() {
        let mut c = Context::default();
        c.pending = Some((Pending::Open, Instant::now() - TTL - Duration::from_secs(1)));
        assert!(c.resolve("notepad").is_err());
        c.prompt(Pending::Search);
        assert_eq!(c.resolve("open notepad").unwrap(), route("open notepad").unwrap());
        c.last = Some((route("scroll down").unwrap(), Instant::now() - TTL - Duration::from_secs(1)));
        assert!(c.resolve("again").is_err());
    }
}
