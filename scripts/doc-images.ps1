# SPDX-License-Identifier: GPL-3.0-or-later
# Doc screenshots (README, user guide, enterprise guide) - recaptured from the REAL UI of the current build
# (owner 2026-12-05: feature docs must have pictures of the current UI; E159). ASCII only (G7/E32).
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts/doc-images.ps1
#
# - Control Panel, "Go tat & Tu dien", Emoji panel: `TextVN.exe --ui-snapshot` (temporary default config).
# - Faded suggestion, `:` emoji list, grammar assistant: `examples/doc_snapshot.rs` (real session, fixed sample
#   sentences, its own editor window - never types into other apps, never captures the screen).
# - Control Panel with an enterprise policy: writes a SAMPLE `%ProgramData%\TextVN\policy.json` while
#   capturing, then deletes it; if the machine already has a real policy the image is skipped (never touches
#   the administrator's file).
# G8: default config + sample sentences only, no user data.
param(
    [string]$Out = (Join-Path $PSScriptRoot "..\docs\images")
)
$ErrorActionPreference = "Stop"
$root = Resolve-Path (Join-Path $PSScriptRoot "..")
Add-Type -AssemblyName System.Drawing

Push-Location $root
try {
    cargo build -j 2 -p textvn-tray
    if ($LASTEXITCODE -ne 0) { throw "build textvn-tray failed" }
    cargo build -j 2 -p textvn-win-tsf --example doc_snapshot
    if ($LASTEXITCODE -ne 0) { throw "build doc_snapshot failed" }
} finally { Pop-Location }

$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root "target" }
$tray = Join-Path $target "debug\TextVN.exe"
$feat = Join-Path $target "debug\examples\doc_snapshot.exe"
$tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("textvn-doc-images-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force $tmp, $Out | Out-Null

function Invoke-Snap([string]$exe, [string[]]$argv) {
    Start-Process -FilePath $exe -ArgumentList $argv -Wait -PassThru -NoNewWindow | Out-Null
}

Invoke-Snap $tray @("--ui-snapshot", "$tmp\ui")
Invoke-Snap $feat @("$tmp\feat")

$policyDir = Join-Path $env:ProgramData "TextVN"
$policy = Join-Path $policyDir "policy.json"
if (Test-Path $policy) {
    Write-Host "skip policy image: $policy already exists on this machine"
} else {
    New-Item -ItemType Directory -Force $policyDir | Out-Null
    '{"policy_version":1,"locked":{"method":"telex","assist":{"mode":"off"},"style_profile":{"enabled":false},"suggest":{"emoji_inline":false}}}' |
        Set-Content -Encoding ascii $policy
    try { Invoke-Snap $tray @("--ui-snapshot", "$tmp\policy") }
    finally { Remove-Item $policy -Force }
}

# capture file -> name in docs/images
$map = [ordered]@{
    "ui\settings.bmp"            = "bang-dieu-khien.png"
    "ui\words-tab0-macros.bmp"   = "go-tat.png"
    "ui\words-tab1-english.bmp"  = "tu-dien-en.png"
    "ui\emoji-browser.bmp"       = "bang-emoji.png"
    "feat\ghost.bmp"             = "goi-y-chu-mo.png"
    "feat\emoji-inline.bmp"      = "emoji-khi-go.png"
    "feat\assist.bmp"            = "tro-ly-ngu-phap.png"
    "policy\settings.bmp"        = "chinh-sach-khoa.png"
}
$missing = 0
foreach ($k in $map.Keys) {
    $src = Join-Path $tmp $k
    if (-not (Test-Path $src)) {
        if ($k -like "policy\*" -and (Test-Path $policy)) { continue }
        Write-Host "MISSING $k"; $missing++; continue
    }
    $img = [System.Drawing.Image]::FromFile($src)
    try { $img.Save((Join-Path $Out $map[$k]), [System.Drawing.Imaging.ImageFormat]::Png) }
    finally { $img.Dispose() }
    $f = Get-Item (Join-Path $Out $map[$k])
    Write-Host ("ok {0} {1} KB" -f $f.Name, [math]::Round($f.Length / 1KB))
}
Remove-Item -Recurse -Force $tmp

# AUDIT-110: Store listing screenshot (store/screenshots/01-bang-dieu-khien.png, 1920x1080, S4 >= 1366x768)
# rebuilt from the same Control Panel capture so it never goes stale. Uploading it to Partner Center stays a
# manual owner step.
$cp = Join-Path $Out "bang-dieu-khien.png"
if (Test-Path $cp) {
    $W = 1920; $H = 1080
    $src = [System.Drawing.Image]::FromFile($cp)
    $canvas = New-Object System.Drawing.Bitmap $W, $H
    $g = [System.Drawing.Graphics]::FromImage($canvas)
    try {
        $rect = New-Object System.Drawing.Rectangle 0, 0, $W, $H
        $c1 = [System.Drawing.Color]::FromArgb(236, 236, 236)
        $c2 = [System.Drawing.Color]::FromArgb(250, 250, 250)
        $brush = New-Object System.Drawing.Drawing2D.LinearGradientBrush $rect, $c1, $c2, 90
        $g.FillRectangle($brush, $rect)
        $scale = [math]::Min(($H - 120) / $src.Height, ($W - 200) / $src.Width)
        $w = [int]($src.Width * $scale); $h = [int]($src.Height * $scale)
        $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
        $g.DrawImage($src, [int](($W - $w) / 2), [int](($H - $h) / 2), $w, $h)
        $store = Join-Path $root "store\screenshots\01-bang-dieu-khien.png"
        $canvas.Save($store, [System.Drawing.Imaging.ImageFormat]::Png)
        Write-Host "ok store\screenshots\01-bang-dieu-khien.png ${W}x${H}"
    } finally {
        $g.Dispose(); $canvas.Dispose(); $src.Dispose()
    }
}
if ($missing -gt 0) { exit 1 }
