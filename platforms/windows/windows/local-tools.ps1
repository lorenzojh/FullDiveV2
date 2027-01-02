# Fixed Windows adapters. Command data enters over stdin; never Invoke-Expression.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Console]::InputEncoding = New-Object System.Text.UTF8Encoding($false)
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false)
$value = [Console]::In.ReadToEnd()
try {
    switch ($env:MAX_CONTROL_OP) {
        'speech_listen' {
            function SpeechStatus([string]$kind,[string]$message) {
                [Console]::Error.WriteLine(('FDW_SPEECH|' + $kind + '|' + ($message -replace '[\r\n]',' ')))
                [Console]::Error.Flush()
            }
            if ($value) { SpeechStatus 'transcribing' 'Loading offline recognizer for captured audio.' } else { SpeechStatus 'starting' 'Loading the offline speech recognizer. Wait for Speak now.' }
            Add-Type -AssemblyName System.Speech
            $installed = @([System.Speech.Recognition.SpeechRecognitionEngine]::InstalledRecognizers())
            if ($installed.Count -eq 0) { throw 'No offline desktop speech recognizer installed. Install a supported Windows speech language first.' }
            SpeechStatus 'diagnostic' ('Installed recognizers: ' + (($installed | ForEach-Object { $_.Culture.Name }) -join ', '))
            $culture = $env:FULL_DIVE_SPEECH_CULTURE
            if ($culture) {
                $match = @($installed | Where-Object { $_.Culture.Name -eq $culture })
                if ($match.Count -eq 0) { throw "No installed desktop recognizer for $culture." }
            } else {
                # English by default when available; other local languages remain configurable.
                $match = @($installed | Where-Object { $_.Culture.Name -eq 'en-US' })
                if (!$match.Count) { $match = @($installed | Where-Object { $_.Culture.Name -eq 'en-GB' }) }
                if (!$match.Count) { $match = @($installed | Where-Object { $_.Culture.Name -eq [Globalization.CultureInfo]::CurrentUICulture.Name }) }
                if (!$match.Count) { $match = @($installed[0]) }
            }
            $engine = [System.Speech.Recognition.SpeechRecognitionEngine]::new($match[0])
            $stream = $null
            try {
                $engine.LoadGrammar((New-Object System.Speech.Recognition.DictationGrammar))
                if ($value) {
                    $bytes = [Convert]::FromBase64String($value)
                    $stream = [System.IO.MemoryStream]::new([byte[]]$bytes, $false)
                    $engine.SetInputToWaveStream($stream)
                } else { $engine.SetInputToDefaultAudioDevice() }
                $engine.InitialSilenceTimeout = [TimeSpan]::FromSeconds(15)
                $engine.EndSilenceTimeout = [TimeSpan]::FromMilliseconds(850)
                $engine.EndSilenceTimeoutAmbiguous = [TimeSpan]::FromMilliseconds(1200)
                $engine.BabbleTimeout = [TimeSpan]::FromSeconds(15)
                $language = $match[0].Culture.Name
                SpeechStatus 'diagnostic' ('Selected recognizer: ' + $match[0].Name + ' / ' + $language)
                if ($value) { SpeechStatus 'transcribing' ('Recognizing local captured PCM (' + $language + ').') }
                else { SpeechStatus 'ready' ('Speak now (' + $language + '). Listening on the default microphone.') }
                $result = $engine.Recognize()
                if ($null -eq $result -or [string]::IsNullOrWhiteSpace($result.Text)) {
                    SpeechStatus 'diagnostic' 'Windows returned no recognition result.'
                    throw 'No speech recognized. Check the microphone levels and gain summary, then try a short phrase such as open YouTube.'
                }
                $confidence = [Math]::Round([double]$result.Confidence * 100)
                SpeechStatus 'confidence' ('Recognition confidence: ' + $confidence + '%. Review the transcript before Run.')
                # Never silently discard a nonempty transcript: the user reviews every result.
                [Console]::Write($result.Text)
            } finally { $engine.Dispose(); if ($stream) { $stream.Dispose() } }
        }
        'speech_fixture' {
            Add-Type -AssemblyName System.Speech
            $speaker = [System.Speech.Synthesis.SpeechSynthesizer]::new()
            $stream = [System.IO.MemoryStream]::new()
            try {
                $english = @($speaker.GetInstalledVoices() | Where-Object { $_.Enabled -and $_.VoiceInfo.Culture.Name -eq 'en-US' })
                if ($english.Count) { $speaker.SelectVoice($english[0].VoiceInfo.Name) }
                $speaker.SetOutputToWaveStream($stream)
                $speaker.Speak('Open YouTube.')
                $speaker.SetOutputToNull()
                [Console]::Write([Convert]::ToBase64String($stream.ToArray()))
            } finally { $speaker.Dispose(); $stream.Dispose() }
        }
        'speech_speak' {
            if (!$value.Trim()) { return }
            Add-Type -AssemblyName System.Speech
            $speaker = [System.Speech.Synthesis.SpeechSynthesizer]::new()
            try {
                if ($env:FULL_DIVE_SPEECH_VOICE) { $speaker.SelectVoice($env:FULL_DIVE_SPEECH_VOICE) }
                $speaker.SetOutputToDefaultAudioDevice()
                $speaker.Speak($value)
            } finally { $speaker.Dispose() }
        }
        'speech_voices' {
            Add-Type -AssemblyName System.Speech
            $speaker = [System.Speech.Synthesis.SpeechSynthesizer]::new()
            try {
                $voices = @($speaker.GetInstalledVoices() | Where-Object Enabled | ForEach-Object { $_.VoiceInfo.Name + ' (' + $_.VoiceInfo.Culture.Name + ')' })
                $recognizers = @([System.Speech.Recognition.SpeechRecognitionEngine]::InstalledRecognizers() | ForEach-Object { $_.Name + ' (' + $_.Culture.Name + ')' })
                [Console]::Write("Offline recognizers:`n" + ($recognizers -join "`n") + "`nOffline desktop voices:`n" + ($voices -join "`n"))
            } finally { $speaker.Dispose() }
        }
        'set_clipboard' {
            Set-Clipboard -Value $value
            [Console]::Write('Copied to clipboard.')
        }
        'read_clipboard' {
            $s = Get-Clipboard -Raw
            if ($null -ne $s) { [Console]::Write([string]$s) }
        }
        'open_chrome' {
            $paths = @('HKCU:\Software\Microsoft\Windows\CurrentVersion\App Paths\chrome.exe','HKLM:\Software\Microsoft\Windows\CurrentVersion\App Paths\chrome.exe')
            $exe = $null
            foreach ($path in $paths) {
                if (Test-Path -LiteralPath $path) { $exe = (Get-Item -LiteralPath $path).GetValue(''); break }
            }
            if (!$exe -or !(Test-Path -LiteralPath $exe -PathType Leaf)) { throw 'Google Chrome was not found.' }
            Start-Process -FilePath $exe
            [Console]::Write('Chrome launch requested.')
        }
        'open_app' {
            $app = @(Get-StartApps | Where-Object { $_.Name -ieq $value })
            if ($app.Count -ne 1) { throw 'App name missing or ambiguous. Use its exact Start menu name.' }
            Start-Process -FilePath (Join-Path $env:SystemRoot 'explorer.exe') -ArgumentList ('shell:AppsFolder\' + $app[0].AppID)
            [Console]::Write('Application launch requested.')
        }
        'inspect_desktop' {
            Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes
            $root = [System.Windows.Automation.AutomationElement]::RootElement
            $walker = [System.Windows.Automation.TreeWalker]::ControlViewWalker
            $lines = New-Object 'System.Collections.Generic.List[string]'
            function Visit($item,[int]$depth) {
                if ($null -eq $item -or $depth -gt 3 -or $lines.Count -ge 120) { return }
                try {
                    $name = $item.Current.Name
                    if ($item.Current.IsPassword) { $name = '[password field]' }
                    $lines.Add(('  ' * $depth) + $item.Current.ControlType.ProgrammaticName + ': ' + $name)
                    $child = $walker.GetFirstChild($item)
                    while ($null -ne $child -and $lines.Count -lt 120) {
                        Visit $child ($depth+1)
                        $child = $walker.GetNextSibling($child)
                    }
                } catch { }
            }
            Visit $root 0
            [Console]::Write(($lines -join "`n"))
        }
        'focused_element' {
            Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes
            $e = [System.Windows.Automation.AutomationElement]::FocusedElement
            if ($null -eq $e) { throw 'No focused accessible element.' }
            $name = $e.Current.Name
            if ($e.Current.IsPassword) { $name = '[password field]' }
            [Console]::Write($e.Current.ControlType.ProgrammaticName + ': ' + $name)
        }
        'whoami' { [Console]::Write([System.Security.Principal.WindowsIdentity]::GetCurrent().Name) }
        'uptime' {
            $boot = (Get-CimInstance Win32_OperatingSystem).LastBootUpTime
            [Console]::Write((New-TimeSpan -Start $boot -End (Get-Date)).ToString())
        }
        'df' {
            $rows = Get-PSDrive -PSProvider FileSystem | Select-Object Name,Used,Free | Format-Table -AutoSize | Out-String
            [Console]::Write($rows)
        }
        default { throw 'Unknown local operation.' }
    }
} catch {
    [Console]::Error.WriteLine($_.Exception.Message)
    exit 1
}
