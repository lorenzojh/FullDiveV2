$ErrorActionPreference = 'Stop'
$reg = 'HKCU:\Software\Google\Chrome\NativeMessagingHosts\com.full_dive_windows.browser'
if (Test-Path -LiteralPath $reg) { Remove-Item -LiteralPath $reg }
Write-Host 'Native host registration removed. Remove the Full Dive Windows extension from chrome://extensions to disconnect it. Local key is retained for reinstall.'
