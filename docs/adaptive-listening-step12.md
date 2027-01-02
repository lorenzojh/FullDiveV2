# Step 12 — Adaptive Windows listening

Normal local speech capture now observes 100 ms PCM frames before gain.
The shared Rust endpoint heuristic adapts to quieter background input
before onset, requires three consecutive frames over the onset threshold,
then waits for 1.4 seconds of consecutive quiet after a short utterance
or 1.8 seconds after at least three seconds of active frames. Renewed
activity resets the quiet counter. The capture still retains all audio
through the detected pause; no speech chunks are removed.

The existing 7-second default hard cap (FULL_DIVE_RECORD_SECONDS, 2–20
seconds) and manual Finish still apply. If no plausible onset is detected,
recording continues to the existing cap or Finish, allowing quiet-microphone
recognition rather than dropping the command. Existing digital-silence
handling remains. Recording duration may be extended explicitly for longer
commands. No new dependencies, model requests, background thread, or
microphone activity while idle. The current direct-SAPI diagnostic path,
microphone test and fixed-duration recognition comparison are unchanged.

This is energy-based endpoint detection, not a semantic understanding
of sentence completion or a calibrated speech confidence measure.
Noise and intentional pauses can still cause premature or delayed endpoints.
Keep the existing automatic execution allowlist and transcript review gates.
The default is on for normal native capture; to temporarily disable it:

```powershell
$env:FULL_DIVE_ADAPTIVE_LISTENING = "off"
.\platforms\windows\target\step12\release\full-dive-windows.exe --browser chrome --overlay
```

To re-enable, exit the overlay and remove that environment override:

```powershell
Remove-Item Env:FULL_DIVE_ADAPTIVE_LISTENING -ErrorAction SilentlyContinue
```

## Verification

Run the shared Rust and Windows Rust suites. Simulated tests check short
speech followed by quiet, ordinary pauses, longer speech, quiet/spiky
input, background adaptation, and invalid frames. They do not measure
recognition accuracy or native WinMM behavior.

On Windows, try Talk with "open notepad", pause naturally during a longer
phrase, and compare with fixed-length mode. Try Finish before the cap,
and check noisy/quiet microphone cases. The diagnostic log records only
the endpoint reason and elapsed time (not raw audio). Verify recognition
still starts after the microphone is released. Automatic execution remains
as before: Details -> Auto: on for allowlisted commands. No continuous
listening, persistence, or speech-interruption changes in this batch.
