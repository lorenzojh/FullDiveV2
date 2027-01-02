# Full Dive Windows — v0.4.7 test release

Windows-first local automation, offline voice, a floating always-on-top assistant, and optional text-only model planning through OpenRouter. The target is a portable application under 90 MB, excluding Windows itself, optional installed speech/OCR language packs, and the Rust development toolchain. The actual compiled size must be measured on Windows.

## First test — no API key needed
1. Install Rust with its default MSVC build tools and Windows SDK.
2. Extract this ZIP to a new directory (not into an older version).
3. Open the extracted `full-dive-windows` folder and double-click `build-and-test.cmd`, or open it in VS Code, open a new PowerShell terminal, and run:
   ```powershell
   cargo test
   cargo build --release
   .\target\release\full-dive-windows.exe --overlay
   ```
   The batch launcher runs tests, builds the size-optimized executable, creates `dist\FullDiveWindows` and reports its real size before launching. Rust builds may download serde_json and its small dependencies; no AI models are downloaded.
4. Type `open notepad`, `list windows`, or `open github.com` into the expanded floating panel. Press Enter. Try `inspect active window` or `read screen text` with Notepad in focus.
5. Run `setup-whisper.cmd` once to install the verified CPU runtime and 59.7 MB quantized Base English model. Click Talk, wait for **Speak now**, say a routine command and it runs automatically. If speech recognition fails, typed commands remain available. Run `full-dive-windows.exe --voices` to list available local engines.
6. If the build fails, copy the first compiler error from the terminal. This source has not been compiled in the creation environment.

The portable directory contains the executable, the optional Chrome extension, setup and launch scripts, and this documentation. Keep those files together. Rust/Cargo/build tools are development dependencies only, not part of the portable application.

## Architecture

```
 Keyboard / microphone
       |           |
       |    local Windows speech-to-text
       +-----------+
                   v
        Floating Windows control
                   |
         Rust deterministic router
            |               |
     recognized command     | unresolved / explicit ask ai
            |               v
            |        OpenRouter text-only API
            |       primary + ordered fallbacks
            |       optional advanced escalation
            |               |
            |       validate proposed command
            |       user review and approval
            +---------------+
                   v
        Local execution engine
       Win32 | UI Automation | Chrome DOM | OCR
                   |
          result / action status
                   |
        local Windows text-to-speech

       "ai continue" explicitly shares bounded
       text result and plans one further step.
```

No local reasoning/vision model, no cloud speech, no audio files sent, no image uploads. The optional remote planner receives text only. Browser web navigation itself uses the internet as requested.

## Overlay

Native Win32 panel driven directly by Rust, without a PowerShell GUI subprocess. A dark, rounded GDI theme paints a static gradient header and modern buttons only as needed. The compact panel is about 95% opaque; the expanded view is fully opaque for readability. No blur, animation, GPU model or new dependencies. To force a fully opaque overlay, set `FULL_DIVE_OPAQUE=1` before launch. Topmost above ordinary windows; cannot override secure desktop, other topmost windows or some exclusive full-screen apps. Click Details to expand, drag the title to move, and click × to close. Talk uses local desktop speech recognition. Voice replies can be turned off. Status and result show which tool or model is actually being used, not hidden model reasoning. Use `--cli` for the console, `--voice` for console push-to-talk, or double-click `start-overlay.vbs` for a background launch.

The panel tries to restore focus to the previous application before running a command. If Windows prevents it, click the desired application manually and use the console's `--delay-ms 3000` option. Cancel discards a pending transcript/proposal or result; it cannot undo dispatched actions. The app deliberately reviews recognized transcripts before execution.

## Browser integration

The browser extension is needed for most tab management, DOM clicking and typing, page inspection, video controls, and reading page text. Opening websites/searches works without it (using the default browser). Named blank-tab commands such as `open a tab in the Brave browser`, `open a new tab in Chrome` and `open a new tab in Edge` use a local browser executable and request `about:blank` without an extension. An unqualified `new tab` uses the existing bridge if connected, otherwise the supported Windows default browser. A closed browser may launch a window instead; the launch result is not confirmation of a visible tab. With the correctly registered Brave extension, Brave supports the same local tab and page operations as Chrome. Run `browser-test.cmd` to dry-run the exact Brave phrase, then request a blank tab without the microphone or AI.

1. In the source or portable folder, review and run `setup-browser.ps1` in PowerShell.
2. Open `chrome://extensions` in Chrome. Enable Developer mode, click Load unpacked, choose the `extension` folder. The displayed extension ID must match `windows/extension-id.txt`.
3. Click the extension's Connect button. Keep Chrome open and run `list tabs` in Full Dive Windows.
4. If you relocate the portable folder, rerun the setup script so Chrome can locate the executable.

The extension uses Chrome native messaging and a token-authenticated loopback connection. HTTP(S) page permissions allow explicit page operations; internal Chrome pages and restricted or cross-origin frame content may be unavailable. The bridge handles one normal Chrome profile at a time. No telemetry or automatic page contents sent to AI. Remove the extension and run `remove-browser.ps1` to unregister. If script execution is blocked, review the scripts and follow your organization's Windows policy; do not disable security protections just to install.

## Optional OpenRouter

The default launch is offline/local-first. Run `start-ai.ps1` from PowerShell in the source or portable folder to enable the text-only planner. It asks for:
- Ordered primary and fallback model IDs, comma-separated (from https://openrouter.ai/models).
- Optional advanced model IDs, for a model that explicitly says a request needs escalation.
- Whether unmatched commands should automatically be sent to a remote model (default no).
- A masked API key, kept only in memory for this session. Do not paste your API key in chat or save it in source code. Configure a spending limit on the key through OpenRouter.

Commands:
- `ai status`: see configured models, auto-fallback setting.
- `ask ai <request>`: ask a question or request a tool action. Recognized ordinary commands still run locally with zero tokens.
- `approve action`: run the one shown typed proposal. The model cannot execute raw scripts or arbitrary shell commands. Proposals expire in 120 seconds.
- `reject action` or `ai reset`: discard pending model task.
- `ai continue`: explicitly share the approved action result as bounded text and request the next step. The request includes the original goal and up to three recent observations, limited to 3500 characters each. Read the result before sharing. Six approved steps per task maximum, then start a fresh request.
- For direct local commands, normal CLI/GUI paths still work with no key.

OpenRouter tries the configured model IDs in order on provider/model failure. An explicit escalation response may trigger one additional advanced-tier request. Malformed, incomplete or filtered responses are rejected rather than executed or used to override safety. The model's actual returned ID and token usage (when supplied by API) are displayed. API calls may cost money. No image/audio is sent. No remote-generated terminal execution, clipboard extraction or unrestricted script tools. The selected model proposes a single bounded command at a time; the operator approves every step. This is not unattended multi-step autonomy.

API integration references: https://openrouter.ai/docs/guides/routing/model-fallbacks and https://openrouter.ai/docs/api/api-reference/chat/create-a-chat-completion .

## Desktop automation and OCR

`inspect active window` lists up to 120 accessible controls. `desktop click NAME` invokes a single exact, visible, enabled UI Automation control. `desktop set text TEXT` replaces the focused editable accessible field and checks its returned value; does not submit. Password fields are excluded. If an app provides no suitable accessible patterns, interact manually. `read screen text` captures the visible portion of the foreground window in memory and uses Windows.Media.Ocr with an installed OCR language; no screenshots are saved or sent. It may include any other window visibly covering that region. OCR needs a supported Windows language and can be unavailable on some installations.

## Offline speech and terminal review

Native WinMM records PCM in memory for up to 7 seconds (click **Finish** to stop sooner). Live levels in the overlay show raw mic RMS in dBFS; use `mic-test.cmd` to test capture without speech recognition. Digital automatic gain targets -20 dBFS strongest-frame RMS, uses up to +30 dB amplification, and limits output peak to about -1 dBFS. Gain cannot remove noise or fix clipping that already occurred. The normalized WAV is sent by a local stdin pipe to Whisper Base English by default, or Windows System.Speech for comparison; no recordings are saved to disk or sent to the internet. Audio exists only in memory during the operation. Only the resulting text can enter the optional model planner. The Windows input volume is not modified.

Run `setup-whisper.cmd` once. It downloads the pinned x64 CPU release and the quantized English model, verifies both SHA256 digests, and installs only the CLI, companion DLLs, bundled license files and model under `%LOCALAPPDATA%\FullDiveWindows\speech\whisper-base-en`. No Python, CUDA, or GPU required. (The batch uses a process-only PowerShell execution policy for the supplied setup script; it does not change Windows policy permanently.) The installed runtime is reused by future versions. The size report includes the separately installed speech files, which must be added to the app size when checking the 90–100 MB goal. The actual build and total size are not measured here.

Run `whisper-self-test.cmd` first to verify the decoder with a locally synthesized fixed phrase (no microphone access, no execution, no audio saved). Run `speech-compare.cmd` to test three fixed routine phrases against both engines using the **same in-memory audio** for each pair. The report shows word error rate (WER, lower is better), deterministic route match, and decoding time including model load. It executes no commands. Whisper does not expose a directly comparable Windows confidence score; judge it using WER and task success, not invented percentages. Run `speech-test.cmd` for the end-to-end voice-only test. Routine local commands execute automatically; validate the result. The default recording mapper is used unless `FULL_DIVE_MIC_DEVICE` is set to a device index printed by `--mic-devices`. Set `FULL_DIVE_SPEECH_ENGINE=windows` to select Windows Speech with normalized audio; otherwise Whisper is the default. Set `FULL_DIVE_WHISPER_THREADS` to 1–16 (defaults to at most 4 CPU threads) or `FULL_DIVE_WHISPER_DIR` to an alternate verified installed runtime folder. Set `FULL_DIVE_GAIN_MODE=off` for a no-gain comparison or `FULL_DIVE_DIRECT_SPEECH=1` to compare against the original direct Windows recognizer, with no enhanced capture or meter. Set `FULL_DIVE_RECORD_SECONDS` to 2–20 seconds if needed. The Whisper model is English-only. For Windows Speech, English is preferred when installed; `FULL_DIVE_SPEECH_CULTURE` and `FULL_DIVE_SPEECH_VOICE` override speech language and voice. No cloud speech fallback.

The local user can copy code blocks from ChatGPT, preview explicitly PowerShell code, and separately type RUN within 120 seconds to execute reviewed code in a new console. This special user-only workflow is excluded from remote model proposals. All scripts run with your normal Windows permissions. See COMMANDS.txt for the full built-in command set.

## Debugging (local only)

- Run `debug-overlay.cmd` to launch with verbose logs and keep the console open after exit. Or run ` .\target\release\full-dive-windows.exe --overlay --debug` in PowerShell.
- While the overlay is running, expand Details and click **Logs: off** to turn it on. Click **Logs: on** to stop verbose logging. Basic lifecycle/status diagnostics are always recorded.
- Logs are individual session files in `%LOCALAPPDATA%\FullDiveWindows\logs` (temporary folder fallback if unavailable). Paste this folder into Explorer's address bar. The command launcher prints the exact log path. Logs are written as events happen; you do not need to wait for the app to close.
- Verbose logs include the recognized/typed command, selected deterministic rule, route and fallback, tool status and timing, helper process exit code, browser request/reply status, model tier and token count, errors, and worker heartbeats. Routine recognized voice commands execute automatically. Sensitive actions still require deliberate typed confirmation.
- Logs never intentionally capture audio, screenshots, environment dumps, or bridge authentication packets. The configured API key is redacted. Verbose text can contain private text, clipboard contents returned by a tool, URLs, model output or other secrets entered by the user. Review before sharing; delete old logs manually when no longer needed. No diagnostics are uploaded automatically.

v0.4.6 fix: the observed v0.4.5 log confirmed full WAV input and zero stdout bytes with the CLI warning about unspecified output format. Explicit `-otxt -of -` selects plain text output on stdout. Microphone and gain processing are unchanged. Verbose mode retains decoder diagnostics.

Whisper sources: https://github.com/ggml-org/whisper.cpp/releases/tag/b5907 and https://huggingface.co/ggerganov/whisper.cpp/blob/main/ggml-base.en-q5_1.bin . Runtime ZIP checksum from the Scoop Main manifest (https://github.com/ScoopInstaller/Main/blob/master/bucket/whisper-cpp.json).

Native audio API references: https://learn.microsoft.com/en-us/windows/win32/api/mmeapi/nf-mmeapi-waveinopen, https://learn.microsoft.com/en-us/windows/win32/api/mmeapi/nf-mmeapi-waveinaddbuffer and https://learn.microsoft.com/en-us/dotnet/api/system.speech.recognition.speechrecognitionengine.setinputtowavestream .

## Verification and remaining limitations

- Browser worker and popup syntax checks and four mocked Chrome integration tests passed in the creation environment; Rust audio gain/WAV, parser, message framing and planner validation unit tests are included for `cargo test`.
- The native Win32 overlay is retained with a lightweight GDI theme; Win32 and PowerShell helper code is included.
- There was no Rust compiler or Windows desktop in the creation environment. Native Windows APIs, the offline speech/OCR, actual Chrome messaging, model API connectivity and full UI have **not** been run end-to-end yet. Test locally and share build/runtime errors.
- Size budget is a goal, not measured here; use the build launcher to measure actual portable bytes.
- This version is inspired by FullDive V2's deterministic command philosophy, not a copy of the Mac UI or its implementation. The model planner is text-only, does not include a vision model, and uses opt-in cloud requests.

## Plain-text preferences and automatic commands (current development build)

Copy `config.example.txt` to `%LOCALAPPDATA%\FullDiveWindows\config.txt`. Edit the simple key=value lines and restart. Missing settings keep existing defaults. Named browser preferences are strict: `browser=brave` never falls back to Chrome or Edge for Full Dive browser commands. Set `browser=auto` to restore the previous default-browser behavior. This does not change Windows' default browser.

Use `tools/build-release.ps1` from the repository root, then register the new executable with `platforms/windows/setup-browser.ps1 -Browser Brave -ExecutablePath platforms/windows/target/preferences/release/full-dive-windows.exe`. Disable an older Full Dive extension in Brave before replacing its native host. Load or reload the generated extension folder printed by setup, enable it, and click Connect. Verify with the new executable's `--browser-status`; it should identify Brave and report connected. Double-click `start-overlay.vbs` for subsequent launches. Connected navigation reuses the active tab of the last-focused normal Brave window; without the bridge, the native URL fallback targets only Brave and may open a tab or window. A tab-control command requires the extension.

The Run button is removed. Say routine local commands or type a command followed by Enter. `continuous_listening=on` starts listening when the overlay opens; Stop or “stop listening” pauses it. Listening also pauses after bounded idle/retry windows or sensitive requests. `voice_responses=off` mutes local audio output, not microphone input. The Voice button and “voice on/off” commands change the current session; the config remains the startup preference. Arbitrary code, sensitive operations, and AI-proposed actions retain explicit confirmation. No new runtime dependencies or modules are used for these settings.

This section supersedes earlier setup and manual execution instructions in historical development documents. Native macOS runtime validation and resource measurements remain outstanding.
