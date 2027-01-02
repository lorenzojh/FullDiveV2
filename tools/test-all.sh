#!/usr/bin/env bash
# No native desktop execution, microphone capture, or cloud requests.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ -n "${FULLDIVE_PYTHON:-}" ]]; then
    PYTHON="$FULLDIVE_PYTHON"
elif [[ -x .venv/bin/python ]]; then
    PYTHON=.venv/bin/python
else
    PYTHON=python3
fi
cargo test --manifest-path crates/full-dive-core/Cargo.toml
"$PYTHON" -m unittest test_shared_desktop test_shared_router test_intelligence test_stream_upgrade test_upgrade test_cloud_intent
"$PYTHON" tools/check_mac_contract.py
cargo build --release --manifest-path crates/full-dive-core/Cargo.toml
"$PYTHON" tools/check_shared_router.py
"$PYTHON" tools/check_shared_desktop.py
if command -v node >/dev/null 2>&1; then
    node --test platforms/windows/tests/browser.test.cjs
else
    printf '%s\n' 'Node.js unavailable; optional browser extension tests skipped.'
fi
printf '%s\n' 'ALL REQUIRED CHECKS PASSED'
