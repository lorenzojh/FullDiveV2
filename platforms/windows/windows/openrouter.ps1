# Fixed, text-only HTTPS adapter. The key is read from process environment only.
$ErrorActionPreference='Stop'
[Console]::InputEncoding=[System.Text.UTF8Encoding]::new($false)
[Console]::OutputEncoding=[System.Text.UTF8Encoding]::new($false)
try {
    $key=$env:OPENROUTER_API_KEY
    if (!$key) { throw 'No API key configured.' }
    $body=[Console]::In.ReadToEnd()
    $null=$body | ConvertFrom-Json
    # Require ordinary TLS; never bypass certificate checks.
    [Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12
    $result=Invoke-RestMethod -Uri 'https://openrouter.ai/api/v1/chat/completions' -Method Post -Headers @{Authorization="Bearer $key";'X-Title'='Full Dive Windows'} -ContentType 'application/json; charset=utf-8' -Body ([Text.Encoding]::UTF8.GetBytes($body)) -TimeoutSec 40
    [Console]::Write(($result | ConvertTo-Json -Depth 20 -Compress))
} catch {
    # Avoid printing request headers, API keys, full request or server body.
    $code=$null
    try { $code=[int]$_.Exception.Response.StatusCode } catch {}
    if ($code) { [Console]::Error.WriteLine("OpenRouter HTTP $code. Check model IDs, permissions or credits.") }
    else { [Console]::Error.WriteLine('OpenRouter connection or response failed; check network and key. No action executed.') }
    exit 1
}
