"""Check Rust-to-Python desktop transport without native I/O."""
from pathlib import Path
import sys
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from shared_router import shared_parse
from shared_desktop import DesktopRequest


def main():
    cases = [
        ("open calculator", DesktopRequest("launch", "calculator")),
        ("switch to finder", DesktopRequest("launch", "explorer")),
        ("active window", DesktopRequest("active_window")),
        ("inspect desktop", DesktopRequest("inspect_desktop")),
        ("focused element", DesktopRequest("focused_element")),
        ("inspect active window", DesktopRequest("inspect_active_window")),
        ("list windows", DesktopRequest("list_windows")),
        ("read screen text", DesktopRequest("read_screen")),
        ("desktop click Save", DesktopRequest("click")),
        ("desktop set text Hello", DesktopRequest("set_text")),
        ("open app Example", DesktopRequest("unsupported_launch")),
        ("open powershell", DesktopRequest("launch", "power_shell")),
        ("new tab", ("new_tab", None)),
        ("git status", None),
    ]
    failed = 0
    for phrase, expected in cases:
        try:
            actual = shared_parse(phrase, include_desktop=True)
            if actual != expected:
                raise ValueError("Unexpected response: {!r}".format(actual))
        except Exception as error:
            failed += 1
            print("FAIL:", phrase, error)
    print("{}/{} shared desktop transport cases passed; no automation executed.".format(len(cases)-failed, len(cases)))
    return int(bool(failed))


if __name__ == "__main__":
    raise SystemExit(main())
