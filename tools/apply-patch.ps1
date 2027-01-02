# Apply a patch once; do not reverse it, commit or push.
param([Parameter(Mandatory=$true)][string]$Patch)
$ErrorActionPreference = 'Stop'
$patchPath = (Resolve-Path -LiteralPath $Patch).Path
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    $oldPreference = $ErrorActionPreference
    try {
        $ErrorActionPreference = 'Continue'
        git apply --reverse --check $patchPath 2>$null
        $reverseExit = $LASTEXITCODE
    } finally {
        $ErrorActionPreference = $oldPreference
    }
    if ($reverseExit -eq 0) {
        Write-Host "Patch already applied; nothing changed." -ForegroundColor Green
        return
    }
    git apply --check $patchPath
    if ($LASTEXITCODE -ne 0) { throw "Patch does not match the current tree. No changes applied." }
    git apply $patchPath
    if ($LASTEXITCODE -ne 0) { throw "Patch application failed." }
    Write-Host "Patch applied." -ForegroundColor Green
} finally {
    Pop-Location
}
