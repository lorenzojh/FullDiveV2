import sys
from pathlib import Path
from voice_router import ask_agent
from usage_tracker import status, enabled
import time
import queue
import threading
import subprocess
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

speech_lock = threading.Lock()
speech_process = None

def interrupt():
    global speech_process
    with speech_lock:
        if speech_process is not None and speech_process.poll() is None:
            speech_process.terminate()
        speech_process = None

def speak(text):
    from diagnostics import activity
    global speech_process
    if not text or not enabled(): return
    activity(text)
    interrupt()
    # Short spoken feedback reduces microphone echo and keeps commands moving.
    message = str(text).strip()
    if len(message) > 100: return  # Full response remains in console and overlay.
    if __import__("os").environ.get("FULLDIVE_SPEAK", "0") != "1": return
    with speech_lock:
        try:
            speech_process = subprocess.Popen(['/usr/bin/say', message])
        except OSError as error:
            print(f'Local speech failed: {error}', flush=True)

def listen(audio_queue, generation):
    status("Listening")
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

    print("\nListening...", flush=True)

    while True:
        if not enabled() or generation != session_generation:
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
                interrupt()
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

session_generation = 0

def main():
    global session_generation
    from voice_router import reset
    from diagnostics import failure
    audio_queue = queue.Queue(maxsize=128)
    utterances = queue.Queue(maxsize=2)
    def callback(indata, frame_count, timing, flags):
        if not enabled(): return
        try: audio_queue.put_nowait(indata[:,0].copy())
        except queue.Full:
            try: audio_queue.get_nowait()
            except queue.Empty: pass
    def worker():
        while True:
            generation, audio = utterances.get()
            if generation != session_generation or not enabled(): continue
            try:
                text = transcribe(audio)
                if generation != session_generation or not enabled() or not text: continue
                print(f'You: {text}', flush=True)
                if text.lower().strip('.!?') == 'stop listening':
                    Path(__file__).resolve().with_name('overlay_state.txt').write_text('idle')
                    interrupt()
                    continue
                response = ask_agent(text)
                print(f'FullDive: {response}', flush=True)
                if generation == session_generation and utterances.empty(): speak(response)
            except Exception:
                failure('VOICE_WORKER_FAILED')
    threading.Thread(target=worker, daemon=True).start()
    print('FullDive browser voice ready.', flush=True)
    while True:
        if not enabled():
            interrupt()
            status('Idle')
            time.sleep(.1)
            continue
        session_generation += 1
        reset()
        while not audio_queue.empty():
            try: audio_queue.get_nowait()
            except queue.Empty: break
        with sd.InputStream(samplerate=SAMPLE_RATE, channels=1, dtype='float32', blocksize=BLOCK_SIZE, callback=callback):
            while enabled():
                audio = listen(audio_queue, session_generation)
                if audio is not None and enabled():
                    try: utterances.put_nowait((session_generation, audio))
                    except queue.Full: print('Voice queue full; please repeat.', flush=True)
        session_generation += 1
        interrupt()

if __name__ == '__main__':
    try: main()
    except KeyboardInterrupt: pass
    finally:
        interrupt()
        status('Idle')
