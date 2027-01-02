# Step 5: execution results and capability detection

Windows platform execution now returns the shared v1 ToolResult. Request IDs are process-local correlation IDs. Successful read queries are completed; other successful legacy actions are dispatched (not independently verified). Legacy mutation errors are uncertain, since an effect may have occurred. Read failures are failed. Non-platform action variants are rejected before execution. The existing UI and planner receive the original message via a compatibility adapter, with an explicit inspect-before-retrying notice on uncertain outcomes. No automatic retries or new AI escalation paths are introduced. Result metadata is logged without command payloads; error detail remains verbose-only.

This is an incremental adapter: prepared shell/clipboard/session-control paths and the macOS executor are not yet migrated. The result states reserved for explicit permission and capability decisions can be used when those adapters are integrated.

## Capability report

From the repository root:

```powershell
cargo run --manifest-path platforms/windows/Cargo.toml -- --capabilities
```

The report is local JSON. Detected means adapter or configuration found, not live verification. Missing means the relevant setup check did not pass; unsupported means this build does not provide the platform adapter. Unverified means a runtime dependency or permission was not checked. Browser bridge configuration checks the key's validity without exposing it or connecting to the browser. Whisper checks installed executable/model files without running recognition. Synthesis checks the PowerShell executable exists, not actual voices. No microphone, browser action, cloud request, background thread, or additional external dependency is involved.

Capability reporting is diagnostic only; it does not change routing or existing fallback behavior. Native execution and access permissions must still be verified on each OS, and this report does not enumerate installed browsers.

## Tests

Run the shared Rust and Windows Rust suites, then the existing Mac parser checker. Tests classify simulated results and inspect local setup without executing any target application.
