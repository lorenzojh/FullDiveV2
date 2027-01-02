# Fixed browser launch adapter. Input is a whitelisted browser identifier.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Console]::InputEncoding = New-Object System.Text.UTF8Encoding($false)
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false)
$value = [Console]::In.ReadToEnd()
try {
    if ($env:MAX_CONTROL_OP -notin @('browser_new_tab','browser_launch')) { throw 'Unknown browser request.' }
    $browser = $value.Trim().ToLowerInvariant()
    if ($browser -eq 'default') {
        $choice = Get-ItemProperty -LiteralPath 'HKCU:\Software\Microsoft\Windows\Shell\Associations\UrlAssociations\https\UserChoice' -Name ProgId -ErrorAction SilentlyContinue
        $progId = [string]$choice.ProgId
        if ($progId -match '^BraveHTML($|\.)') { $browser = 'brave' }
        elseif ($progId -match '^ChromeHTML($|\.)') { $browser = 'chrome' }
        elseif ($progId -match '^MSEdgeHTM($|\.)') { $browser = 'edge' }
        else { throw 'Default browser not identified as Brave, Chrome or Edge. Name the installed browser explicitly.' }
    }
    switch ($browser) {
        'brave' { $name='Brave'; $file='brave.exe'; $relative='BraveSoftware\Brave-Browser\Application\brave.exe' }
        'chrome' { $name='Chrome'; $file='chrome.exe'; $relative='Google\Chrome\Application\chrome.exe' }
        'edge' { $name='Edge'; $file='msedge.exe'; $relative='Microsoft\Edge\Application\msedge.exe' }
        default { throw 'Unsupported browser. Use Brave, Chrome or Edge.' }
    }
    $exe = $null
    foreach ($base in @($env:ProgramFiles, ${env:ProgramFiles(x86)}, $env:LOCALAPPDATA)) {
        if (!$base) { continue }
        $candidate = Join-Path $base $relative
        if (Test-Path -LiteralPath $candidate -PathType Leaf) { $exe=$candidate; break }
    }
    if (!$exe) {
        foreach ($base in @('HKCU:\Software\Microsoft\Windows\CurrentVersion\App Paths','HKLM:\Software\Microsoft\Windows\CurrentVersion\App Paths','HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\App Paths')) {
            $key = Join-Path $base $file
            if (!(Test-Path -LiteralPath $key)) { continue }
            $registered = (Get-Item -LiteralPath $key).GetValue('')
            $candidate = [Environment]::ExpandEnvironmentVariables([string]$registered).Trim('"')
            if ([IO.Path]::IsPathRooted($candidate) -and [IO.Path]::GetFileName($candidate) -ieq $file -and (Test-Path -LiteralPath $candidate -PathType Leaf)) { $exe=$candidate; break }
        }
    }
    if (!$exe) { throw "$name executable was not found in standard installation folders or registered App Paths." }
    if ($env:MAX_CONTROL_OP -eq 'browser_new_tab') {
        # Fixed local URL, not a user-controlled command-line argument.
        Start-Process -FilePath $exe -ArgumentList 'about:blank'
        [Console]::Write("Windows launched a blank-page request for $name. Check the browser for the new tab; if closed, it may open a window instead.")
    } else {
        Start-Process -FilePath $exe
        [Console]::Write("$name launch requested.")
    }
} catch {
    [Console]::Error.WriteLine($_.Exception.Message)
    exit 1
}
