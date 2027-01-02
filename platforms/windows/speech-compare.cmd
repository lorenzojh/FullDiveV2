@echo off
setlocal
cd /d "%~dp0"
set "EXE=full-dive-windows.exe"
if not exist "%EXE%" set "EXE=target\release\full-dive-windows.exe"
if not exist "%EXE%" (
  echo Build first using build-and-test.cmd.
  pause
  exit /b 1
)
echo A/B recognition test: same amplified recording, two offline engines, no actions executed.
echo Close the overlay and stop other microphone users before testing.
echo.
"%EXE%" --speech-status
echo.
"%EXE%" --debug --speech-compare open YouTube
echo.
echo Press any key to test the second phrase, or close this window.
pause >nul
"%EXE%" --debug --speech-compare open Notepad
echo.
echo Press any key to test the third phrase, or close this window.
pause >nul
"%EXE%" --debug --speech-compare search for weather tomorrow
echo.
echo Logs: %LOCALAPPDATA%\FullDiveWindows\logs
pause
