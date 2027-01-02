# Step 8: shared browser dispatch and bridge diagnostics

Windows now validates supported browser actions via the same v1 Command contract
that the opt-in Mac parser uses. Shared dispatch plans distinguish native browser
launch, navigation, named or automatic new tabs, and extension operations. Named
launch/new-tab requests cannot be passed to a different connected browser. The
existing native-launch behavior remains unchanged. Unqualified navigate/new-tab
fallback is still limited to bridge unavailability before sending a request.

Known v1 actions with invalid payloads or unexpected fields are rejected before
I/O. Windows-only inspection, clipboard, find and site-search operations remain
on the existing compatibility path with an explicit allowlist. Code retrieval
and prepared-command approval stay separate. No additional dependencies or
cloud calls are introduced. Mac native execution remains unchanged.

## Read-only bridge health check

Build the Windows release binary from the repository root:

```powershell
cargo build --release --manifest-path platforms/windows/Cargo.toml
.\platforms\windows\target\release\full-dive-windows.exe --browser-status
```

The report distinguishes missing configuration, unavailable, not verified and
connected. Connected requires an authenticated local round trip to extension
version 0.2.1 (protocol 1). The health operation does not open a window, read
page content or change tabs. It is not a continuous poll or an assurance that
all browser operations will work. An older extension may not understand the health
operation; reload it and reconnect.

## Install/repair the existing Chrome bridge

After building the release binary, close the previous Full Dive overlay and
review and run `platforms/windows/setup-browser.ps1`. It registers only the
current user's Chrome native host and creates the local key if missing; an
invalid existing key now produces a clear error instead of silently installing.
The script prefers the newly built release executable when run from the source
tree. No execution-policy changes are necessary or recommended.

In Chrome, visit chrome://extensions, enable Developer mode only if appropriate
for your machine, and load the repository's platforms/windows/extension folder
as an unpacked extension (or reload the existing copy). Confirm the expected
extension ID printed by setup. Open its popup and click Connect. Run the
--browser-status command again. Only then manually test list tabs, open a new
tab, next tab, scroll down on a normal HTTP(S) page and zoom.

Brave and Edge native launches/new tabs remain supported; extension registration,
profile selection and simultaneous browser control are deferred. The extension
is still a single Chrome-profile bridge. Do not register multiple hosts on the
same loopback port until browser-specific routing is implemented.

## Regression tests

Rust tests check the original browser corpus, exact dispatch mappings and
malformed-operation rejection before I/O. The extension's Node tests are mocked
and do not launch browsers. Real browser automation needs manual validation.
