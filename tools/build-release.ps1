# Build only; do not change installed extension/native-host registration.
param([string]$TargetDir = 'platforms/windows/target/preferences')
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    cargo build --release --manifest-path platforms/windows/Cargo.toml --target-dir $TargetDir
    if ($LASTEXITCODE -ne 0) { throw "Release build failed. Close the running overlay or choose a separate -TargetDir." }
    $exe = Join-Path $TargetDir 'release\full-dive-windows.exe'
    if (!(Test-Path -LiteralPath $exe -PathType Leaf)) { throw "Built executable not found: $exe" }
    Write-Host "BUILD PASSED: $((Resolve-Path -LiteralPath $exe).Path)" -ForegroundColor Green
} finally {
    Pop-Location
}
