//! Policy for an explicitly started, bounded hands-free session.
//! The platform UI owns the microphone and the actual restart timer.
pub const IDLE_WINDOW_LIMIT: u8 = 8;
pub const RETRY_LIMIT: u8 = 3;
pub const REARM_DELAY_MS: u64 = 650;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Completion {
    IdleWindow,
    LocalSuccess,
    ReviewRequired,
    RetryInput,
    Error,
}

#[derive(Default, Debug)]
pub struct HandsFree {
    active: bool,
    idle_windows: u8,
    retries: u8,
}

impl HandsFree {
    pub fn start(&mut self) {
        self.active = true;
        self.idle_windows = 0;
        self.retries = 0;
    }

    pub fn stop(&mut self) {
        self.active = false;
        self.idle_windows = 0;
        self.retries = 0;
    }

    pub fn active(&self) -> bool { self.active }

    /// Return true only if another capture may be scheduled.
    pub fn after(&mut self, completion: Completion) -> bool {
        if !self.active { return false; }
        match completion {
            Completion::IdleWindow => {
                self.idle_windows += 1;
                if self.idle_windows >= IDLE_WINDOW_LIMIT { self.stop(); }
            }
            Completion::LocalSuccess => { self.idle_windows = 0; self.retries = 0; }
            Completion::RetryInput => {
                self.retries += 1;
                if self.retries >= RETRY_LIMIT { self.stop(); }
            }
            Completion::ReviewRequired | Completion::Error => self.stop(),
        }
        self.active
    }
}

/// Exact voice stop phrases. Never interpret a substring of a command as stop.
pub fn stop_phrase(text: &str) -> bool {
    matches!(text.trim().trim_end_matches(['.', '!', '?']).trim().to_ascii_lowercase().as_str(),
        "stop listening" | "pause listening" | "stop hands-free" | "stop hands free" |
        "stop" | "cancel" | "cancel command" | "never mind")
}

/// Exact local voice-output control phrases, independent of input recognition.
pub fn voice_preference(text: &str) -> Option<bool> {
    match text.trim().trim_end_matches(['.', '!', '?']).trim().to_ascii_lowercase().as_str() {
        "mute voice responses" | "disable voice responses" | "voice off" => Some(false),
        "enable voice responses" | "unmute voice responses" | "voice on" => Some(true),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_explicit_sessions_rearm() {
        let mut h = HandsFree::default();
        assert!(!h.after(Completion::LocalSuccess));
        h.start();
        assert!(h.after(Completion::LocalSuccess));
        h.stop();
        assert!(!h.after(Completion::IdleWindow));
    }
    #[test]
    fn pause_on_review_error_or_idle_limit() {
        for reason in [Completion::ReviewRequired, Completion::Error] {
            let mut h = HandsFree::default();
            h.start();
            assert!(!h.after(reason));
        }
        let mut h = HandsFree::default();
        h.start();
        for _ in 1..IDLE_WINDOW_LIMIT { assert!(h.after(Completion::IdleWindow)); }
        assert!(!h.after(Completion::IdleWindow));
    }
    #[test]
    fn unmatched_input_retries_are_bounded() {
        let mut h=HandsFree::default();
        h.start();
        assert!(h.after(Completion::RetryInput));
        assert!(h.after(Completion::RetryInput));
        assert!(!h.after(Completion::RetryInput));
        h.start();
        assert!(h.after(Completion::RetryInput));
        assert!(h.after(Completion::LocalSuccess));
        assert!(h.after(Completion::RetryInput));
    }
    #[test]
    fn success_resets_idle_budget() {
        let mut h = HandsFree::default();
        h.start();
        for _ in 1..IDLE_WINDOW_LIMIT { assert!(h.after(Completion::IdleWindow)); }
        assert!(h.after(Completion::LocalSuccess));
        assert!(h.after(Completion::IdleWindow));
    }
    #[test]
    fn voice_preferences_are_exact_local_controls() {
        assert_eq!(voice_preference("Mute voice responses."), Some(false));
        assert_eq!(voice_preference("enable voice responses"), Some(true));
        assert_eq!(voice_preference("search for voice off"), None);
    }
    #[test]
    fn stop_is_exact() {
        for phrase in ["Stop listening.", "pause listening", "STOP", "cancel command"] {
            assert!(stop_phrase(phrase));
        }
        for phrase in ["search for stop listening", "stopwatch", "open cancel command", "don't stop"] {
            assert!(!stop_phrase(phrase));
        }
    }
}
