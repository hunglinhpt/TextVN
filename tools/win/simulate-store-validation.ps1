# SPDX-License-Identifier: GPL-3.0-or-later
# simulate-store-validation.ps1 - Mo phong DUNG flow cua Microsoft Store validator:
#
#   1. Download installer tu raw URL (MOTW tu dong gan vi download tu internet)
#   2. Chay installer voi switches tu form Store (/VERYSILENT /SUPPRESSMSGBOXES /NORESTART)
#   3. Kiem tra: silent install (exit 0, khong tuong tac), ARP entry, bundleware
#
# CHAY TRONG CI: runner GHA windows-latest la MOI TRUONG SACH (khong co TextVN
# truoc do)  -  giong VM cua Microsoft validator.
#
# Diem khac biet voi harness thuong: file mang MOTW (Mark of the Web - Zone.Identifier).
# Luu y: Invoke-WebRequest cua PowerShell 5.1 KHONG gan MOTW; -Setup gan tay ZoneId=3.
# Installer duoc chay bang CreateProcess (khong ShellExecute) nen MOTW khong bat hop
# thoai cua Attachment Manager - kiem duoc chinh installer co hien UI hay khong.
#
# ASCII-only (G7/A5).
# R2-81: -Setup <file> = kiem CHINH ban vua build (CI) - file duoc chep va gan MOTW
# (Zone.Identifier ZoneId=3) nhu vua tai tu internet. Truoc day CI luon tai ban 0.2.27
# da phat hanh tu branch approved (version cung) nen khong kiem ban dang build.
# -Url van dung de kiem file da dua len approved truoc khi nop.
param(
    [string]$Setup = "",
    [string]$Url = "",
    [string]$ExpectName = "TextVN",
    [string]$ExpectPublisher = "",
    [string]$ExpectVersion = "",
    [string]$Switches = "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART"
)
$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
if (-not $ExpectVersion) {
    $line = Select-String -Path (Join-Path $repoRoot 'Cargo.toml') -Pattern '^version = "([^"]+)"' | Select-Object -First 1
    if (-not $line) { throw 'Khong doc duoc version tu Cargo.toml (dung -ExpectVersion)' }
    $ExpectVersion = $line.Matches[0].Groups[1].Value
}
if (-not $Setup -and -not $Url) {
    $Url = "https://raw.githubusercontent.com/hunglinhpt/TextVN/approved/v$ExpectVersion/TextVN-setup-$ExpectVersion-windows-x64.exe"
}

# Publisher display name THAT tren Partner Center (chu tai khoan xac nhan lan 2,
# 2026-10-04 sau B18): "Linh Bui" - ASCII thuan (lan truoc doc nham font: B U+0042
# nhin nhu beta U+03B2). Doi bang -ExpectPublisher/STORE_PUBLISHER_NAME khi can.
if (-not $ExpectPublisher) { $ExpectPublisher = 'LinhBH.CoM' }
if ($env:STORE_PUBLISHER_NAME) { $ExpectPublisher = $env:STORE_PUBLISHER_NAME }
if ($env:STORE_APP_NAME) { $ExpectName = $env:STORE_APP_NAME }

$roots = @(
    'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall',
    'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall',
    'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall'
)
function Get-ArpEntries {
    $list = @()
    foreach ($r in $roots) {
        Get-ChildItem $r -ErrorAction SilentlyContinue | ForEach-Object {
            $p = Get-ItemProperty $_.PSPath -ErrorAction SilentlyContinue
            if ($p -and $p.DisplayName) {
                $list += [pscustomobject]@{
                    Root = $r; Key = $_.PSChildName; Name = $p.DisplayName
                    Publisher = $p.Publisher; Version = $p.DisplayVersion
                    Uninstall = $p.UninstallString
                }
            }
        }
    }
    $list
}

Write-Host "==== SIMULATE MICROSOFT STORE VALIDATION ===="
if ($Setup) { Write-Host "Setup: $Setup (local build, MOTW gan tay)" } else { Write-Host "URL: $Url" }
Write-Host "Switches: $Switches"
Write-Host "Expect: name~'$ExpectName' publisher='$ExpectPublisher' version='$ExpectVersion'"
Write-Host ""

# ---- B0: Download (MOTW tu dong gan) ----
$rt = $env:RUNNER_TEMP
if (-not $rt) { $rt = $env:TEMP }
$tempDir = Join-Path $rt ('store-sim-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $tempDir -Force | Out-Null
$setupFile = Join-Path $tempDir 'TextVN-setup.exe'
if ($Setup) {
    Write-Host "[B0] Copying local installer + applying MOTW (ZoneId=3, Internet)..."
    Copy-Item -LiteralPath $Setup -Destination $setupFile
    Set-Content -LiteralPath $setupFile -Stream Zone.Identifier -Value "[ZoneTransfer]`r`nZoneId=3`r`nHostUrl=https://github.com/hunglinhpt/TextVN/releases/"
} else {
    Write-Host "[B0] Downloading installer (MOTW will be applied automatically)..."
    Invoke-WebRequest -Uri $Url -OutFile $setupFile -UseBasicParsing
}
$fileSize = (Get-Item $setupFile).Length
if ($fileSize -lt 100000) { throw "Downloaded file too small: $fileSize bytes" }
Write-Host "  Downloaded: $fileSize bytes"

# Kiem tra MOTW
$zone = Get-Content $setupFile -Stream Zone.Identifier -ErrorAction SilentlyContinue
if ($zone) { Write-Host "  MOTW: present (Zone.Identifier found)" }
else { Write-Host "  MOTW: not found (file may be trusted)" }

$before = Get-ArpEntries
Write-Host ("  ARP before: {0} entries total" -f $before.Count)

# ---- B1: Silent install ----
# CreateProcess (UseShellExecute=false) nhu harness cai im lang - KHONG qua ShellExecute:
# file chua ky mang MOTW mo bang ShellExecute (Start-Process) bat hop thoai "Open File -
# Security Warning" cua Attachment Manager, trong phien khong tuong tac no treo mai (CI
# 2026-10-09 bi huy sau 60 phut). Gioi han thoi gian: qua han = co UI chan -> FAIL ngay,
# khong de treo ca job.
Write-Host "[B1] Running silent install (no elevation, no interaction)..."
$sw = [System.Diagnostics.Stopwatch]::StartNew()
$psi = New-Object System.Diagnostics.ProcessStartInfo
$psi.FileName = $setupFile
$psi.Arguments = $Switches
$psi.UseShellExecute = $false
$p = [System.Diagnostics.Process]::Start($psi)
if (-not $p.WaitForExit(300000)) {
    try { $p.Kill() } catch { }
    throw "FAIL B1: Silent install chua xong sau 300s - co UI chan (hop thoai bao mat/thong bao)"
}
$sw.Stop()
Write-Host ("  Exit code: {0}" -f $p.ExitCode)
Write-Host ("  Duration: {0:N1}s" -f $sw.Elapsed.TotalSeconds)
if ($p.ExitCode -ne 0) {
    throw "FAIL B1: Silent install exit code $($p.ExitCode) (expected 0)"
}
if ($sw.Elapsed.TotalSeconds -gt 120) {
    throw "FAIL B1: Silent install took too long ($([int]$sw.Elapsed.TotalSeconds)s) - possible UI blocking"
}
Write-Host "PASS B1: Silent install completed without interaction"

# ---- B2: Entry in add/remove programs ----
Write-Host "[B2] Checking Add/Remove Programs entry..."
$after = Get-ArpEntries
$newEntries = @($after | Where-Object {
    $k = $_
    -not ($before | Where-Object { $_.Root -eq $k.Root -and $_.Key -eq $k.Key })
})
Write-Host ("  New entries after install: {0}" -f $newEntries.Count)
$newEntries | ForEach-Object { Write-Host ("    - Root={0} Key={1}" -f $_.Root, $_.Key) ; Write-Host ("      Name='{0}' Publisher='{1}' Version='{2}'" -f $_.Name, $_.Publisher, $_.Version) }

$textvn = @($newEntries | Where-Object { $_.Name -like "*$ExpectName*" })
if ($textvn.Count -eq 0) {
    # Th?m chi ti?t ?? debug
    Write-Host "  DETAIL: khong tim thay entry moi chua '$ExpectName'"
    Write-Host "  Toan bo ARP sau cai dat:"
    $after | ForEach-Object { Write-Host ("    {0}: {1} / {2}" -f $_.Root, $_.Name, $_.Publisher) }
    throw "FAIL B2: Khong tim thay entry Add/Remove cho '$ExpectName'"
}
if ($textvn.Count -gt 1) { throw "FAIL B2: Nhieu entry ($($textvn.Count)) chua '$ExpectName'" }
$e = $textvn[0]
if ($e.Publisher -ne $ExpectPublisher) {
    throw "FAIL B2: Publisher '$($e.Publisher)' != '$ExpectPublisher'"
}
if ($e.Version -notlike "*$ExpectVersion*") {
    Write-Host ("  WARNING: Version '{0}' khong chua '{1}'" -f $e.Version, $ExpectVersion)
}
Write-Host "PASS B2: ARP entry Name='$($e.Name)' Publisher='$($e.Publisher)' Version='$($e.Version)' Root=$($e.Root)"

# ---- B3: Bundleware ----
Write-Host "[B3] Checking for bundleware..."
if ($newEntries.Count -gt 1) {
    Write-Host "FAIL B3: $($newEntries.Count) entries moi (bundleware detected):"
    $newEntries | ForEach-Object { Write-Host ("  - {0} / {1}" -f $_.Name, $_.Publisher) }
    throw "Bundleware detected"
}
Write-Host "PASS B3: Chi 1 entry moi (khong bundleware)"

# ---- B4: Silent uninstall (bonus) ----
Write-Host "[B4] Silent uninstall..."
# E245: truoc day Get-ArpEntries khong doc UninstallString nen buoc nay bi bo qua ma van bao dat.
if (-not $e.Uninstall) { throw "FAIL B4: entry khong co UninstallString" }
if ($e.Uninstall) {
    $uninstCmd = $e.Uninstall -replace '^"', '' -replace '"$', ''
    $upsi = New-Object System.Diagnostics.ProcessStartInfo
    $upsi.FileName = $uninstCmd
    $upsi.Arguments = '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART'
    $upsi.UseShellExecute = $false
    $up = [System.Diagnostics.Process]::Start($upsi)
    if (-not $up.WaitForExit(300000)) {
        try { $up.Kill() } catch { }
        throw "FAIL B4: Silent uninstall chua xong sau 300s - co UI chan"
    }
    Write-Host ("  Uninstall exit: {0}" -f $up.ExitCode)
    # Uninstaller Inno copy chinh no ra %TEMP% roi tra ve NGAY - phai CHO entry
    # bien mat (toi da 20s) truoc khi ket luan; neu khong, buoc sau (vi du bang
    # chung machine-install) thay entry con sot va bao "may ban" gia (su co CI
    # 37198221652: buoc Machine-install variant abort vi entry con lai).
    $left = $null
    for ($i = 0; $i -lt 40; $i++) {
        Start-Sleep -Milliseconds 500
        $left = Get-ArpEntries | Where-Object { $_.Key -eq $e.Key }
        if (-not $left) { break }
    }
    if ($left) { throw "FAIL B4: ARP entry van con sau uninstall" }
    Write-Host "PASS B4: Uninstall sach (entry bien mat)"
}

# Cleanup
Remove-Item $tempDir -Recurse -Force -ErrorAction SilentlyContinue
Write-Host ""
Write-Host "==== KET QUA: TOAN BO VALIDATION PASS ===="
Write-Host "Package dat du 3 tieu chi cua Microsoft Store validator."
