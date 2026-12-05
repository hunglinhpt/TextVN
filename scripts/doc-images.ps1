# SPDX-License-Identifier: GPL-3.0-or-later
# Ảnh tài liệu (README, hướng dẫn sử dụng, hướng dẫn doanh nghiệp) — chụp lại từ giao diện THẬT của bản đang
# build (chủ repo 2026-12-05: tài liệu tính năng phải có hình, đúng giao diện hiện tại).
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts/doc-images.ps1
#
# - Bảng điều khiển, "Gõ tắt & Từ điển", Bảng Emoji: `TextVN.exe --ui-snapshot` (cấu hình tạm mặc định).
# - Chữ mờ gợi ý, danh sách `:`, Trợ lý ngữ pháp: `examples/doc_snapshot.rs` (phiên gõ thật, câu mẫu cố định,
#   cửa sổ soạn thảo riêng — không gõ vào ứng dụng nào, không chụp màn hình).
# - Bảng điều khiển khi có chính sách doanh nghiệp: đặt `%ProgramData%\TextVN\policy.json` MẪU trong lúc chụp
#   rồi xoá; máy đã có chính sách thật ⇒ bỏ qua ảnh này (không đụng tệp của quản trị viên).
# G8: chỉ cấu hình mặc định + câu mẫu, không có dữ liệu người dùng.
param(
    [string]$Out = (Join-Path $PSScriptRoot "..\docs\images")
)
$ErrorActionPreference = "Stop"
$root = Resolve-Path (Join-Path $PSScriptRoot "..")
Add-Type -AssemblyName System.Drawing

Push-Location $root
try {
    cargo build -j 2 -p textvn-tray
    if ($LASTEXITCODE -ne 0) { throw "build textvn-tray lỗi" }
    cargo build -j 2 -p textvn-win-tsf --example doc_snapshot
    if ($LASTEXITCODE -ne 0) { throw "build doc_snapshot lỗi" }
} finally { Pop-Location }

$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root "target" }
$tray = Join-Path $target "debug\TextVN.exe"
$feat = Join-Path $target "debug\examples\doc_snapshot.exe"
$tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("textvn-doc-images-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force $tmp, $Out | Out-Null

function Invoke-Snap([string]$exe, [string[]]$argv) {
    $p = Start-Process -FilePath $exe -ArgumentList $argv -Wait -PassThru -NoNewWindow
    return $p
}

Invoke-Snap $tray @("--ui-snapshot", "$tmp\ui") | Out-Null
Invoke-Snap $feat @("$tmp\feat") | Out-Null

$policyDir = Join-Path $env:ProgramData "TextVN"
$policy = Join-Path $policyDir "policy.json"
if (Test-Path $policy) {
    Write-Host "bỏ qua ảnh chính sách: máy đã có $policy"
} else {
    New-Item -ItemType Directory -Force $policyDir | Out-Null
    '{"policy_version":1,"locked":{"method":"telex","assist":{"mode":"off"},"style_profile":{"enabled":false},"suggest":{"emoji_inline":false}}}' |
        Set-Content -Encoding ascii $policy
    try { Invoke-Snap $tray @("--ui-snapshot", "$tmp\policy") | Out-Null }
    finally { Remove-Item $policy -Force }
}

# tệp chụp → tên trong docs/images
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
        Write-Host "THIẾU $k"; $missing++; continue
    }
    $img = [System.Drawing.Image]::FromFile($src)
    try { $img.Save((Join-Path $Out $map[$k]), [System.Drawing.Imaging.ImageFormat]::Png) }
    finally { $img.Dispose() }
    $f = Get-Item (Join-Path $Out $map[$k])
    Write-Host ("ok {0} {1} KB" -f $f.Name, [math]::Round($f.Length / 1KB))
}
Remove-Item -Recurse -Force $tmp
if ($missing -gt 0) { exit 1 }
