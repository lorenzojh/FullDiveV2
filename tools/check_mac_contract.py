"""Dry-run legacy Mac parser -> shared contract check; no calls to execute or AI."""
import argparse
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]
CASES = ROOT / "protocol" / "v1" / "cases.json"

def adapt(parsed):
    if not parsed:
        return None
    kind, value = parsed
    target = "auto"
    if kind == "open_browser":
        target = "chrome"
    plain = {"open_browser", "new_tab", "new_window", "close_tab", "restore_tab",
             "next_tab", "previous_tab", "list_tabs", "page_info", "back", "forward",
             "reload", "read_page", "play_result"}
    fields = {"navigate": "url", "select_tab": "index", "tab_title": "title", "scroll": "pixels",
              "scroll_edge": "edge", "click": "label", "type": "text", "type_search": "text",
              "media": "operation"}
    if kind in plain and value is None:
        action = {"kind": kind}
    elif kind in fields:
        action = {"kind": "type_text" if kind == "type" else kind, fields[kind]: value}
    elif kind in {"zoom_in", "zoom_out", "zoom_reset"} and value is None:
        action = {"kind": "zoom", "steps": {"zoom_in": 1, "zoom_out": -1, "zoom_reset": 0}[kind]}
    elif kind in {"enter", "escape"} and value is None:
        action = {"kind": "key", "key": kind}
    else:
        return None
    return {"version": 1, "target": target, "action": action}

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true", help="Check mapping against supplied expected tuples only, does not import Mac code.")
    args = parser.parse_args()
    if not args.self_test:
        sys.path.insert(0, str(ROOT))
        from browser_extended import parse
    else:
        parse = None
    cases = json.loads(CASES.read_text(encoding="utf-8"))
    failures = 0
    count = 0
    for case in cases:
        if not case["mac"]:
            continue
        raw = case["mac_tuple"] if parse is None else parse(case["phrase"])
        actual = adapt(raw)
        count += 1
        if actual != case["expected"]:
            print("FAIL:", case["phrase"], "\n expected:", case["expected"], "\n actual:", actual)
            failures += 1
    print(f"{count-failures}/{count} {'fixture mappings' if args.self_test else 'Mac parser cases'} passed; no automation executed.")
    return int(bool(failures))

if __name__ == "__main__":
    raise SystemExit(main())
