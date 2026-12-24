function Open-Chat([string]$name, [string]$exe, [string]$hash) {
    $page = 'file:///' + ((Resolve-Path '.github\tmp-y5\chat.html').Path -replace '\\', '/') + $hash
    $ud = Join-Path $env:TEMP ('y5-' + [guid]::NewGuid().ToString('N')); New-Item -ItemType Directory -Force $ud | Out-Null
    if ($name -eq 'firefox') {
        Set-Content (Join-Path $ud 'user.js') -Encoding ASCII -Value 'user_pref("browser.aboutwelcome.enabled", false);','user_pref("browser.shell.checkDefaultBrowser", false);','user_pref("browser.startup.homepage_override.mstone", "ignore");','user_pref("datareporting.policy.dataSubmissionEnabled", false);','user_pref("termsofuse.bypassNotification", true);'
        $al = @('-no-remote', '-profile', "`"$ud`"", '-new-window', $page)
    } else { $al = @("--user-data-dir=`"$ud`"", '--no-first-run', '--no-default-browser-check', '--do-not-de-elevate', "--app=$page") }
    Start-Process $exe -ArgumentList $al | Out-Null
    for ($i = 0; $i -lt 60; $i++) { Start-Sleep -Milliseconds 500
        $p = Get-Process -Name $name -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowTitle -like 'TVCHAT*' } | Select-Object -First 1
        if ($p) { $a = @{ Name = $name; Proc = $p; Main = $p.MainWindowHandle; Edit = $p.MainWindowHandle }; Ensure-Focus $a; Start-Sleep -Seconds 4; return $a } }
    throw "khong mo duoc $name"
}
function Round-Chat($a, [string]$tag, [int]$d, [int]$wait, [bool]$verbose) {
    if ($env:TEXTVN_TSF_TRACE) { Add-Content $env:TEXTVN_TSF_TRACE "=== $tag" }
    [TvKeys]::Type("chaof banj$($script:tail)`n"); if ($d) { Start-Sleep -Milliseconds $d }; [TvKeys]::Type("ddi hocj`n")
    for ($i = 0; $i -lt $wait; $i++) { Start-Sleep -Milliseconds 100; if ([TvKeys]::Title($a.Main) -like 'TVCHAT sent=2 *') { break } }
    Start-Sleep -Milliseconds 200
    $t = [TvKeys]::Title($a.Main).Normalize([Text.NormalizationForm]::FormC)
    $ok = $t.StartsWith('TVCHAT sent=2 [' + (U 'ch\u00e0o b\u1ea1n/\u0110i h\u1ecdc') + ']')
    $short = if ($ok -and -not $verbose) { $t.Substring(0, [Math]::Min(60, $t.Length)) } else { $t }
    Write-Host "Y5 $(if ($ok) { 'OK ' } else { 'BAD' }) $tag :: $short"
    if (-not $ok -and $env:TEXTVN_TSF_TRACE -and $script:dumped -lt 6) { $script:dumped++; $l = @(Get-Content $env:TEXTVN_TSF_TRACE); $s = [array]::LastIndexOf($l, "=== $tag"); $l[$s..($l.Count - 1)] | ForEach-Object { "  T $_" } | Out-Host }
    [TvKeys]::Tap(0x74); Start-Sleep -Milliseconds 900
}
$script:dumped = 0
$ff = "$env:ProgramFiles\Mozilla Firefox\firefox.exe"; $edge = "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe"
