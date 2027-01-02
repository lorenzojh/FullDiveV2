# Combined Steps 13–14 — Windows hands-free pilot and reusable tooling

The expanded native overlay has a new Hands-free button. Starting it explicitly
enables Automatic mode, clears stale conversational context and initiates
native local speech capture. The compact Talk button becomes Stop. Disabling
hands-free leaves one-shot Automatic mode selected; the Auto toggle still
switches between Manual and Automatic.

- A successfully executed, allowlisted routine command is followed by a short
  650 ms guard interval, then another capture. The worker completes any
  synchronous speech output before the next capture, preventing its own
  synthesized voice from being recorded concurrently. This is half-duplex
  echo avoidance, not acoustic echo cancellation or listening during speech.
- Quiet recording windows without a plausible energy onset bypass Whisper;
  hands-free pauses after eight such windows (about a minute at the existing
  seven-second cap). The detector is not calibrated speech confidence;
  other sounds may still trigger recognition and low input may be missed.
- A capture that reaches its hard duration limit after plausible activity
  produces a transcript for review, not automatic dispatch. Errors,
  uncertain actions, and unsupported or review-required commands pause
  hands-free without automatically retrying or invoking cloud models.
- The previous automatic permission allowlist is unchanged. No shell
  execution, clicks, text insertion, arbitrary apps or AI proposals are
  automatically approved by enabling hands-free.
- Use Stop, Hands-free: on or Cancel to stop new captures and discard a
  pending transcript. An already dispatched OS action or synchronous spoken
  response may complete; no promise of instantaneous interruption. A queued
  hands-free automatic request checks a per-session stop token before dispatch.
- Say an exact "stop listening", "pause listening", "stop", or "cancel"
  while listening to pause. Say "mute voice responses" / "enable voice
  responses", or use the existing Voice toggle. Voice setting applies to
  subsequent responses; recognition stays local. During response playback
  the mic is closed, so speech commands cannot interrupt playback in this
  half-duplex pilot. Click Stop to prevent further capture.
- Normal one-shot Auto and Manual modes, diagnostic fixed-duration capture,
  hard cap, and transcript review stay available. Continuous mode requires
  adaptive native capture (not direct SAPI). Preferences reset on restart;
  persistent settings and full interruption/echo cancellation remain pending.

## Verification

Run the permanent repository scripts from the root (PowerShell):

```powershell
.\tools\test-all.ps1
.\tools\build-release.ps1
.\platforms\windows\target\handsfree\release\full-dive-windows.exe --browser chrome --overlay
```

Mac regression runner (not a native execution test or release packager):

```bash
./tools/test-all.sh
```

The build script does not change browser native-host registrations. Existing
working browser bridge hosts can remain connected; replace them only when
the browser protocol changes. Choose a different build target if locked.
Use tools/apply-patch.ps1 for future patches; it checks reverse applicability
and never undoes or automatically commits changes.

Manual Windows test: expand Details, turn Hands-free on, wait for Speak now,
say "open notepad", wait for response and the next Speak now, say "open
calculator", then "stop listening". Confirm no Run clicks were needed,
microphone activity stops, and the same sequence works with Voice off.
Try an unrecognized or review-required command and confirm listening pauses.
Try silence, a mid-sentence pause, and a Stop click during recognition. Verify
one-shot Auto/Manual modes still work. Do not execute sensitive test commands.
Native acceptance, speech accuracy and real CPU/RAM measurement remain pending.
