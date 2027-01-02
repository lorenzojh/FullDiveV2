# Hands-free diagnostic follow-up

Native session logs showed a successful automatic local launch, two
`auto_review` phases, and an `incomplete_transcript` after the seven-second
capture cap. The logs did not contain the actual recognized phrases. They
do not establish a browser bridge failure or the precise cause of each refusal.

Changes:
- In adaptive native capture, a plausible activity onset grants a full new
  command window (the existing configured 2–20 seconds; default seven).
  No onset still ends at the original idle cap. Absolute capture time is
  bounded by two windows. The manual Finish and Stop controls and the
  incomplete-transcript review gate remain. Fixed-length diagnostics are
  unchanged. The onset time and bounded deadline are logged without raw audio.
- Spoken punctuation cleanup recognizes deterministic navigation/search/app
  phrases including "Go to YouTube." and "Take me to Google." while preserving
  explicit URL syntax and literal text-entry payloads. Typed commands are unchanged.
- Routine back, forward, reload, restore-tab, media playback/pause/mute,
  first visible YouTube video, site search, read-page and inspect-page now
  use the existing automatic permission path. Closing tabs, arbitrary
  clicks, text insertion, clipboard actions, shell execution and AI
  proposals remain reviewed. The browser dispatcher still validates payloads.
- Automatic reviews now distinguish pending approval, explicit manual
  control, no deterministic match, and action outside the allowlist. The
  non-payload reason is displayed in Latest result and logged as
  `[auto_review]`. Recording-limit reviews also display a reason.
- A dry, fresh-context eligibility check performs no action:
  `full-dive-windows.exe --check-automatic "Go to YouTube."`

Run tools/test-all.ps1, then tools/build-release.ps1 with a fresh target
directory to avoid overwriting the running binary. In the new overlay,
enable Hands-free and wait for Speak now. Try Go to YouTube, Open a new
tab, Go back, and Scroll down. Use the existing browser selection and
configured extension. If still refused, note the exact transcript and
Latest result (avoid sharing private text). If commands still hit the cap,
inspect the onset/deadline log; the energy heuristic may need calibration.
This fix does not implement a persistent browser preference or full
semantic endpoint detection.
