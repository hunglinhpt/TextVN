# SPDX-License-Identifier: GPL-3.0-or-later
# test-portable.ps1 -Zip <TextVN-portable-*.zip>
#
# Kich ban "giai nen ra dung luon": giai nen vao thu muc tam -> chay TextVN.exe (tu dang
# ky TSF per-user tu chinh thu muc do) -> go tieng Viet that trong Notepad -> uninstall.ps1
# -> dang ky TSF da go, cau hinh nguoi dung van con.
#
# LUU Y MOI TRUONG (B7, 2026-10-03): runner CI chay ELEVATED nen register trong buoc nay
# that ra ghi ca HKLM (RegisterProfile API thanh cong voi admin) - kich ban KHONG chung
# minh duoc typing voi dang ky THUAN per-user tren may thuong. Tren Windows 11 24H2+
# (build 26300), per-user thuan co the bi tu choi ActivateProfile - xem
# docs/specs/win-test-common-errors.md B7 + docs/user-guide.md (dung bo cai pham vi may).

param(
    [Parameter(Mandatory = $true)][string]$Zip
)
$ErrorActionPreference = 'Stop'
$clsid = '{6F2B9C31-8E47-4D2A-9C84-1D5A3E70F9B8}'
$inproc = "HKCU:\Software\Classes\CLSID\$clsid\InprocServer32"

# R2-100: danh sach ngon ngu TRUOC khi chay - go cai dat phai tra ve dung nhu cu.
$userProfile = 'HKCU:\Control Panel\International\User Profile'
$langsBefore = @((Get-ItemProperty $userProfile -ErrorAction SilentlyContinue).Languages)
Write-Host ('languages before: ' + ($langsBefore -join ', '))

$tempRoot = if ($env:RUNNER_TEMP) { $env:RUNNER_TEMP } else { $env:TEMP }
$dir = Join-Path $tempRoot ('textvn-portable-' + [guid]::NewGuid().ToString('N'))
$isArm64 = ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') -or ($Zip -match '-windows-arm64-')
$expectedBins = @('TextVN.exe', 'textvn-cli.exe', 'textvn-tsf.dll', 'textvn-tsf-x86.dll', 'install.ps1', 'uninstall.ps1', 'HUONG_DAN_SU_DUNG.txt', 'RELEASE_REPORT.json')
if ($isArm64) { $expectedBins += @('textvn-tsf-arm64.dll', 'textvn-tsf-x64.dll') }
# E184: ban x64 kem hook tuong thich cho tai khoan khong co quyen quan tri (ARM64 khong co hook).
else { $expectedBins += @('textvn-hook.exe') }
try {
Expand-Archive -Path $Zip -DestinationPath $dir
foreach ($f in $expectedBins) {
    if (-not (Test-Path (Join-Path $dir $f))) { throw "portable zip is missing $f" }
}
Write-Host "PASS zip layout ($dir)"

# R2-40: ban portable danh Ctrl + Shift o lan chay dau va ghi gia tri cu vao marker;
# uninstall.ps1 phai tra lai DUNG gia tri do. Dat Windows ve mac dinh (Ctrl+Shift = '2').
$toggle = 'HKCU:\Keyboard Layout\Toggle'
if (-not (Test-Path $toggle)) { New-Item -Path $toggle -Force | Out-Null }
Set-ItemProperty -Path $toggle -Name 'Layout Hotkey' -Value '2'
Remove-Item -LiteralPath (Join-Path $env:APPDATA 'TextVN\ctrl_shift_default_applied') -Force -ErrorAction SilentlyContinue

# Nhan dup TextVN.exe: tray tu dang ky TIP tro vao DLL trong thu muc giai nen.
Start-Process -FilePath (Join-Path $dir 'TextVN.exe') -WorkingDirectory $dir | Out-Null
$registered = $false
for ($i = 0; $i -lt 40 -and -not $registered; $i++) {
    Start-Sleep -Milliseconds 500
    $v = (Get-ItemProperty -Path $inproc -ErrorAction SilentlyContinue).'(default)'
    $registered = ($v -eq (Join-Path $dir 'textvn-tsf.dll'))
}
if (-not $registered) { throw 'TextVN.exe did not register the TSF TIP from the extracted folder' }
Write-Host 'PASS TextVN.exe registered TSF from the extracted folder'
$layout = (Get-ItemProperty -Path $toggle -ErrorAction SilentlyContinue).'Layout Hotkey'
if ($layout -ne '3') { throw "portable first run did not reserve Ctrl+Shift (Layout Hotkey='$layout')" }

# Release test-typing.ps1 owns its own tray instance; do not attach to this one.
$stopOut = & (Join-Path $dir 'TextVN.exe') --stop 2>&1 | Out-String
if ($LASTEXITCODE -ne 0) {
    # E200 audit: in ly do --stop that bai va moi tien trinh TextVN con song (duong dan, gio chay) de lan
    # sau ket luan duoc, khong doan.
    Write-Host "--- TextVN --stop output:"
    Write-Host $stopOut
    Get-CimInstance Win32_Process -Filter "Name='TextVN.exe' OR Name='textvn-hook.exe'" -ErrorAction SilentlyContinue |
        ForEach-Object { Write-Host ("pid={0} parent={1} start={2} path={3}" -f $_.ProcessId, $_.ParentProcessId, $_.CreationDate, $_.ExecutablePath) }
    throw 'TextVN tray did not stop before typing test'
}
Start-Sleep -Milliseconds 500
if (Get-Process -Name TextVN -ErrorAction SilentlyContinue) {
    throw 'TextVN tray is still running before typing test'
}

# R2-101: tray KHONG chay -> --status phai bao OFFLINE (ban sau A7 panic, exit 101).
$st = (& (Join-Path $dir 'TextVN.exe') --status 2>&1 | Out-String)
if ($st -match 'panicked' -or $st -notmatch 'OFFLINE') { throw "--status without a tray must report OFFLINE (got: $st)" }
Write-Host 'PASS --status reports OFFLINE when no tray is running (R2-101)'

# R2-109: tray phuc vu pipe theo phien VA ten cu (DLL TSF ban cu con nap trong app dang mo
# sau nang cap chi biet ten cu). R2-102: WM_QUERYENDSESSION chi la cau hoi - dang xuat co
# the bi huy - tray chi thoat o WM_ENDSESSION(TRUE).
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class TvSessionWin {
    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    public static extern IntPtr FindWindowW(string cls, string title);
    [DllImport("user32.dll")]
    public static extern IntPtr SendMessageTimeoutW(IntPtr h, uint msg, UIntPtr w, IntPtr l, uint flags, uint timeout, out UIntPtr result);
}
'@
$sessionTray = Start-Process -FilePath (Join-Path $dir 'TextVN.exe') -ArgumentList '--autostart' -WorkingDirectory $dir -PassThru
$trayUp = $false
for ($i = 0; $i -lt 30 -and -not $trayUp; $i++) {
    Start-Sleep -Milliseconds 500
    $trayUp = ((& (Join-Path $dir 'TextVN.exe') --status 2>&1 | Out-String) -match 'RUNNING')
}
if (-not $trayUp) { throw 'TextVN tray did not start for the session-end test' }
$pipes = @([System.IO.Directory]::GetFiles('\\.\pipe\') | Where-Object { $_ -like '*textvn-ipc-v1*' })
if (-not ($pipes | Where-Object { $_ -match 'textvn-ipc-v1-s\d+$' })) { throw ('session pipe not served (pipes: ' + ($pipes -join ', ') + ')') }
if (-not ($pipes | Where-Object { $_ -match 'textvn-ipc-v1$' })) { throw ('legacy pipe textvn-ipc-v1 not served (pipes: ' + ($pipes -join ', ') + ')') }
Write-Host 'PASS tray serves the session pipe and the legacy pipe name (R2-109)'
# [NullString]::Value: PowerShell doi $null thanh "" khi truyen vao tham so string cua .NET
# -> FindWindow chi tim cua so co tieu de RONG (B22).
$hwnd = [IntPtr]::Zero
for ($i = 0; $i -lt 40 -and $hwnd -eq [IntPtr]::Zero; $i++) {
    Start-Sleep -Milliseconds 250
    $hwnd = [TvSessionWin]::FindWindowW('TextVNTrayWndClass', [NullString]::Value)
}
if ($hwnd -eq [IntPtr]::Zero) { throw 'tray window TextVNTrayWndClass not found' }
$res = [UIntPtr]::Zero
[void][TvSessionWin]::SendMessageTimeoutW($hwnd, 0x0011, [UIntPtr]::Zero, [IntPtr]::Zero, 2, 3000, [ref]$res)
Start-Sleep -Milliseconds 1500
$sessionTray.Refresh()
if ($sessionTray.HasExited) { throw 'tray quit on WM_QUERYENDSESSION - a cancelled sign-out would leave the user without TextVN (R2-102)' }
if ($res.ToUInt64() -ne 1) { throw "tray must agree to WM_QUERYENDSESSION (returned $res)" }
[void][TvSessionWin]::SendMessageTimeoutW($hwnd, 0x0016, [UIntPtr]::new(1), [IntPtr]::Zero, 2, 3000, [ref]$res)
if (-not $sessionTray.WaitForExit(8000)) { throw 'tray did not exit after WM_ENDSESSION(TRUE)' }
Write-Host 'PASS tray survives WM_QUERYENDSESSION and exits on WM_ENDSESSION (R2-102)'

& (Join-Path $PSScriptRoot 'test-typing.ps1') -Dir $dir

# R2-16: ZIP khong co thu muc goc - nguoi dung "Extract here" vao Downloads thi
# thu muc chua ca file cua ho. uninstall.ps1 chi duoc xoa file TextVN biet ten.
$userFile = Join-Path $dir 'tai-lieu-cua-nguoi-dung.txt'
$userSub = Join-Path $dir 'thu-muc-rieng'
Set-Content -LiteralPath $userFile -Value 'khong duoc xoa'
New-Item -ItemType Directory -Path $userSub | Out-Null
Set-Content -LiteralPath (Join-Path $userSub 'anh.txt') -Value 'khong duoc xoa'

# R2-100: bang chung kich ban co nghia - chay xong thi ngon ngu TextVN them phai CO MAT.
$langsMid = @((Get-ItemProperty $userProfile -ErrorAction SilentlyContinue).Languages)
Write-Host ('languages after first run: ' + ($langsMid -join ', '))
if (($langsBefore -notcontains 'vi') -and ($langsMid -notcontains 'vi')) { throw 'first run did not add vi to the language list - R2-100 check would be vacuous' }

# R2-99: go khi tray DANG CHAY - uninstall.ps1 phai dung tray truoc khi xoa file.
Start-Process -FilePath (Join-Path $dir 'TextVN.exe') -ArgumentList '--autostart' -WorkingDirectory $dir | Out-Null
$trayUp = $false
for ($i = 0; $i -lt 30 -and -not $trayUp; $i++) {
    Start-Sleep -Milliseconds 500
    $trayUp = ((& (Join-Path $dir 'TextVN.exe') --status 2>&1 | Out-String) -match 'RUNNING')
}
if (-not $trayUp) { throw 'TextVN tray did not start before the uninstall-while-running test' }

# Go dang ky nhu nguoi dung (uninstall.ps1 trong zip).
& powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $dir 'uninstall.ps1')
Start-Sleep -Seconds 1
if (Test-Path -LiteralPath (Join-Path $dir 'TextVN.exe')) { throw 'uninstall.ps1 left TextVN.exe behind (tray not stopped first?)' }
if (-not (Test-Path -LiteralPath $userFile)) { throw 'uninstall.ps1 deleted a user file next to TextVN (R2-16)' }
if (-not (Test-Path -LiteralPath (Join-Path $userSub 'anh.txt'))) { throw 'uninstall.ps1 deleted a user folder next to TextVN (R2-16)' }
if (Test-Path -LiteralPath (Join-Path $dir 'textvn-cli.exe')) { throw 'uninstall.ps1 left textvn-cli.exe behind' }
if ($isArm64) {
    $runOnceKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\RunOnce'
    $runOnceVals = @()
    if (Test-Path -LiteralPath $runOnceKey) {
        $roProps = Get-ItemProperty -Path $runOnceKey -ErrorAction SilentlyContinue
        foreach ($p in $roProps.PSObject.Properties) {
            if ($p.Name -like 'TextVNCleanup*') { $runOnceVals += [string]$p.Value }
        }
    }
    foreach ($armDll in @('textvn-tsf-arm64.dll', 'textvn-tsf-x64.dll')) {
        $armPath = Join-Path $dir $armDll
        if (Test-Path -LiteralPath $armPath) {
            $scheduled = $runOnceVals | Where-Object { $_ -like "*$armPath*" }
            if (-not $scheduled) {
                throw "uninstall.ps1 left $armDll behind without scheduling RunOnce cleanup"
            }
            Write-Host "NOTE $armDll still loaded in a running host process; verified RunOnce cleanup scheduled"
        }
    }
}
Write-Host 'PASS portable uninstall keeps unrelated user files'
$layout = (Get-ItemProperty -Path $toggle -ErrorAction SilentlyContinue).'Layout Hotkey'
if ($layout -ne '2') { throw "uninstall.ps1 did not give Ctrl+Shift back (Layout Hotkey='$layout', expected '2' as before)" }
Write-Host 'PASS portable uninstall restored the Windows Ctrl+Shift hotkey to its previous value (R2-40)'
if (Get-Process -Name TextVN -ErrorAction SilentlyContinue) { throw 'tray still running after uninstall.ps1' }
if (Test-Path $inproc) { throw 'TSF CLSID still registered after uninstall.ps1' }
if (-not (Test-Path (Join-Path $env:APPDATA 'TextVN'))) { throw 'user config was not kept' }
Write-Host 'PASS portable: extract -> run -> type -> unregister'

# R2-92: nang cap tu portable <= 0.2.27 - ban cu dat Layout Hotkey=3 ma KHONG ghi marker
# (state.json co last_version cu). Ban moi phai nhan lai muc do de go cai dat van tra
# Ctrl + Shift (ban cu xoa Layout Hotkey khi go).
$stateFile = Join-Path $env:APPDATA 'TextVN\state.json'
$stateBackup = if (Test-Path -LiteralPath $stateFile) { [System.IO.File]::ReadAllText($stateFile) } else { $null }
$dir2 = Join-Path $tempRoot ('textvn-portable-up-' + [guid]::NewGuid().ToString('N'))
try {
    Expand-Archive -Path $Zip -DestinationPath $dir2
    Set-ItemProperty -Path $toggle -Name 'Layout Hotkey' -Value '3'
    Remove-Item -LiteralPath (Join-Path $env:APPDATA 'TextVN\ctrl_shift_default_applied') -Force -ErrorAction SilentlyContinue
    [System.IO.File]::WriteAllText($stateFile, '{"global_enabled":true,"apps":{},"last_version":"0.2.27"}')
    Start-Process -FilePath (Join-Path $dir2 'TextVN.exe') -ArgumentList '--autostart' -WorkingDirectory $dir2 | Out-Null
    $markerFile = Join-Path $env:APPDATA 'TextVN\ctrl_shift_default_applied'
    for ($i = 0; $i -lt 40 -and -not (Test-Path -LiteralPath $markerFile); $i++) { Start-Sleep -Milliseconds 500 }
    & (Join-Path $dir2 'TextVN.exe') --stop | Out-Null
    $markerText = (Get-Content -LiteralPath $markerFile -Raw -ErrorAction SilentlyContinue)
    if ($markerText -notmatch '(?m)^Layout Hotkey=\s*$') { throw "upgrade from 0.2.27 lost the legacy Layout Hotkey record (marker: [$markerText])" }
    & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $dir2 'uninstall.ps1')
    $layout = (Get-ItemProperty -Path $toggle -ErrorAction SilentlyContinue).'Layout Hotkey'
    if ($null -ne $layout) { throw "uninstall after upgrade from 0.2.27 did not give Ctrl+Shift back (Layout Hotkey='$layout')" }
    Write-Host 'PASS portable upgrade from 0.2.27: uninstall gives Ctrl+Shift back (R2-92)'
    # R2-100: hai lan chay/go o tren deu dang ky roi go TSF - danh sach ngon ngu phai
    # ve dung nhu luc dau (khong sot "vi" do TextVN them).
    $langsAfter = @((Get-ItemProperty $userProfile -ErrorAction SilentlyContinue).Languages)
    Write-Host ('languages after uninstall: ' + ($langsAfter -join ', '))
    if (@('vi', 'en-US' | Where-Object { ($langsBefore -contains $_) -ne ($langsAfter -contains $_) }).Count -gt 0) {
        Get-WinUserLanguageList | ForEach-Object { Write-Host ('  ' + $_.LanguageTag + ': ' + ($_.InputMethodTips -join ', ')) }
        throw ('portable uninstall did not restore the language list (before: ' + ($langsBefore -join ', ') + '; after: ' + ($langsAfter -join ', ') + ')')
    }
    Write-Host 'PASS portable uninstall restored the language list (R2-100)'
} finally {
    if ($null -ne $stateBackup) { [System.IO.File]::WriteAllText($stateFile, $stateBackup) }
    Set-ItemProperty -Path $toggle -Name 'Layout Hotkey' -Value '2'
    if (Test-Path -LiteralPath (Join-Path $dir2 'TextVN.exe')) { & (Join-Path $dir2 'TextVN.exe') --stop *> $null }
    Remove-Item -LiteralPath $dir2 -Recurse -Force -ErrorAction SilentlyContinue
}
} finally {
    $trayPath = Join-Path $dir 'TextVN.exe'
    if (Test-Path -LiteralPath $trayPath) {
        & $trayPath --stop *> $null
    }
    Start-Sleep -Milliseconds 300
    $ownedProcess = Get-Process -Name TextVN -ErrorAction SilentlyContinue |
        Where-Object { $_.Path -and $_.Path.StartsWith($dir, [System.StringComparison]::OrdinalIgnoreCase) }
    $registeredPath = (Get-ItemProperty -Path $inproc -ErrorAction SilentlyContinue).'(default)'
    $registeredHere = $registeredPath -and $registeredPath.StartsWith($dir, [System.StringComparison]::OrdinalIgnoreCase)
    $runOnceCleanup = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\RunOnce'
    if (Test-Path -LiteralPath $runOnceCleanup) {
        $roProps = Get-ItemProperty -Path $runOnceCleanup -ErrorAction SilentlyContinue
        foreach ($p in $roProps.PSObject.Properties) {
            if ($p.Name -like 'TextVNCleanup*') {
                $val = [string]$p.Value
                if (($dir -and $val -like "*$dir*") -or ($dir2 -and $val -like "*$dir2*")) {
                    Remove-ItemProperty -Path $runOnceCleanup -Name $p.Name -ErrorAction SilentlyContinue
                }
            }
        }
    }
    if ((Test-Path -LiteralPath $dir) -and -not $ownedProcess -and -not $registeredHere) {
        $resolvedTemp = [System.IO.Path]::GetFullPath($tempRoot).TrimEnd('\') + '\'
        $resolvedDir = (Resolve-Path -LiteralPath $dir).Path
        if (-not $resolvedDir.StartsWith($resolvedTemp, [System.StringComparison]::OrdinalIgnoreCase)) {
            throw "Unsafe portable test cleanup path: $resolvedDir"
        }
        # TSF da go dang ky nhung textvn-tsf.dll van nap trong tien trinh dang chay
        # (ctfmon, editor) toi khi chung thoat - dung nhu uninstall.ps1 bao nguoi
        # dung. Don tam la best-effort, khong lam fail kich ban da PASS.
        try {
            Remove-Item -LiteralPath $resolvedDir -Recurse -Force -ErrorAction Stop
            Write-Host 'PASS portable: temporary extraction cleaned'
        } catch {
            Write-Warning "Temporary extraction kept ($($_.Exception.Message)): $resolvedDir"
        }
    } elseif (Test-Path -LiteralPath $dir) {
        Write-Warning "Portable test files retained because TextVN or TSF registration still uses $dir"
    }
}
