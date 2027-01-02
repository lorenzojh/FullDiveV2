# Run from any directory. No browser actions, microphone capture, or cloud requests.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot

function Check-Result {
    if ($LASTEXITCODE -ne 0) { throw "Regression check failed (exit $LASTEXITCODE)." }
}
Push-Location $root
try {
    Write-Host "`n=== SHARED RUST CORE ===" -ForegroundColor Cyan
    cargo test --manifest-path crates/full-dive-core/Cargo.toml
    Check-Result
    Write-Host "`n=== WINDOWS RUST APP ===" -ForegroundColor Cyan
    cargo test --manifest-path platforms/windows/Cargo.toml
    Check-Result
    Write-Host "`n=== PYTHON AND MAC PARSER ===" -ForegroundColor Cyan
    python -m unittest test_shared_desktop test_shared_router test_intelligence test_stream_upgrade test_upgrade test_cloud_intent
    Check-Result
    python tools/check_mac_contract.py
    Check-Result
    Write-Host "`n=== SHARED RELEASE PARSER ===" -ForegroundColor Cyan
    cargo build --release --manifest-path crates/full-dive-core/Cargo.toml
    Check-Result
    python tools/check_shared_router.py
    Check-Result
    python tools/check_shared_desktop.py
    Check-Result
    if (Get-Command node -ErrorAction SilentlyContinue) {
        node --test platforms/windows/tests/browser.test.cjs
        Check-Result
    } else {
        Write-Host "Node.js unavailable; optional browser extension tests skipped." -ForegroundColor Yellow
    }
    Write-Host "ALL REQUIRED CHECKS PASSED" -ForegroundColor Green
} finally {
    Pop-Location
}
