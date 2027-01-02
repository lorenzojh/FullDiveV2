# Step 6: opt-in automatic voice execution (Windows overlay)

Open the native overlay, expand Details, then click Auto: off to enable Auto: on.
The compact Talk button shows Auto talk while enabled. Speech recognition may mishear a command; there is no calibrated Whisper confidence gate.
The mode resets to Manual
on restart and cannot be changed while a capture or command is in progress.

Talk still starts one intentional local speech capture. After transcription,
Automatic mode tries the shared context parser and a conservative allowlist of
routine actions, including fixed application launches, web navigation/search,
tab opening/switching, scrolling, zooming and find. An approved command runs
once, with no Run click. Its transcript field is cleared after the worker accepts
the command, preventing accidental repeated Run clicks. A search or URL can
contact the requested website, as with manual execution.

Anything else remains in the transcript box for explicit Run review. Unknown
commands do not invoke AI automatically from this voice path, including when
legacy automatic fallback is configured. The policy blocks shell, arbitrary
apps, code blocks, clicks, text insertion, keypresses, clipboard actions, tab
closure, and other non-allowlisted actions. Pending reviewed code or AI proposals
also block automatic execution. Existing typed RUN and AI proposal approvals
remain unchanged. Refused transcripts do not consume pending context.

Discard before dispatch will discard the transcript; effects already dispatched
cannot be undone. This feature is not continuous listening, general autonomous
planning, or an OS-wide permission system. CLI and macOS voice review remain
unchanged.

## Manual acceptance checks (Windows, after build)

1. Start overlay, click Details, verify Auto: off. Talk: "open notepad"; verify
   nothing opens until Run is clicked.
2. Enable Auto, Talk: "open calculator"; verify Calculator opens without Run.
   Verify the command field clears when accepted.
3. Talk: "open", then "notepad"; verify question and application launch.
4. Talk: "open powershell", "click submit", and "ask ai open notepad" separately.
   Confirm each stays in the review box; do not click Run.
5. Turn Auto off; verify manual review returns. Restart and confirm Manual.
6. If browser bridge setup is missing, verify browser errors are shown without
   automatically retrying uncertain actions.
