# User-initiated one-time download. No audio or credentials are uploaded.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
if ($env:PROCESSOR_ARCHITECTURE -ne 'AMD64' -and $env:PROCESSOR_ARCHITEW6432 -ne 'AMD64') {
    throw 'This prototype installer is for x64 Windows. Use the matching official CPU build for your architecture.'
}
$root = Join-Path $env:LOCALAPPDATA 'FullDiveWindows\speech'
$dest = Join-Path $root 'whisper-base-en'
$modelName = 'ggml-base.en-q5_1.bin'
$runtimeUrl = 'https://github.com/ggml-org/whisper.cpp/releases/download/b5907/whisper-bin-x64.zip'
$runtimeHash = 'ecca07b277d943e9b9f4712856a144b857271a6b333104e511e1988e80db582b'
$modelUrl = 'https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base.en-q5_1.bin'
$modelHash = '4baf70dd0d7c4247ba2b81fafd9c01005ac77c2f9ef064e00dcf195d0e2fdd2f'
function Verify-Sha($path,$expected) {
    $actual = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash
    if ($actual -ine $expected) { throw "SHA256 mismatch for $path. Download rejected; no installation performed." }
}
function Report-Size {
    $bytes = (Get-ChildItem -LiteralPath $dest -Recurse -File | Measure-Object Length -Sum).Sum
    Write-Host ('Speech runtime plus model: {0:N1} MB ({1} bytes)' -f ($bytes/1000000),$bytes)
    $portable = Join-Path $PSScriptRoot 'dist\FullDiveWindows'
    if (Test-Path -LiteralPath (Join-Path $portable 'full-dive-windows.exe')) {
        $appBytes = (Get-ChildItem -LiteralPath $portable -Recurse -File | Measure-Object Length -Sum).Sum
        Write-Host ('Combined installed app + speech size: {0:N1} MB (target 100 MB)' -f (($appBytes+$bytes)/1000000))
    }
    Write-Host "Installed at: $dest"
    Write-Host 'Run speech-compare.cmd next. Downloads are not repeated for later versions.'
}
if (Test-Path -LiteralPath $dest) {
    if ((Test-Path -LiteralPath (Join-Path $dest 'whisper-cli.exe') -PathType Leaf) -and (Test-Path -LiteralPath (Join-Path $dest $modelName) -PathType Leaf)) {
        Verify-Sha (Join-Path $dest $modelName) $modelHash
        Write-Host 'Existing Whisper installation found.'
        Report-Size
        exit 0
    }
    throw "Incomplete prior installation at $dest. Rename that folder before retrying."
}
New-Item -ItemType Directory -Force -Path $root | Out-Null
$work = Join-Path $root ('install-' + [Guid]::NewGuid().ToString('N'))
$stage = Join-Path $work 'stage'
New-Item -ItemType Directory -Force -Path $stage | Out-Null
try {
    Write-Host 'Downloading official whisper.cpp x64 CPU runtime (pinned build b5907)...'
    $zip = Join-Path $work 'whisper-bin-x64.zip'
    Invoke-WebRequest -UseBasicParsing -Uri $runtimeUrl -OutFile $zip
    Verify-Sha $zip $runtimeHash
    Write-Host 'Runtime SHA256 verified. Extracting only the CLI and associated libraries.'
    $extract = Join-Path $work 'extract'
    Expand-Archive -LiteralPath $zip -DestinationPath $extract
    $cli = @(Get-ChildItem -LiteralPath $extract -Filter 'whisper-cli.exe' -Recurse -File)
    if ($cli.Count -ne 1) { throw 'Expected exactly one whisper-cli.exe in the official archive.' }
    Copy-Item -LiteralPath $cli[0].FullName -Destination $stage
    Get-ChildItem -LiteralPath $cli[0].Directory.FullName -Filter '*.dll' -File | ForEach-Object { Copy-Item -LiteralPath $_.FullName -Destination $stage }
    Get-ChildItem -LiteralPath $extract -Recurse -File | Where-Object { $_.Name -match '^(LICENSE|COPYING|NOTICE)(\..*)?$' } | ForEach-Object {
        Copy-Item -LiteralPath $_.FullName -Destination $stage -Force
    }
    Write-Host 'Downloading Whisper Base English Q5_1 (59.7 MB)...'
    $model = Join-Path $stage $modelName
    Invoke-WebRequest -UseBasicParsing -Uri $modelUrl -OutFile $model
    Verify-Sha $model $modelHash
    Write-Host 'Model SHA256 verified.'
    Move-Item -LiteralPath $stage -Destination $dest
    Report-Size
} finally {
    if (Test-Path -LiteralPath $work) { Remove-Item -LiteralPath $work -Recurse -Force }
}
