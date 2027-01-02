@echo off
setlocal
cd /d "%~dp0"
set "FULL_DIVE_DEBUG=1"
set "EXE=full-dive-windows.exe"
if not exist "%EXE%" set "EXE=target\release\full-dive-windows.exe"
if not exist "%EXE%" (
  echo Build first using build-and-test.cmd.
  pause
  exit /b 1
)
echo Starting Full Dive Windows in verbose diagnostic mode.
echo Logs may contain command text, transcriptions and tool results. Review before sharing.
echo.
"%EXE%" --overlay --debug
set "RESULT=%ERRORLEVEL%"
echo.
echo Overlay process exited with code %RESULT%.
echo Logs: %LOCALAPPDATA%\FullDiveWindows\logs
pause
exit /b %RESULT%
