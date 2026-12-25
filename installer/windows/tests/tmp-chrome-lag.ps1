# TAM (khong gop): do luong giao dien cua Chrome co dung lai khi vua mo hay khong, co va khong co bo go.
param([string]$Arm, [string]$Dir)
$ErrorActionPreference = 'Stop'
$src = Get-Content (Join-Path $PSScriptRoot 'test-typing.ps1') -Raw -Encoding UTF8
$m = [regex]::Match($src, "(?s)Add-Type @'\r?\n(.*?)\r?\n'@")
Add-Type $m.Groups[1].Value
Add-Type @'
using System; using System.Text; using System.Threading; using System.Runtime.InteropServices; using System.Collections.Generic;
public static class Beat {
    [DllImport("user32.dll")] static extern IntPtr SendMessageTimeoutW(IntPtr h, uint m, IntPtr w, IntPtr l, uint f, uint ms, out IntPtr r);
    static volatile bool stop; static Thread th; public static List<string> Log = new List<string>();
    public static long Now() { return DateTimeOffset.UtcNow.ToUnixTimeMilliseconds() % 1000000; }
    public static void Start(IntPtr h) {
        stop = false; Log = new List<string>();
        th = new Thread(() => { while (!stop) { long t = Now(); var sw = System.Diagnostics.Stopwatch.StartNew(); IntPtr r;
            SendMessageTimeoutW(h, 0, IntPtr.Zero, IntPtr.Zero, 0, 15000, out r);
            if (sw.ElapsedMilliseconds >= 100) lock (Log) Log.Add(t.ToString("D6") + ":" + sw.ElapsedMilliseconds);
            Thread.Sleep(10); } });
        th.IsBackground = true; th.Start();
    }
    public static string Stop() { stop = true; th.Join(16000); lock (Log) return string.Join(" ", Log.ToArray()); }
}
'@
$trace = Join-Path $env:TEMP 'tv-trace.log'
$env:TEXTVN_TSF_TRACE = $trace
if ($Arm -eq 'tv') {
    Start-Process (Join-Path $Dir 'TextVN.exe') -ArgumentList '--autostart' -WorkingDirectory $Dir -WindowStyle Hidden
    Start-Sleep -Seconds 5
    & (Join-Path $Dir 'textvn-cli.exe') register | Out-Host
    Start-Sleep -Seconds 3
}
$page = ([uri](Resolve-Path (Join-Path $PSScriptRoot 'chat-page.html')).Path).AbsoluteUri
$exe = "$env:ProgramFiles\Google\Chrome\Application\chrome.exe"
$base = Join-Path $env:TEMP 'tv-lag'
foreach ($k in 0..5) {
    Set-Content -Path $trace -Value '' -ErrorAction SilentlyContinue
    $sw = [Diagnostics.Stopwatch]::StartNew()
    Start-Process $exe -ArgumentList @("--user-data-dir=`"$base-$k`"", '--no-first-run', '--no-default-browser-check', '--disable-session-crashed-bubble', '--do-not-de-elevate', "--app=$page") | Out-Null
    $proc = $null
    for ($i = 0; $i -lt 300 -and -not $proc; $i++) {
        Start-Sleep -Milliseconds 100
        $proc = Get-Process -Name chrome -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowTitle -like 'TVCHAT sent=*' } | Select-Object -First 1
    }
    if (-not $proc) { Write-Host "KQ $Arm k=$k khong mo duoc"; continue }
    $open = $sw.ElapsedMilliseconds
    $win = $proc.MainWindowHandle
    [Beat]::Start($win)
    $how = [TvKeys]::FocusLadder($win, $win)
    Start-Sleep -Milliseconds 4000
    $t0 = [Beat]::Now()
    [TvKeys]::Type('chaof banj'); $t1 = [Beat]::Now(); [TvKeys]::Tap(0x0D)
    $sw.Restart()
    while ($sw.ElapsedMilliseconds -lt 15000 -and [TvKeys]::Title($win) -notlike 'TVCHAT sent=1 *') { Start-Sleep -Milliseconds 10 }
    $sent = $sw.ElapsedMilliseconds
    Start-Sleep -Milliseconds 1500
    $st = [Beat]::Stop()
    $title = [TvKeys]::Title($win) -replace '[^\x20-\x7E]', '?'
    Write-Host "KQ $Arm $env:TV_OS k=$k mo=$open focus=$how go=$t0 enter=$t1 gui=$sent khung=[$st] $title"
    if ($Arm -eq 'tv' -and $sent -gt 700) { Get-Content $trace | Select-Object -Last 120 | ForEach-Object { "TR $_" } | Out-Host }
    Get-Content $trace -ErrorAction SilentlyContinue | Where-Object { $_ -match ' slow ' } | ForEach-Object { "SLOW k=$k $_" } | Out-Host
    Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 800
}
