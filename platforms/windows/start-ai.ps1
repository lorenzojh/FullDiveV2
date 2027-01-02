# Optional, interactive OpenRouter configuration. No API key is written to a file.
$ErrorActionPreference='Stop'
$exe=Join-Path $PSScriptRoot 'full-dive-windows.exe'
if (!(Test-Path -LiteralPath $exe -PathType Leaf)) { $exe=Join-Path $PSScriptRoot 'target\release\full-dive-windows.exe' }
if (!(Test-Path -LiteralPath $exe -PathType Leaf)) { throw 'Build first using build-and-test.cmd or cargo build --release.' }
Write-Host 'Local tools and speech are always processed on your PC.'
Write-Host 'OpenRouter may bill for text planning requests. Set a limited API key budget in your OpenRouter account.'
Write-Host 'Use exact model IDs from https://openrouter.ai/models .'
$models=Read-Host 'Primary and backup model IDs, comma-separated, in preferred order (required)'
if (!$models.Trim()) { throw 'Enter at least one model ID.' }
$advanced=Read-Host 'Advanced model IDs, comma-separated (optional)'
$auto=Read-Host 'Send unmatched natural language commands to OpenRouter automatically? [y/N]'
$secure=Read-Host 'OpenRouter API key (hidden; not saved)' -AsSecureString
$ptr=[Runtime.InteropServices.Marshal]::SecureStringToBSTR($secure)
try {
    $env:OPENROUTER_API_KEY=[Runtime.InteropServices.Marshal]::PtrToStringBSTR($ptr)
    $env:FULL_DIVE_MODELS=$models
    $env:FULL_DIVE_ADVANCED_MODELS=$advanced
    $env:FULL_DIVE_AUTO_AI=if($auto -match '^(y|yes)$'){'1'}else{'0'}
    Write-Host 'For explicit requests, use "ask ai <request>". Approve proposed actions separately.'
    & $exe --overlay
} finally {
    [Runtime.InteropServices.Marshal]::ZeroFreeBSTR($ptr)
    Remove-Item Env:OPENROUTER_API_KEY -ErrorAction SilentlyContinue
    Remove-Item Env:FULL_DIVE_MODELS -ErrorAction SilentlyContinue
    Remove-Item Env:FULL_DIVE_ADVANCED_MODELS -ErrorAction SilentlyContinue
    Remove-Item Env:FULL_DIVE_AUTO_AI -ErrorAction SilentlyContinue
}
