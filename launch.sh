#!/bin/bash
set -e
cd "$(dirname "$0")"
APP=FullDiveStream.app/Contents
mkdir -p "$APP/MacOS"
if [[ ! -x "$APP/MacOS/FullDiveStream" || apple_stream.swift -nt "$APP/MacOS/FullDiveStream" ]]; then
  swiftc -O apple_stream.swift -o "$APP/MacOS/FullDiveStream"
fi
cat > "$APP/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict><key>CFBundleIdentifier</key><string>local.fulldive.stream</string><key>CFBundleExecutable</key><string>FullDiveStream</string><key>CFBundleName</key><string>FullDiveStream</string><key>CFBundlePackageType</key><string>APPL</string><key>NSMicrophoneUsageDescription</key><string>Listen for browser commands.</string><key>NSSpeechRecognitionUsageDescription</key><string>Transcribe browser commands on device.</string></dict></plist>
PLIST
printf idle > overlay_state.txt
printf Idle > runtime_status.txt
open FullDiveOverlay.app
trap 'printf idle > overlay_state.txt' EXIT
.venv/bin/python -u voice.py
