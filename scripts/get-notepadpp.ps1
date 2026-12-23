# SPDX-License-Identifier: GPL-3.0-or-later
# get-notepadpp.ps1 -Out <thu muc>: tai Notepad++ portable x64 (ban ghim SHA-256) cho bai go that NPP-01 tren CI.
# Chi dung de kiem thu; khong dong goi, khong phat hanh kem TextVN. In ra duong dan notepad++.exe.
param([Parameter(Mandatory = $true)][string]$Out)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$version = '8.9.9.1'
$sha256 = 'cbcefa34677e10fe6dd19802f7d6b3b9860cd6de62afeaae7680e09c51b47779'
$url = "https://github.com/notepad-plus-plus/notepad-plus-plus/releases/download/v$version/npp.$version.portable.x64.zip"
New-Item -ItemType Directory -Force -Path $Out | Out-Null
$zip = Join-Path $Out 'npp.zip'
for ($i = 1; ; $i++) {
    try { Invoke-WebRequest -Uri $url -OutFile $zip -UseBasicParsing -TimeoutSec 120; break }
    catch { if ($i -ge 4) { throw }; Write-Host "tai Notepad++ loi (lan $i): $($_.Exception.Message)"; Start-Sleep -Seconds (5 * $i) }
}
$got = (Get-FileHash -Algorithm SHA256 $zip).Hash.ToLowerInvariant()
if ($got -ne $sha256) { throw "Notepad++ $version sai SHA-256: $got" }
$dir = Join-Path $Out 'npp'
Expand-Archive -Path $zip -DestinationPath $dir -Force
Write-Output (Resolve-Path (Join-Path $dir 'notepad++.exe')).Path
