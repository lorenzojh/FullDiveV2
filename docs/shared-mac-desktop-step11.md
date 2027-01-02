# Step 11 — Opt-in Mac desktop adapter pilot

The existing local Rust parser can return a desktop contract response with
`--include-desktop`. Without that flag its browser responses and default
behavior are unchanged. Mac voice mode may opt in to both shared paths via:

```bash
cargo build --release --manifest-path crates/full-dive-core/Cargo.toml
FULLDIVE_SHARED_ROUTER=1 FULLDIVE_SHARED_DESKTOP=1 ./launch.sh
```

The two flags are required. No extra process is started per command beyond
the existing one-shot Rust parser. The Python adapter validates the desktop
envelope, imports native dependencies lazily and routes supported actions
to the existing AppKit/Accessibility and application-launch helpers.

Pilot support:
- Active window (frontmost app and focused window title)
- Inspect desktop / inspect active window (bounded existing focused-window
  Accessibility inspection, not a scan of all windows)
- Focused element
- Fixed Calculator / Finder launch (Explorer command maps to Finder)

List windows, screen OCR, desktop click, text insertion, arbitrary registered
apps, PowerShell and Notepad are explicitly unsupported in this adapter.
Browser actions remain with the browser adapter. No unsupported desktop
action is sent to browser, semantic parsing or AI. No mutation is repeated
automatically; desktop requests clear prior browser repeat context. Existing
manual/automatic Windows mode and permission policy remain unchanged.

On actual macOS hardware with Accessibility permission, test active window,
inspect active window, focused element and open calculator. Verify unsupported
desktop operations return a status and do not dispatch. Window information
can be private; it is returned locally, not sent to an AI by this adapter.

Run `python -m unittest test_shared_desktop` for simulated adapter tests.
Existing parser/browser regression suites must continue passing. These tests
do not validate native macOS accessibility permissions or app launching.
