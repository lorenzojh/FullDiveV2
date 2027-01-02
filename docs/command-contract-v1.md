# Shared command contract v1 — integration pilot

The existing macOS Python parser and Windows Rust parser currently use different internal action forms. This additive pilot defines a shared Rust command type and a cross-platform parser regression corpus before switching any live execution paths. Mac and Windows runtime files remain unchanged.

## Envelope

An example command (one action only):

```json
{"version":1,"target":"brave","action":{"kind":"new_tab"}}
```

The version is mandatory. Browser target is an enum: auto, default, chrome, brave, edge. Auto is an explicit legacy-adapter selection policy (currently connected browser/default fallback on Windows, Chrome on Mac), not a claim that the active OS window was identified. Named targets are available for launch/new-tab only in this pilot. An unsupported named browser is never silently replaced with another one. Windows-specific named Brave and Edge fixtures are not counted as Mac supported actions.

The Rust enum in crates/full-dive-core/src/lib.rs defines the exact canonical action variants, typed arguments and validation limits. The protocol is data only: no shell commands, code, arbitrary key combinations or arbitrary URL schemes. Validation rejects malformed shapes, unsupported versions and out-of-range arguments; the eventual platform executor must independently validate capabilities, focus, targets and URL validity. No execution takes place in these probes.

## Responses and escalation

ToolResult defines request_id, version, status, message, optional error_code. Both sides should use a caller-generated request ID when we connect executors. Completed means the requested observable state was verified; dispatched means an OS/browser accepted a request but completion is unknown; uncertain means effects may have occurred, do not automatically repeat. Failed, rejected and unsupported remain distinct. No implicit AI fallback for incomplete or ambiguous instructions. Cloud calls stay text-only with approval and existing privacy restrictions. Context and cancellation are session responsibilities; they are not browser operations.

## Translating the two codebases

| Intent | Legacy Mac | Legacy Windows | Shared |
| --- | --- | --- | --- |
| New tab | (new_tab, None) | Browser(op=new_tab) | new_tab |
| Zoom | zoom_in / zoom_out / zoom_reset | Browser(op=zoom,value=1/-1/0) | zoom(steps) |
| Enter / Escape | enter / escape | Browser(op=key,value=Enter/Escape) | key(key) |
| Navigate | (navigate,url) | OpenUrl(url) | navigate(url) |
| Scroll | (scroll,pixels) | Browser(op=scroll,value=pixels) | scroll(pixels) |
| Tab selection | (select_tab,index) | Browser(op=select_tab,value=index) | select_tab(index) |

Do not conflate different semantics: open-find dialog vs asking for search input, page reading vs accessibility inspection, or typed text vs submission. Those and desktop, clipboard, speech, context, multi-step planning are deliberately deferred. Google search in the initial corpus is translated to a literal navigate URL. A later structured search action should eliminate platform encoding differences for multi-word queries.

## Run tests

Windows, from root:

```powershell
cargo test --manifest-path crates/full-dive-core/Cargo.toml
```

This tests the core validator plus the actual legacy Windows parser by including router.rs in an integration test only. Existing router unit tests also run. No Windows UI, mic, extension, network/model call or automation is launched. Cargo may need ordinary dependency downloads on the first build.

macOS, from root using the existing project's Python environment:

```sh
python3 tools/check_mac_contract.py
```

This invokes browser_extended.parse only and compares the mapped outputs to the same corpus. For an environment without the Mac sources:

```sh
python3 tools/check_mac_contract.py --self-test
```

The latter checks only tuple-to-contract mappings, NOT the real Mac parser.

## Gate

Compare exact outputs from both platform parsers. Resolve failures or explicitly declare unsupported operations before moving live command handling. Do not remove the legacy parsers yet. Next phase: extract deterministic rules into this Rust crate; Windows calls it directly, Mac uses a bounded local CLI/IPC adapter initially. Only then route approved actions through platform engines. No heavyweight models or runtime additions in this phase.
