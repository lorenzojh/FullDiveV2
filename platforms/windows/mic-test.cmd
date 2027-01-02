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
echo Detected microphone devices:
"%EXE%" --mic-devices
echo.
echo Speak normally after the ready message. This test captures levels only.
"%EXE%" --debug --mic-test
set "RESULT=%ERRORLEVEL%"
echo.
echo Test exited with code %RESULT%.
echo Logs: %LOCALAPPDATA%\FullDiveWindows\logs
pause
exit /b %RESULT%
