"""Opt-in Mac adapter for the shared Rust desktop contract.

Importing this module does not load PyObjC or perform OS operations.
Only explicitly supported actions in this pilot are executable.
"""
import json
from dataclasses import dataclass

READ_ACTIONS = {"active_window", "inspect_desktop", "inspect_active_window", "focused_element"}
UNSUPPORTED_READ_ACTIONS = {"list_windows", "read_screen"}
APP_NAMES = {"calculator": "Calculator", "explorer": "Finder"}
KNOWN_APPS = {"notepad", "calculator", "explorer", "power_shell", "chrome", "brave", "edge"}


@dataclass(frozen=True)
class DesktopRequest:
    kind: str
    app: str = ""


def _text(value):
    return (isinstance(value, str) and bool(value.strip()) and
            len(value.encode("utf-8")) <= 4096 and
            not any(ord(c) < 32 or 127 <= ord(c) <= 159 for c in value))


def decode(command):
    """Validate a desktop envelope before it can enter the local executor."""
    if (not isinstance(command, dict) or set(command) != {"version", "action"}
            or type(command["version"]) is not int or command["version"] != 1):
        raise ValueError("Invalid desktop envelope")
    action = command["action"]
    if not isinstance(action, dict) or not isinstance(action.get("kind"), str):
        raise ValueError("Invalid desktop action")
    kind = action["kind"]
    if kind in READ_ACTIONS | UNSUPPORTED_READ_ACTIONS and set(action) == {"kind"}:
        return DesktopRequest(kind)
    if kind == "launch" and set(action) == {"kind", "app"}:
        app = action["app"]
        if isinstance(app, str) and app in KNOWN_APPS - {"chrome", "brave", "edge"}:
            return DesktopRequest(kind, app)
        if isinstance(app, dict) and set(app) == {"registered"} and _text(app["registered"]):
            # Arbitrary app launch is not permitted by this opt-in voice pilot.
            return DesktopRequest("unsupported_launch")
    if kind in {"click", "set_text"}:
        field = "label" if kind == "click" else "text"
        if set(action) == {"kind", field} and _text(action[field]):
            return DesktopRequest(kind)
    raise ValueError("Unsupported or malformed desktop command")


def execute(request):
    """Dispatch only supported local operations; do not retry or use AI."""
    if not isinstance(request, DesktopRequest):
        return "Invalid desktop request."
    if request.kind == "launch" and request.app in APP_NAMES:
        try:
            from engines import applescript
            applescript.open_app(APP_NAMES[request.app])
            return "Launch requested for " + APP_NAMES[request.app] + "."
        except Exception:
            return "Desktop launch result is uncertain. Check the app before retrying."
    if request.kind not in READ_ACTIONS:
        return "That desktop action is not supported by the Mac desktop pilot."
    try:
        # Keep the optional native dependency lazy so browser mode is unchanged.
        from engines import accessibility
        if request.kind == "active_window":
            value = accessibility.active_window()
        elif request.kind == "focused_element":
            value = accessibility.focused_element()
        else:
            value = accessibility.inspect()
        return json.dumps(value, ensure_ascii=False, default=str)
    except PermissionError:
        return "Enable macOS Accessibility permission for Full Dive and try again."
    except Exception:
        return "Mac desktop inspection failed; no automatic retry."
