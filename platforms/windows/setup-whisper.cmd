@echo off
setlocal
cd /d "%~dp0"
echo One-time installation of Whisper Base English (59.7 MB model plus CPU runtime).
echo Downloads only official pinned files and verifies SHA256. No microphone access.
echo.
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0setup-whisper.ps1"
set "RESULT=%ERRORLEVEL%"
echo.
echo Setup exited with code %RESULT%.
pause
exit /b %RESULT%
