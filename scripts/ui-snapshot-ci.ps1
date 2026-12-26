# SPDX-License-Identifier: GPL-3.0-or-later
# UI-1 (docs/10-shared/QUALITY-GATES.md): pictures of the REAL floating panels and windows of this commit, at the
# runner's scale and at a second display scale, so a reviewer can open them. ASCII only (G7/E32).
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts/ui-snapshot-ci.ps1 -Out ui-snapshots
#
# Fixed sample sentences and default config only (G8). CI machines only: it changes the display scale.
param([string]$Out = "ui-snapshots")
$ErrorActionPreference = "Stop"
$root = Resolve-Path (Join-Path $PSScriptRoot "..")
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System; using System.Runtime.InteropServices;
public static class TvDpi {
  [DllImport("user32.dll", SetLastError = true)]
  static extern bool SystemParametersInfo(uint action, int param, IntPtr pv, uint ini);
  [DllImport("user32.dll")] static extern uint GetDpiForSystem();
  [DllImport("user32.dll")] static extern IntPtr SetThreadDpiAwarenessContext(IntPtr c);
  [DllImport("user32.dll")] static extern IntPtr MonitorFromPoint(long pt, uint flags);
  [DllImport("shcore.dll")] static extern int GetDpiForMonitor(IntPtr m, int t, out uint x, out uint y);
  // SPI_SETLOGICALDPIOVERRIDE: steps above the recommended scale, no sign-out needed.
  public static bool Set(int steps) { return SystemParametersInfo(0x009F, steps, IntPtr.Zero, 1); }
  public static uint Get() {
    SetThreadDpiAwarenessContext(new IntPtr(-4));
    uint x, y; return GetDpiForMonitor(MonitorFromPoint(0, 2), 0, out x, out y) == 0 ? x : GetDpiForSystem();
  }
}
"@

Push-Location $root
try {
    cargo build --locked -p textvn-tray
    if ($LASTEXITCODE -ne 0) { throw "build textvn-tray failed" }
    cargo build --locked -p textvn-win-tsf --example doc_snapshot
    if ($LASTEXITCODE -ne 0) { throw "build doc_snapshot failed" }
} finally { Pop-Location }
$bin = Join-Path $root "target\debug"

function Invoke-Snapshot([string]$Exe, [string[]]$Arguments) {
    $p = Start-Process $Exe -ArgumentList $Arguments -Wait -PassThru -NoNewWindow
    if ($p.ExitCode -ne 0) { throw "$(Split-Path -Leaf $Exe) failed, exit code $($p.ExitCode)" }
}

function Capture {
    $dpi = [TvDpi]::Get()
    $dir = Join-Path $Out "dpi$dpi"
    if (Test-Path $dir) { return }
    $tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("textvn-snap-" + [guid]::NewGuid().ToString("N"))
    New-Item -ItemType Directory -Force $dir, $tmp | Out-Null
    Invoke-Snapshot "$bin\TextVN.exe" @("--ui-snapshot", "$tmp\ui")
    Invoke-Snapshot "$bin\examples\doc_snapshot.exe" @("$tmp\feat")
    Get-ChildItem $tmp -Recurse -Filter *.bmp | ForEach-Object {
        $img = [System.Drawing.Image]::FromFile($_.FullName)
        try { $img.Save((Join-Path (Resolve-Path $dir) ($_.BaseName + ".png")), [System.Drawing.Imaging.ImageFormat]::Png) }
        finally { $img.Dispose() }
    }
    Remove-Item -Recurse -Force $tmp
    foreach ($need in "assist", "emoji-inline", "emoji-picker", "emoji-browser") {
        if (-not (Test-Path (Join-Path $dir "$need.png"))) { throw "missing $need.png at $dpi DPI" }
    }
    Write-Host "ok $dir"
}

Capture
# The largest scale the runner's screen allows; some runners offer only one.
if (Get-Command Set-DisplayResolution -ErrorAction SilentlyContinue) {
    try { Set-DisplayResolution -Width 1920 -Height 1080 -Force } catch { Write-Host "keep resolution: $_" }
}
try {
    foreach ($steps in 4, 2, 1) {
        [void][TvDpi]::Set($steps)
        Start-Sleep -Seconds 2
        if ([TvDpi]::Get() -gt 96) { break }
    }
    Capture
} finally { [void][TvDpi]::Set(0) }
