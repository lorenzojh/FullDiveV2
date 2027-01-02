# Step 7: common browser aliases and opt-in Mac shared parser

The shared core now contains 104 exact aliases previously defined by the Mac intent table or fixed aliases, plus the "open wiki" shortcut. Only aliases with matching v1 browser action semantics are migrated. Windows uses these aliases immediately through the existing Rust router. The legacy Mac table remains intact for fallback until real Mac validation.

The Rust v1 browser-contract conversion previously used only in Windows regression tests is now a reusable library function. A new small binary, full-dive-router, reads one UTF-8 command from stdin (up to 8192 bytes), returns one JSON response, and exits. It cannot execute browser actions or contact a model. Its response is matched, unmatched, outside_contract, or rejected; contract validation errors are rejected, not treated as an unsupported action.

The Python Mac voice router can opt in to this parser. It runs the fixed local binary directly, with a two-second timeout and no shell, and maps the validated command to existing Chrome executor tuples. Unmatched/out-of-contract actions go to the legacy parser; a rejected command, invalid response, missing executable or explicitly unsupported browser target does not fall back. The default remains the existing Mac parser. Chrome and unqualified browser operations are supported; named Brave, Edge and OS-default-browser requests are rejected rather than silently redirected. Desktop operations, Python context/fragment handling, AppleScript, speech and API policy remain unchanged in this batch.

## Build and regression test (Windows or Mac)

From repository root:

```sh
cargo test --manifest-path crates/full-dive-core/Cargo.toml
cargo test --manifest-path platforms/windows/Cargo.toml
cargo build --release --manifest-path crates/full-dive-core/Cargo.toml --bin full-dive-router
python tools/check_mac_contract.py
python -m unittest test_shared_router test_intelligence test_stream_upgrade test_upgrade test_cloud_intent
python tools/check_shared_router.py
```

On Mac use python3 or the existing .venv/bin/python. The shared-router checker invokes the real built Rust binary for 37 original cases (including 2 unsupported named targets), plus 104 migrated aliases. No browser, microphone or cloud service is used. Python unit tests use mocks. The existing cloud approval test now explicitly opts into the mocked cloud feature, since production cloud calls are disabled by default.

## Live Mac pilot (after building the binary)

With the existing Mac prerequisites and overlay installed:

```sh
FULLDIVE_SHARED_ROUTER=1 bash launch.sh
```

Test open GitHub, open a new tab, scroll a little down, tab right, and reset page size. Compare behavior with ordinary launch.sh. Test open Brave to confirm it is rejected instead of opening Chrome. To return to the existing parser, restart without FULLDIVE_SHARED_ROUTER=1.

## Remaining work

This is a one-shot subprocess bridge, chosen for reliability and bounded lifetime; it adds process-launch latency but no resident parser process or new library dependency. Measure latency and memory on Mac before deciding whether to adopt a persistent or in-process bridge. Shared Rust context, capability/result handling and execution permissions are still Windows-only at runtime, and not every legacy Mac phrase is supported by v1. The legacy CLI (main.py) is unchanged. Do not remove the Python parser or claim native Mac integration verified until actual Mac acceptance testing.
