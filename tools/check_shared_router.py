"""Check the real Rust binary against the Mac contract; no automation."""
import json
from pathlib import Path
import sys
ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
sys.path.insert(0, str(ROOT / "tools"))
from shared_router import shared_parse, SharedRouteError, SharedRouterUnavailable, UnsupportedTarget
from browser_extended import parse as legacy_parse
from check_mac_contract import adapt

def main():
    cases = json.loads((ROOT / "protocol/v1/cases.json").read_text(encoding="utf-8"))
    count = failures = 0
    for case in cases:
        count += 1
        try:
            actual = shared_parse(case["phrase"])
            passed = case["mac"] and adapt(actual) == case["expected"]
        except UnsupportedTarget:
            passed = not case["mac"]
        except SharedRouteError:
            passed = False
        except SharedRouterUnavailable as error:
            print(error)
            return 1
        if not passed:
            failures += 1
            print("FAIL:", case["phrase"])
    aliases = json.loads((ROOT / "protocol/v1/shared_aliases.json").read_text(encoding="utf-8"))
    for case in aliases:
        count += 1
        phrase = case["phrase"]
        try:
            passed = shared_parse(phrase) == legacy_parse(phrase)
        except SharedRouteError:
            passed = False
        except SharedRouterUnavailable as error:
            print(error)
            return 1
        if not passed:
            failures += 1
            print("FAIL alias:", phrase)
    print(f"{count-failures}/{count} shared Rust-to-Mac cases passed (including unsupported targets); no automation executed.")
    return int(bool(failures))

if __name__ == "__main__":
    raise SystemExit(main())
