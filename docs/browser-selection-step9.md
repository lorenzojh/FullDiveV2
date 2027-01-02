# Step 9: isolated browser connections (Windows pilot)

Chrome continues to use its original native-host name, loopback channel and key.
Brave and Edge are optional installations with different host names, loopback
ports, authentication keys and generated extension folders. They only start
host processes while connected. The host executable uses a fixed copy name to
select the correct channel. The native host checks the request's browser field;
Chrome supports legacy clients that omit that field. The extension also checks
the detected browser identity before connecting (Edge user agent/client hint
or Brave JavaScript API/client hint). Brave identity detection can be unavailable
under some privacy settings, in which case the Brave extension refuses to
connect. Browser identity checks are compatibility checks, not a security
boundary against malicious local software.

The shared v1 contract is unchanged. Windows chooses a browser for otherwise
unqualified operations using a process-local setting:

- Default: Auto (Chrome bridge, previous Windows-default fallback).
- Explicit Chrome, Brave or Edge: that browser's bridge only. If unqualified
  navigation cannot connect, report an error rather than use another browser.
- A named new-tab command uses that browser's bridge, or its named native launch
  if unavailable before dispatch. Never retry after an uncertain result.
- Explicit browser selection does not change Windows' OS-default browser.

Select before starting the overlay or calling the CLI:

```powershell
.\platforms\windows\target\release\full-dive-windows.exe --browser brave --overlay
.\platforms\windows\target\release\full-dive-windows.exe --browser edge --browser-status
```

In the overlay, type "use browser chrome", "use browser brave",
"use browser edge", or "use browser auto" and click Run. Selection clears
pending conversational context and model proposals so old actions cannot move
to a different browser. This is a deliberate local control, not an automatic
voice action. The setting resets on process restart unless --browser is passed.

## Setup

Before rebuilding, exit all browsers that hold the old native host executable
open; disable/disconnect the relevant extension temporarily if needed. Build
the Windows release executable, then:

```powershell
.\platforms\windows\setup-browser.ps1 -Browser Chrome
.\platforms\windows\setup-browser.ps1 -Browser Brave
.\platforms\windows\setup-browser.ps1 -Browser Edge
```

Run only the commands for installed browsers you want to automate. Chrome can
reuse the source extension directory. Brave and Edge generate their own folders
under LOCALAPPDATA, displayed by setup. Load the respective folder in each
browser's extensions page, or reload the existing copy, then Connect.
Do not load the Chrome folder into Brave or Edge. Brave's separate host name
is registered both in its own user registry location and the Chrome fallback
location, without overwriting the original Chrome entry. Edge uses its own
user registry location. Use remove-browser.ps1 -Browser <name> to remove
only that browser's registration.

Run --browser <name> --browser-status; connected requires a matching identity
in the extension health response. Do not treat installed/registered as
verified. Chrome extension 0.3.0 must be reloaded for the new identity check.
Test list tabs and scrolling on a harmless page in each selected browser.

Multiple browser processes may run simultaneously, but this remains a pilot
with one native host connection per browser (not multiple profiles). Additional
host copies consume disk and running hosts consume memory; measure on target
hardware. macOS still uses its existing Chrome executor; no Mac behavior changed.
