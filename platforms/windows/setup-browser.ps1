param(
    [ValidateSet('Chrome','Brave','Edge')]
    [string]$Browser = 'Chrome',
    [string]$ExecutablePath
)
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
$browserId = $Browser.ToLowerInvariant()
$hostName = if ($browserId -eq 'chrome') { 'com.full_dive_windows.browser' } else { "com.full_dive_windows.browser_$browserId" }
$suffix = if ($browserId -eq 'chrome') { '' } else { "-$browserId" }
if ($ExecutablePath) {
    $exe = (Resolve-Path -LiteralPath $ExecutablePath).Path
} else {
    $exe = Join-Path $root 'target\preferences\release\full-dive-windows.exe'
    if (!(Test-Path -LiteralPath $exe -PathType Leaf)) { $exe = Join-Path $root 'target\release\full-dive-windows.exe' }
    if (!(Test-Path -LiteralPath $exe -PathType Leaf)) { $exe = Join-Path $root 'full-dive-windows.exe' }
}
if (!(Test-Path -LiteralPath $exe -PathType Leaf)) { throw 'Build first with tools/build-release.ps1.' }
$id = (Get-Content -LiteralPath (Join-Path $root 'windows\extension-id.txt') -Raw).Trim()
if ($id -notmatch '^[a-p]{32}$') { throw 'Invalid extension ID.' }
$directory = Join-Path $env:LOCALAPPDATA 'FullDiveWindows'
New-Item -ItemType Directory -Force -Path $directory | Out-Null
$keyPath = Join-Path $directory ("bridge$suffix.key")
if (!(Test-Path -LiteralPath $keyPath)) {
    $random = [System.Security.Cryptography.RandomNumberGenerator]::Create()
    $bytes = New-Object byte[] 32
    try { $random.GetBytes($bytes) } finally { $random.Dispose() }
    [IO.File]::WriteAllText($keyPath, ([BitConverter]::ToString($bytes).Replace('-','').ToLowerInvariant()), [Text.Encoding]::ASCII)
}
if (([IO.File]::ReadAllText($keyPath)).Trim() -notmatch '^[0-9a-fA-F]{64}$') {
    throw 'Existing browser bridge key is invalid. Back it up and remove it before rerunning setup; restart the selected browser afterward.'
}
$extensionFolder = Join-Path $root 'extension'
if ($browserId -ne 'chrome') {
    # The native host manifest accepts an executable path, not extra arguments.
    # A fixed executable name identifies its browser-specific local channel.
    $hostExe = Join-Path $directory "full-dive-native-$browserId.exe"
    try { Copy-Item -LiteralPath $exe -Destination $hostExe -Force } catch { throw "Cannot update the $Browser native host. Disable the Full Dive extension in $Browser, wait briefly, and retry. $($_.Exception.Message)" }
    $exe = $hostExe
    $sourceExtension = $extensionFolder
    $extensionFolder = Join-Path $directory "extensions\$browserId"
    New-Item -ItemType Directory -Force -Path $extensionFolder | Out-Null
    Copy-Item -Path (Join-Path $sourceExtension '*') -Destination $extensionFolder -Recurse -Force
    $config = 'const FULL_DIVE_HOST = Object.freeze({browser:"' + $browserId + '",name:"' + $hostName + '"});'
    [IO.File]::WriteAllText((Join-Path $extensionFolder 'host-config.js'), $config, (New-Object System.Text.UTF8Encoding($false)))
}
$manifestPath = Join-Path $directory "native-host$suffix.json"
$manifest = @{
    name = $hostName
    description = 'Full Dive Windows local native messaging bridge'
    path = $exe
    type = 'stdio'
    allowed_origins = @("chrome-extension://$id/")
}
[IO.File]::WriteAllText($manifestPath, ($manifest | ConvertTo-Json -Depth 3), (New-Object System.Text.UTF8Encoding($false)))
$regRoots = switch ($browserId) {
    'chrome' { 'HKCU:\Software\Google\Chrome\NativeMessagingHosts' }
    'edge' { 'HKCU:\Software\Microsoft\Edge\NativeMessagingHosts' }
    'brave' {
        'HKCU:\Software\BraveSoftware\Brave-Browser\NativeMessagingHosts'
        # Brave versions may consult Chrome's registry. This is a separate
        # host name; it never replaces the existing Chrome Full Dive entry.
        'HKCU:\Software\Google\Chrome\NativeMessagingHosts'
    }
}
foreach ($regRoot in $regRoots) {
    $reg = Join-Path $regRoot $hostName
    New-Item -Path $reg -Force | Out-Null
    Set-Item -LiteralPath $reg -Value $manifestPath
}
Write-Host "Registered local bridge for $Browser (current user only)."
Write-Host "Load unpacked extension from: $extensionFolder"
Write-Host "Expected extension ID: $id"
Write-Host ('Open ' + $browserId + '://extensions, enable Developer mode, select Load unpacked or reload the correct folder, and click Connect in its popup.')
