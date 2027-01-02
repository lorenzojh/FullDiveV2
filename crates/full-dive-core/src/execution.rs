//! Shared execution response helpers. This module never executes or retries actions.
use crate::{ResultState, ToolResult, VERSION};
use serde::{Deserialize, Serialize};

impl ToolResult {
    pub fn success(request_id: String, status: ResultState, message: String) -> Self {
        assert!(matches!(status, ResultState::Completed | ResultState::Dispatched));
        Self { version: VERSION, request_id, status, message, error_code: None }
    }

    pub fn error(request_id: String, status: ResultState, code: &str, message: String) -> Self {
        assert!(matches!(status, ResultState::Rejected | ResultState::Failed | ResultState::Uncertain | ResultState::Unsupported));
        Self { version: VERSION, request_id, status, message, error_code: Some(code.into()) }
    }

    pub fn is_success(&self) -> bool {
        matches!(self.status, ResultState::Completed | ResultState::Dispatched)
    }

    /// Compatibility shim for platform UIs that still consume text responses.
    pub fn into_legacy(self) -> Result<String, String> {
        match self.status {
            ResultState::Completed | ResultState::Dispatched => Ok(self.message),
            ResultState::Uncertain => Err(format!("Outcome uncertain; inspect before retrying. {}", self.message)),
            _ => Err(self.message),
        }
    }
}

/// Supplied by platform adapters after lightweight, non-executing setup checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CapabilityState {
    /// Adapter/setup detected; actual permissions and runtime availability unverified.
    Detected,
    Missing,
    Unsupported,
    /// Available adapter but setup or permission state has not been checked.
    Unverified,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapabilityReport {
    pub version: u8,
    pub platform: String,
    pub desktop: CapabilityState,
    pub browser_bridge: CapabilityState,
    pub native_browser_launch: CapabilityState,
    pub local_speech_recognition: CapabilityState,
    pub local_speech_synthesis: CapabilityState,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn result_states_and_serialization() {
        for state in [ResultState::Completed, ResultState::Dispatched] {
            let r = ToolResult::success("test-1".into(), state, "ok".into());
            assert!(r.is_success());
            assert_eq!(r.error_code, None);
            let restored: ToolResult = serde_json::from_str(&serde_json::to_string(&r).unwrap()).unwrap();
            assert_eq!(restored, r);
        }
        for state in [ResultState::Failed, ResultState::Rejected, ResultState::Unsupported, ResultState::Uncertain] {
            let r = ToolResult::error("test-2".into(), state, "test_error", "not confirmed".into());
            assert!(!r.is_success());
            let message = r.into_legacy().unwrap_err();
            if state == ResultState::Uncertain {
                assert!(message.starts_with("Outcome uncertain; inspect before retrying."));
            } else {
                assert_eq!(message, "not confirmed");
            }
        }
    }

    #[test]
    fn capability_report_roundtrip() {
        use CapabilityState::*;
        let report = CapabilityReport {
            version: VERSION, platform: "windows".into(), desktop: Unverified,
            browser_bridge: Missing, native_browser_launch: Unverified,
            local_speech_recognition: Detected, local_speech_synthesis: Unverified,
        };
        let json = serde_json::to_value(&report).unwrap();
        assert_eq!(json["browser_bridge"], "missing");
        assert_eq!(serde_json::from_value::<CapabilityReport>(json).unwrap(), report);
    }
}
