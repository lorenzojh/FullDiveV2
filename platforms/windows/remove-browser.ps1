param(
    [ValidateSet('Chrome','Brave','Edge')]
    [string]$Browser = 'Chrome'
)
$ErrorActionPreference = 'Stop'
$browserId = $Browser.ToLowerInvariant()
$hostName = if ($browserId -eq 'chrome') { 'com.full_dive_windows.browser' } else { "com.full_dive_windows.browser_$browserId" }
$regRoots = switch ($browserId) {
    'chrome' { 'HKCU:\Software\Google\Chrome\NativeMessagingHosts' }
    'edge' { 'HKCU:\Software\Microsoft\Edge\NativeMessagingHosts' }
    'brave' {
        'HKCU:\Software\BraveSoftware\Brave-Browser\NativeMessagingHosts'
        'HKCU:\Software\Google\Chrome\NativeMessagingHosts'
    }
}
foreach ($regRoot in $regRoots) {
    $reg = Join-Path $regRoot $hostName
    if (Test-Path -LiteralPath $reg) { Remove-Item -LiteralPath $reg }
}
Write-Host "Native host registration removed for $Browser. Remove its Full Dive extension to disconnect. Local files and key are retained for reinstall."
