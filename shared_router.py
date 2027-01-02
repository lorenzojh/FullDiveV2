"""Optional local Rust v1 browser parser for the Mac voice engine.

No command execution here. Legacy-only intents stay in the Python router.
The binary is built once, then invoked directly (never through a shell).
"""
import json
import os
from pathlib import Path
import subprocess
from urllib.parse import urlsplit
from shared_desktop import decode as decode_desktop

ROOT = Path(__file__).resolve().parent
BINARY = ROOT / "crates/full-dive-core/target/release" / (
    "full-dive-router.exe" if os.name == "nt" else "full-dive-router"
)
MAX_INPUT = 8192
TIMEOUT = 2


class SharedRouteError(Exception):
    """The shared parser rejected the input or this Mac target is unsupported."""


class UnsupportedTarget(SharedRouteError):
    """An explicit browser target cannot be honored by the Mac adapter."""


class SharedRouterUnavailable(Exception):
    """The local executable is unavailable or returned an invalid response."""


PLAIN = {"open_browser", "new_tab", "new_window", "close_tab", "restore_tab",
         "next_tab", "previous_tab", "list_tabs", "page_info", "back", "forward",
         "reload", "read_page", "play_result"}
FIELDS = {"navigate": "url", "select_tab": "index", "tab_title": "title",
          "scroll": "pixels", "scroll_edge": "edge", "click": "label",
          "type_text": "text", "type_search": "text", "media": "operation"}


def _text(value):
    return (isinstance(value, str) and bool(value.strip()) and
            len(value.encode("utf-8")) <= 4096 and
            not any(ord(c) < 32 or 127 <= ord(c) <= 159 for c in value))


def to_mac_action(command):
    """Translate only known validated contract actions to existing Chrome tuples."""
    if not isinstance(command, dict) or set(command) != {"version", "target", "action"} or type(command["version"]) is not int or command["version"] != 1:
        raise SharedRouterUnavailable("Invalid command envelope")
    target, action = command["target"], command["action"]
    if not isinstance(action, dict) or not isinstance(action.get("kind"), str) or not isinstance(target, str):
        raise SharedRouterUnavailable("Invalid action")
    kind = action["kind"]
    if target not in {"auto", "chrome"}:
        raise UnsupportedTarget("The Mac shared router currently supports Chrome only; the requested browser was not opened.")
    if (target == "chrome" and kind not in {"open_browser", "new_tab"}) or (kind == "open_browser" and target != "chrome"):
        raise SharedRouterUnavailable("Invalid target for action")
    if kind in PLAIN and set(action) == {"kind"}:
        return kind, None
    if kind in FIELDS and set(action) == {"kind", FIELDS[kind]}:
        value = action[FIELDS[kind]]
        if kind == "select_tab":
            valid = type(value) is int and 1 <= value <= 10000
        elif kind == "scroll":
            valid = type(value) is int and 0 < abs(value) <= 1200
        elif kind == "scroll_edge":
            valid = value in ("top", "bottom")
        elif kind == "media":
            valid = value in ("play", "pause", "mute", "unmute")
        else:
            valid = _text(value)
        if kind == "navigate" and valid:
            try:
                url = urlsplit(value)
                port = url.port  # raises on malformed or out-of-range ports
                valid = (url.scheme in ("http", "https") and bool(url.hostname)
                         and not url.username and not url.password
                         and not any(c.isspace() or c in "@\\<>\"'[]" for c in value)
                         and (port is None or 1 <= port <= 65535))
            except ValueError:
                valid = False
        if valid:
            return ("type" if kind == "type_text" else kind), value
    if kind == "zoom" and set(action) == {"kind", "steps"} and type(action["steps"]) is int and action["steps"] in (-1, 0, 1):
        return {-1: "zoom_out", 0: "zoom_reset", 1: "zoom_in"}[action["steps"]], None
    if kind == "key" and set(action) == {"kind", "key"} and action["key"] in ("enter", "escape"):
        return action["key"], None
    raise SharedRouterUnavailable("Unsupported or malformed contract action")


def shared_parse(text, binary=BINARY, include_desktop=False):
    """Return a Mac tuple, None for non-contract/unmatched, or a typed error."""
    if not isinstance(text, str) or len(text.encode("utf-8")) > MAX_INPUT:
        raise SharedRouteError("Command exceeds the local parser input limit.")
    try:
        args = [str(binary)]
        if include_desktop:
            args.append("--include-desktop")
        result = subprocess.run(args, input=text, capture_output=True,
                                text=True, encoding="utf-8", timeout=TIMEOUT, check=True)
        response = json.loads(result.stdout)
    except (OSError, UnicodeError, subprocess.SubprocessError, ValueError) as error:
        raise SharedRouterUnavailable("Local shared parser unavailable") from error
    if not isinstance(response, dict):
        raise SharedRouterUnavailable("Invalid parser response")
    status = response.get("status")
    if status == "matched" and set(response) == {"status", "command"}:
        return to_mac_action(response["command"])
    if status == "desktop_matched" and include_desktop and set(response) == {"status", "command"}:
        try:
            return decode_desktop(response["command"])
        except (ValueError, UnicodeError) as error:
            raise SharedRouterUnavailable("Invalid desktop parser response") from error
    if set(response) != {"status"}:
        raise SharedRouterUnavailable("Invalid parser response")
    if status in ("outside_contract", "unmatched"):
        return None
    if status == "rejected":
        raise SharedRouteError("The shared router rejected that command; please rephrase it.")
    raise SharedRouterUnavailable("Invalid parser response")


def parse_runtime(text, legacy_parse):
    if os.environ.get("FULLDIVE_SHARED_ROUTER") != "1":
        return legacy_parse(text)
    try:
        if os.environ.get("FULLDIVE_SHARED_DESKTOP") == "1":
            action = shared_parse(text, include_desktop=True)
        else:
            action = shared_parse(text)
    except SharedRouterUnavailable:
        from diagnostics import event
        event("SHARED_ROUTER_UNAVAILABLE")
        # Fail explicitly during opt-in testing instead of silently bypassing validation.
        raise SharedRouteError("Shared router is unavailable. Build the local Rust parser or disable shared mode.")
    if action is not None:
        from diagnostics import event
        event("SHARED_ROUTER_MATCH", action=action[0] if isinstance(action, tuple) else "desktop")
        return action
    return legacy_parse(text)
