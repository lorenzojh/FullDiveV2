# FullDive V2

FullDive V2 is a Mac-first voice-controlled browser and desktop assistant. It uses local speech recognition and macOS speech output, then routes transcribed text to local commands. A small ONNX model helps classify browser commands.

Run ./launch.sh after installing the Python dependencies, restoring the local model files, and building the Swift app helpers.

The main loop is in voice.py. Browser and desktop actions live in browser_extended.py, desktop_commands.py, and engines/. The speech helper source is apple_speech.swift. This is an early prototype. The speech input and output path passed a test using a recorded clip. Live microphone use and interruption during playback still need verification.
