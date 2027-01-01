#!/bin/bash
set -e
ROOT="$(cd "$(dirname "$0")" && pwd)"
cd "$ROOT"
printf idle > overlay_state.txt
printf Idle > runtime_status.txt
open FullDiveOverlay.app
trap 'printf idle > overlay_state.txt' EXIT
exec "$ROOT/.venv/bin/python" -u "$ROOT/voice.py"
