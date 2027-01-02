$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
$exe = Join-Path $root 'target\release\full-dive-windows.exe'
if (!(Test-Path -LiteralPath $exe -PathType Leaf)) { $exe = Join-Path $root 'full-dive-windows.exe' }
if (!(Test-Path -LiteralPath $exe -PathType Leaf)) { throw 'Build first: cargo build --release' }
$id = (Get-Content -LiteralPath (Join-Path $root 'windows\extension-id.txt') -Raw).Trim()
if ($id -notmatch '^[a-p]{32}$') { throw 'Invalid extension ID.' }
$directory = Join-Path $env:LOCALAPPDATA 'FullDiveWindows'
New-Item -ItemType Directory -Force -Path $directory | Out-Null
$keyPath = Join-Path $directory 'bridge.key'
if (!(Test-Path -LiteralPath $keyPath)) {
    $random = [System.Security.Cryptography.RandomNumberGenerator]::Create()
    $bytes = New-Object byte[] 32
    try { $random.GetBytes($bytes) } finally { $random.Dispose() }
    [IO.File]::WriteAllText($keyPath, ([BitConverter]::ToString($bytes).Replace('-','').ToLowerInvariant()), [Text.Encoding]::ASCII)
}
if (([IO.File]::ReadAllText($keyPath)).Trim() -notmatch '^[0-9a-fA-F]{64}$') {
    throw 'Existing browser bridge key is invalid. Back it up and remove it before rerunning setup; restart Chrome afterward.'
}
$manifestPath = Join-Path $directory 'native-host.json'
$manifest = @{
    name = 'com.full_dive_windows.browser'
    description = 'Full Dive Windows local native messaging bridge'
    path = $exe
    type = 'stdio'
    allowed_origins = @("chrome-extension://$id/")
}
[IO.File]::WriteAllText($manifestPath, ($manifest | ConvertTo-Json -Depth 3), (New-Object System.Text.UTF8Encoding($false)))
$reg = 'HKCU:\Software\Google\Chrome\NativeMessagingHosts\com.full_dive_windows.browser'
New-Item -Path $reg -Force | Out-Null
Set-Item -LiteralPath $reg -Value $manifestPath
Write-Host "Registered local bridge for Chrome (current user only)."
Write-Host "Load unpacked extension from: $(Join-Path $root 'extension')"
Write-Host "Expected extension ID: $id"
Write-Host 'Open chrome://extensions, enable Developer mode, select Load unpacked, choose the extension folder, and click Connect in its popup.'
