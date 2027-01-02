@echo off
setlocal
cd /d "%~dp0"
where cargo >nul 2>&1
if errorlevel 1 (
  echo Cargo was not found. Finish Rust installation and reopen this window.
  pause
  exit /b 1
)
echo Running Rust tests...
cargo test
if errorlevel 1 goto fail
echo Building size-optimized release...
cargo build --release
if errorlevel 1 goto fail
if not exist "target\release\full-dive-windows.exe" goto fail
for %%I in ("target\release\full-dive-windows.exe") do echo Executable size: %%~zI bytes.
set "DIST=dist\FullDiveWindows"
if not exist "%DIST%\extension" mkdir "%DIST%\extension"
if not exist "%DIST%\windows" mkdir "%DIST%\windows"
copy /y "target\release\full-dive-windows.exe" "%DIST%\" >nul
if errorlevel 1 goto fail
for %%F in (README.md COMMANDS.txt setup-browser.ps1 remove-browser.ps1 start-ai.ps1 start-overlay.vbs debug-overlay.cmd speech-test.cmd mic-test.cmd setup-whisper.cmd setup-whisper.ps1 speech-compare.cmd whisper-self-test.cmd browser-test.cmd) do (
  copy /y "%%F" "%DIST%\" >nul
  if errorlevel 1 goto fail
)
copy /y "windows\extension-id.txt" "%DIST%\windows\" >nul
if errorlevel 1 goto fail
xcopy "extension\*" "%DIST%\extension\" /Y /Q >nul
if errorlevel 1 goto fail
powershell -NoProfile -Command "$n=(Get-ChildItem -LiteralPath 'dist\FullDiveWindows' -Recurse -File | Measure-Object Length -Sum).Sum; Write-Host ('Portable folder size: '+$n+' bytes (target: 90000000)')"
echo.
echo Local test: click Talk, or type "open notepad", "list windows" or "inspect active window".
echo Browser DOM commands need the optional Chrome extension setup described in README.md.
echo For Whisper voice recognition, run setup-whisper.cmd once before using Talk.
echo Opening the floating controller...
start "" "%DIST%\full-dive-windows.exe" --overlay
exit /b 0
:fail
echo.
echo Build or tests failed. Copy the first compiler error and send it for debugging.
pause
exit /b 1
