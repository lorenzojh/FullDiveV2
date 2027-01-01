import sys
from pathlib import Path
from voice_router import ask_agent
from usage_tracker import status, enabled
import time
import queue
from collections import deque

import numpy as np
import sounddevice as sd
import onnxruntime as ort
import torch

from silero_vad import load_silero_vad


# Configuration
SAMPLE_RATE = 16000
BLOCK_SIZE = 512
SPEECH_THRESHOLD = 0.5
SILENCE_SECONDS = 0.55
MAX_RECORDING_SECONDS = 30
VOICE = "am_michael"

ort.set_default_logger_severity(3)
torch.set_num_threads(1)

print("Starting FullDive Voice...", flush=True)

vad = load_silero_vad(onnx=True)

def speak(text):
    import subprocess
    from diagnostics import activity

    activity(text)
    message = str(text).strip()
    if not message:
        return

    try:
        subprocess.run(
            ["/usr/bin/say", message],
            check=True,
            timeout=60,
        )
    except (OSError, subprocess.CalledProcessError, subprocess.TimeoutExpired) as error:
        print(f"Local speech failed: {error}", flush=True)

def listen():
    status("Listening")
    audio_queue = queue.Queue(maxsize=128)
    pre_roll = deque(maxlen=10)
    frames = []

    speaking = False
    silent_blocks = 0
    voiced_blocks = 0

    silence_limit = int(
        SILENCE_SECONDS * SAMPLE_RATE / BLOCK_SIZE
    )

    max_blocks = int(
        MAX_RECORDING_SECONDS * SAMPLE_RATE / BLOCK_SIZE
    )

    vad.reset_states()

    def callback(indata, frame_count, timing, status):
        try:
            audio_queue.put_nowait(
                indata[:, 0].copy()
            )
        except queue.Full:
            pass

    print("\nListening...", flush=True)

    with sd.InputStream(
        samplerate=SAMPLE_RATE,
        channels=1,
        dtype="float32",
        blocksize=BLOCK_SIZE,
        callback=callback
    ):
        while True:
            if not enabled():
                return None
            try:
                chunk = audio_queue.get(timeout=0.1)
            except queue.Empty:
                continue

            probability = vad(
                torch.from_numpy(chunk),
                SAMPLE_RATE
            ).item()

            is_voice = probability >= SPEECH_THRESHOLD

            if not speaking:
                pre_roll.append(chunk)

                if is_voice:
                    speaking = True
                    frames.extend(pre_roll)
                    voiced_blocks = 1
                    status("Speech detected")
                    print("Speech detected", flush=True)

                continue

            frames.append(chunk)

            if is_voice:
                silent_blocks = 0
                voiced_blocks += 1
            else:
                silent_blocks += 1

            if (
                silent_blocks >= silence_limit
                or len(frames) >= max_blocks
            ):
                if voiced_blocks < 5:
                    frames.clear()
                    pre_roll.clear()
                    speaking = False
                    silent_blocks = 0
                    voiced_blocks = 0
                    vad.reset_states()
                    continue

                return np.concatenate(frames)


def transcribe(audio):
    import subprocess
    import tempfile
    import soundfile as sf
    from pathlib import Path

    start = time.perf_counter()

    app = (
        (Path(__file__).resolve().parent)
        / "AppleSpeech.app"
    )

    try:
        with tempfile.TemporaryDirectory() as folder:
            audio_file = Path(folder) / "speech.wav"
            sf.write(audio_file, audio, SAMPLE_RATE)

            output = Path(folder) / "transcript.txt"
            errors = Path(folder) / "speech.err"
            result = subprocess.run(
                ["/usr/bin/open", "-n", "-W", "-g", "-o", str(output),
                 "--stderr", str(errors), "-a", str(app), "--args", str(audio_file)],
                capture_output=True,
                text=True,
                timeout=55
            )

            if result.returncode != 0:
                print("Apple Speech:", result.stderr)
                return ""

            text = output.read_text().strip() if output.exists() else ""
            if errors.exists() and not text:
                print("Apple Speech:", errors.read_text().strip())
            if text.startswith("Authorization failed:"):
                return ""

    except subprocess.TimeoutExpired:
        print("Apple Speech timed out.")
        return ""

    print(
        f"Apple Speech: {time.perf_counter()-start:.2f}s",
        flush=True
    )
    return text

def main():
    print("\nFullDive Voice is ready.")
    print("Say 'stop listening' to exit.")

    status("Idle")

    while True:
        if not enabled():
            import desktop_commands
            desktop_commands.pending = None
            status("Idle")
            time.sleep(0.2)
            continue

        audio = listen()
        if audio is None or not enabled():
            continue

        status("Transcribing")
        text = transcribe(audio)
        if not enabled():
            continue

        if not text:
            continue

        print(f"\nYou: {text}", flush=True)

        if text.lower().strip(".!?") == "stop listening":
            from pathlib import Path
            Path("overlay_state.txt").write_text("idle")
            status("Idle")
            continue

        # Temporary response until Codex is connected.
        status("Processing")
        response = ask_agent(text)

        print(f"FullDive: {response}", flush=True)
        speak(response)

try:
    main()
except KeyboardInterrupt:
    sd.stop()
    print("\nFullDive stopped.")
