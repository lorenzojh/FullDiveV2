# Strict local UI Automation adapters and in-memory Windows OCR.
$ErrorActionPreference='Stop'
[Console]::InputEncoding=[Text.UTF8Encoding]::new($false)
[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
$value=[Console]::In.ReadToEnd()
try {
    Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class FDDesktop {
 [StructLayout(LayoutKind.Sequential)] public struct Rect { public int Left,Top,Right,Bottom; }
 [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
 [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hwnd,out Rect rect);
}
'@
    $hwnd=[FDDesktop]::GetForegroundWindow()
    if ($hwnd -eq [IntPtr]::Zero) { throw 'No foreground window.' }
    if ($env:MAX_CONTROL_OP -eq 'ocr') {
        Add-Type -AssemblyName System.Drawing,System.Windows.Forms,System.Runtime.WindowsRuntime
        $null=[Windows.Media.Ocr.OcrEngine,Windows.Foundation,ContentType=WindowsRuntime]
        $null=[Windows.Graphics.Imaging.BitmapDecoder,Windows.Foundation,ContentType=WindowsRuntime]
        $null=[Windows.Graphics.Imaging.SoftwareBitmap,Windows.Foundation,ContentType=WindowsRuntime]
        $null=[Windows.Graphics.Imaging.BitmapPixelFormat,Windows.Foundation,ContentType=WindowsRuntime]
        $null=[Windows.Graphics.Imaging.BitmapAlphaMode,Windows.Foundation,ContentType=WindowsRuntime]
        $null=[Windows.Storage.Streams.InMemoryRandomAccessStream,Windows.Foundation,ContentType=WindowsRuntime]
        $null=[Windows.Storage.Streams.DataWriter,Windows.Foundation,ContentType=WindowsRuntime]
        $null=[Windows.Media.Ocr.OcrResult,Windows.Foundation,ContentType=WindowsRuntime]
        $method=[System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object {
          $_.Name -eq 'AsTask' -and $_.IsGenericMethodDefinition -and $_.GetGenericArguments().Length -eq 1 -and $_.GetParameters().Length -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1'
        } | Select-Object -First 1
        if (!$method) { throw 'Windows Runtime async adapter unavailable.' }
        function AwaitResult($operation,[Type]$t) {
            $task=$method.MakeGenericMethod($t).Invoke($null,@($operation))
            if (!$task.Wait(15000)) { throw 'Local OCR timed out.' }
            return $task.Result
        }
        $engine=[Windows.Media.Ocr.OcrEngine]::TryCreateFromUserProfileLanguages()
        if (!$engine) { throw 'No installed Windows OCR language. Install a supported language pack.' }
        $rect=New-Object FDDesktop+Rect
        if (![FDDesktop]::GetWindowRect($hwnd,[ref]$rect)) { throw 'Could not locate the foreground window.' }
        $screen=[Windows.Forms.SystemInformation]::VirtualScreen
        $bounds=[Drawing.Rectangle]::Intersect([Drawing.Rectangle]::FromLTRB($rect.Left,$rect.Top,$rect.Right,$rect.Bottom),$screen)
        if ($bounds.Width -lt 1 -or $bounds.Height -lt 1 -or ([long]$bounds.Width*$bounds.Height) -gt 33000000) { throw 'Visible window is empty or too large.' }
        $bmp=$null;$graphics=$null;$memory=$null;$stream=$null;$writer=$null;$scaled=$null;$software=$null
        try {
            $bmp=[Drawing.Bitmap]::new($bounds.Width,$bounds.Height,[Drawing.Imaging.PixelFormat]::Format32bppArgb)
            $graphics=[Drawing.Graphics]::FromImage($bmp)
            $graphics.CopyFromScreen($bounds.Location,[Drawing.Point]::Empty,$bounds.Size)
            $limit=[Windows.Media.Ocr.OcrEngine]::MaxImageDimension
            $ratio=[Math]::Min(1,[double]$limit/[Math]::Max($bmp.Width,$bmp.Height))
            $image=$bmp
            if ($ratio -lt 1) {
              $scaled=[Drawing.Bitmap]::new($bmp,[int]([Math]::Max(1,[Math]::Floor($bmp.Width*$ratio))),[int]([Math]::Max(1,[Math]::Floor($bmp.Height*$ratio))))
              $image=$scaled
            }
            $memory=[IO.MemoryStream]::new()
            $image.Save($memory,[Drawing.Imaging.ImageFormat]::Png)
            $stream=[Windows.Storage.Streams.InMemoryRandomAccessStream]::new()
            $writer=[Windows.Storage.Streams.DataWriter]::new($stream)
            $writer.WriteBytes($memory.ToArray())
            $null=AwaitResult ($writer.StoreAsync()) ([uint32])
            $null=$writer.DetachStream()
            $stream.Seek(0)
            $decoder=AwaitResult ([Windows.Graphics.Imaging.BitmapDecoder]::CreateAsync($stream)) ([Windows.Graphics.Imaging.BitmapDecoder])
            $software=AwaitResult ($decoder.GetSoftwareBitmapAsync([Windows.Graphics.Imaging.BitmapPixelFormat]::Bgra8,[Windows.Graphics.Imaging.BitmapAlphaMode]::Ignore)) ([Windows.Graphics.Imaging.SoftwareBitmap])
            $result=AwaitResult ($engine.RecognizeAsync($software)) ([Windows.Media.Ocr.OcrResult])
            $text=[string]$result.Text
            if (!$text.Trim()) { [Console]::Write('Local OCR found no text.') }
            else { [Console]::Write($text.Substring(0,[Math]::Min(10000,$text.Length))) }
        } finally { foreach($object in @($software,$writer,$stream,$memory,$graphics,$scaled,$bmp)){if($object){try{$object.Dispose()}catch{}}} }
        return
    }
    Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes
    $root=[Windows.Automation.AutomationElement]::FromHandle($hwnd)
    if (!$root) { throw 'Foreground window has no accessible UI.' }
    switch ($env:MAX_CONTROL_OP) {
        'inspect' {
            $walker=[Windows.Automation.TreeWalker]::ControlViewWalker
            $lines=[Collections.Generic.List[string]]::new()
            function Visit($item,[int]$depth) {
                if (!$item -or $depth -gt 5 -or $lines.Count -ge 120) { return }
                try {
                    $name=$item.Current.Name
                    if($item.Current.IsPassword){$name='[password field]'}
                    if (!$item.Current.IsOffscreen) { $lines.Add(('  '*$depth)+$item.Current.ControlType.ProgrammaticName+': '+$name) }
                    $child=$walker.GetFirstChild($item)
                    while($child -and $lines.Count -lt 120){ Visit $child ($depth+1);$child=$walker.GetNextSibling($child) }
                } catch {}
            }
            Visit $root 0
            [Console]::Write(($lines -join "`n"))
        }
        'click' {
            if (!$value.Trim()) {throw 'Missing control name.'}
            $condition=[Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::NameProperty,$value,[Windows.Automation.PropertyConditionFlags]::IgnoreCase)
            $all=$root.FindAll([Windows.Automation.TreeScope]::Descendants,$condition)
            $matches=@(foreach($e in $all){if($e.Current.IsEnabled -and !$e.Current.IsOffscreen -and !$e.Current.IsPassword){$e}})
            if($matches.Count -ne 1){throw "Control missing or ambiguous: $($matches.Count) visible enabled matches."}
            $control=$matches[0]
            $pattern=$null
            if($control.TryGetCurrentPattern([Windows.Automation.InvokePattern]::Pattern,[ref]$pattern)){
                $pattern.Invoke()
                [Console]::Write('Invoked matching accessible control. Inspect the window to verify outcome.')
            }else{throw 'This control has no supported Invoke action; use manual input.'}
        }
        'set_text' {
            $focus=[Windows.Automation.AutomationElement]::FocusedElement
            if(!$focus -or $focus.Current.IsPassword -or $focus.Current.IsOffscreen -or !$focus.Current.IsEnabled -or $focus.Current.ProcessId -ne $root.Current.ProcessId){throw 'No eligible focused field in foreground app.'}
            $pattern=$null
            if(!$focus.TryGetCurrentPattern([Windows.Automation.ValuePattern]::Pattern,[ref]$pattern) -or $pattern.Current.IsReadOnly){throw 'Focused control does not support editable ValuePattern.'}
            $pattern.SetValue($value)
            if($pattern.Current.Value -ceq $value){[Console]::Write('Focused accessible field set; verified value. Not submitted.')}
            else{[Console]::Write('SetValue requested; provider did not return the same value. Inspect manually.')}
        }
        default { throw 'Unknown desktop operation.' }
    }
} catch { [Console]::Error.WriteLine($_.Exception.Message);exit 1 }
