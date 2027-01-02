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
echo Test 1: parse the exact Brave command without executing it.
"%EXE%" --debug --dry-run "Open a tab in the Brave Browser."
if errorlevel 1 goto failed
echo.
echo Test 2: press any key to request a blank tab in Brave. No microphone or AI.
pause >nul
"%EXE%" --debug "Open a tab in the Brave Browser."
if errorlevel 1 goto failed
echo.
echo Launch request completed. Verify that Brave opened a blank tab.
echo Logs: %LOCALAPPDATA%\FullDiveWindows\logs
pause
exit /b 0
:failed
echo Browser test failed. Copy the error above.
echo Logs: %LOCALAPPDATA%\FullDiveWindows\logs
pause
exit /b 1
