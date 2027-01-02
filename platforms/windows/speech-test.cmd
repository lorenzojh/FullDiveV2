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
echo Speech recognition engine:
"%EXE%" --speech-status
echo Microphones:
"%EXE%" --mic-devices
echo Local recognizers and voices:
"%EXE%" --debug --voices
echo.
echo Microphone test. Wait for Speak now, then say "open YouTube".
"%EXE%" --debug --speech-test
set "RESULT=%ERRORLEVEL%"
echo.
echo Speech test exited with code %RESULT%.
echo Logs: %LOCALAPPDATA%\FullDiveWindows\logs
pause
exit /b %RESULT%
