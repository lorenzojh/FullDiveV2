//! Versioned desktop action boundary. No OS calls, permission grants or retries.
use crate::{router::{Action, App}, VERSION};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum DesktopAction {
    Launch { app: App },
    ActiveWindow,
    ListWindows,
    InspectDesktop,
    FocusedElement,
    InspectActiveWindow,
    ReadScreen,
    Click { label: String },
    SetText { text: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DesktopCommand {
    pub version: u8,
    pub action: DesktopAction,
}

impl DesktopCommand {
    pub fn new(action: DesktopAction) -> Result<Self, &'static str> {
        let command = Self { version: VERSION, action };
        command.validate()?;
        Ok(command)
    }

    pub fn validate(&self) -> Result<(), &'static str> {
        use DesktopAction::*;
        if self.version != VERSION {
            return Err("unsupported desktop protocol version");
        }
        let text = match &self.action {
            Launch { app: App::Chrome | App::Brave | App::Edge } =>
                return Err("use the browser contract for named browsers"),
            Launch { app: App::Registered(name) } => Some(name),
            Click { label } => Some(label),
            SetText { text } => Some(text),
            _ => None,
        };
        if let Some(value) = text {
            if value.trim().is_empty() || value.len() > 4096 ||
                value.chars().any(char::is_control) {
                return Err("desktop payload must be nonempty, single-line and at most 4096 bytes");
            }
        }
        Ok(())
    }

    pub fn from_json(input: &str) -> Result<Self, String> {
        let command: Self = serde_json::from_str(input).map_err(|e| e.to_string())?;
        let original: serde_json::Value = serde_json::from_str(input).map_err(|e| e.to_string())?;
        let canonical = serde_json::to_value(&command).map_err(|e| e.to_string())?;
        if original != canonical {
            return Err("noncanonical or extra desktop fields".into());
        }
        command.validate().map_err(str::to_owned)?;
        Ok(command)
    }

    pub fn is_read_only(&self) -> bool {
        matches!(&self.action, DesktopAction::ActiveWindow | DesktopAction::ListWindows |
            DesktopAction::InspectDesktop | DesktopAction::FocusedElement |
            DesktopAction::InspectActiveWindow | DesktopAction::ReadScreen)
    }
}

/// None means outside this contract; errors must never fall back to execution.
pub fn from_router(action: &Action) -> Result<Option<DesktopCommand>, &'static str> {
    use DesktopAction as D;
    let action = match action {
        Action::Launch(App::Chrome | App::Brave | App::Edge) => return Ok(None),
        Action::Launch(app) => D::Launch { app: app.clone() },
        Action::ActiveWindow => D::ActiveWindow,
        Action::ListWindows => D::ListWindows,
        Action::InspectDesktop => D::InspectDesktop,
        Action::FocusedElement => D::FocusedElement,
        Action::InspectActiveWindow => D::InspectActiveWindow,
        Action::ReadScreen => D::ReadScreen,
        Action::DesktopClick(label) => D::Click { label: label.clone() },
        Action::DesktopSetText(text) => D::SetText { text: text.clone() },
        _ => return Ok(None),
    };
    DesktopCommand::new(action).map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::router::route;
    #[test]
    fn desktop_routes_roundtrip_without_execution() {
        for (phrase, expected, read_only) in [
            ("open notepad", DesktopAction::Launch { app: App::Notepad }, false),
            ("open app Example", DesktopAction::Launch { app: App::Registered("Example".into()) }, false),
            ("active window", DesktopAction::ActiveWindow, true),
            ("list windows", DesktopAction::ListWindows, true),
            ("inspect desktop", DesktopAction::InspectDesktop, true),
            ("focused element", DesktopAction::FocusedElement, true),
            ("inspect active window", DesktopAction::InspectActiveWindow, true),
            ("read screen text", DesktopAction::ReadScreen, true),
            ("desktop click Save", DesktopAction::Click { label: "Save".into() }, false),
            ("desktop set text Hello World", DesktopAction::SetText { text: "Hello World".into() }, false),
        ] {
            let cmd = from_router(&route(phrase).unwrap()).unwrap().unwrap();
            assert_eq!(cmd.action, expected, "{phrase}");
            assert_eq!(cmd.is_read_only(), read_only);
            assert_eq!(DesktopCommand::from_json(&serde_json::to_string(&cmd).unwrap()).unwrap(), cmd);
        }
    }

    #[test]
    fn rejects_invalid_desktop_commands() {
        for input in [
            r#"{"version":2,"action":{"kind":"list_windows"}}"#,
            r#"{"version":1,"action":{"kind":"shell","command":"calc"}}"#,
            r#"{"version":1,"action":{"kind":"list_windows","extra":true}}"#,
            r#"{"version":1,"action":{"kind":"click","label":""}}"#,
            r#"{"version":1,"action":{"kind":"set_text","text":"a\nb"}}"#,
            r#"{"version":1,"action":{"kind":"launch","app":"brave"}}"#,
        ] {
            assert!(DesktopCommand::from_json(input).is_err(), "{input}");
        }
        assert!(from_router(&Action::DesktopSetText("x".repeat(4097))).is_err());
        assert!(from_router(&Action::Launch(App::Registered(" ".into()))).is_err());
    }

    #[test]
    fn browser_shell_and_session_actions_stay_separate() {
        for input in ["open brave", "open github", "new tab", "git status",
                      "run the command", "cancel", "help"] {
            assert_eq!(from_router(&route(input).unwrap()).unwrap(), None, "{input}");
        }
    }
}
