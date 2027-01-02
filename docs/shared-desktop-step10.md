# Step 10 — Shared desktop command contract (Windows adapter)

Introduces a versioned, serializable Rust desktop action contract with bounded
payload validation, exact JSON envelope checking, read-only classification,
and deterministic router mapping. No new dependencies or background processes.
Browser actions remain in their separate browser contract. Shell preparation,
clipboard/session actions and system utilities are not desktop commands.

The Windows executor now validates and dispatches desktop commands through
the shared type before calling the existing native Win32 and PowerShell
helpers. The implementation preserves current permissions, focus checks,
manual/automatic mode allowlist and conservative result classification.
Invalid desktop payloads are rejected before OS calls; errors after mutation
dispatch are not automatically retried. Registered app names, control labels
and text values must be nonempty, single-line and at most 4096 UTF-8 bytes.

The contract is not an authorization grant. Native accessibility permissions,
target identity, ambiguity checks and review for sensitive operations are
still required. The Mac parser and live executor remain unchanged; a Mac
adapter and actual native permissions testing are subsequent milestones.
No proposed settings or voice changes are implemented in this batch.

## Tests

Run the shared Rust and Windows Rust suites, existing Mac parser fixtures,
Python regression tests, then release build. Unit tests cover contract
roundtrips, read/mutation classification, malformed inputs, browser and shell
separation and rejection before I/O. Mac fixtures do not test desktop execution.

Manual Windows smoke test (use a disposable app/window):
- open notepad
- list windows
- active window
- inspect active window
- read screen text (when local OCR is installed)

Keep sensitive actions under review. Existing Chromium browser checks should
still pass. Do not mark native Mac or Brave/Edge smoke tests passed until run
on those platforms/browsers.
