# SPDX-License-Identifier: GPL-3.0-or-later
# test-installer.ps1 -Setup <TextVN-setup-*.exe>
#
# Hai kich ban cai dat:
#   (1) PER-USER (mac dinh cua nguoi dung, khong /ALLUSERS): dang ky TSF per-user
#       phai THANH CONG khong can admin (bug "phai chay bang admin" 2026-10-01).
#   (2) /ALLUSERS: machine profile + user activation -> kiem tra file, TSF, Run key
#       -> go tieng Viet that trong Notepad -> go cai dat im lang -> khong con file/dang ky,
#       cau hinh nguoi dung van con.

param(
    [Parameter(Mandatory = $true)][string]$Setup
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'lib-dll-swap.ps1')
$clsid = '{6F2B9C31-8E47-4D2A-9C84-1D5A3E70F9B8}'
$inproc = "HKLM:\Software\Classes\CLSID\$clsid\InprocServer32"
$userInproc = "HKCU:\Software\Classes\CLSID\$clsid\InprocServer32"
$app = Join-Path $env:ProgramFiles 'TextVN'
$log = Join-Path $env:TEMP 'textvn-setup.log'
$isArm64 = ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') -or ($Setup -match '-windows-arm64')
$expectedBins = @('TextVN.exe', 'textvn-cli.exe', 'textvn-tsf.dll', 'textvn-tsf-x86.dll', 'unins000.exe')
if ($isArm64) { $expectedBins += @('textvn-tsf-arm64.dll', 'textvn-tsf-x64.dll') }

# Phim tat doi bo cuc cua Windows ve mac dinh (Ctrl+Shift) de kiem tac vu "Danh Ctrl + Shift".
$toggle = 'HKCU:\Keyboard Layout\Toggle'
if (-not (Test-Path $toggle)) { New-Item -Path $toggle -Force | Out-Null }
Set-ItemProperty -Path $toggle -Name 'Layout Hotkey' -Value '2'

# R2-100: danh sach ngon ngu cua user TRUOC khi cai - go cai dat phai tra ve dung nhu cu
# (cai TextVN tren may chi co tieng Anh tu them "vi"; go xong khong duoc con sot).
$userProfile = 'HKCU:\Control Panel\International\User Profile'
$langsBefore = @((Get-ItemProperty $userProfile -ErrorAction SilentlyContinue).Languages)
Write-Host ('languages before install: ' + ($langsBefore -join ', '))

# E262 (#533): ban phim tieng Viet co (042A:0000042A) Windows tu gan roi de sot: Preload co KLID ao
# dNNN042a ma Substitutes tro ve 0000042a. Con sot thi TextVN vi-VN go hang so ra ky tu 042A.
function Get-StaleVnPreload {
    $pre = Get-Item -LiteralPath 'HKCU:\Keyboard Layout\Preload' -ErrorAction SilentlyContinue
    $sub = Get-Item -LiteralPath 'HKCU:\Keyboard Layout\Substitutes' -ErrorAction SilentlyContinue
    if (-not $pre -or -not $sub) { return @() }
    return @($pre.GetValueNames() | ForEach-Object { [string]$pre.GetValue($_) } |
        Where-Object { $_ -match '^d[0-9a-f]{3}042a$' -and [string]$sub.GetValue($_) -eq '0000042a' })
}
function Write-KeyboardState([string]$Stage) {
    Write-Host "--- E262 STATE ($Stage) ---"
    foreach ($k in @('HKCU:\Keyboard Layout\Preload', 'HKCU:\Keyboard Layout\Substitutes',
            'HKCU:\Control Panel\International\User Profile\vi')) {
        $item = Get-Item -LiteralPath $k -ErrorAction SilentlyContinue
        if (-not $item) { Write-Host "  $k : (missing)"; continue }
        Write-Host ("  $k :: " + (($item.GetValueNames() | ForEach-Object { '{0}={1}' -f $_, $item.GetValue($_) }) -join '; '))
    }
}
Write-KeyboardState 'before-install'

function Show-RegisterLogTail {
    # Exit 10 = textvn-cli register that bai (GetCustomSetupExitCode); setup chay
    # CLI an console nen ly do chi nam trong register.log.
    $regLog = Join-Path $env:LOCALAPPDATA 'TextVN\logs\register.log'
    if (Test-Path $regLog) {
        Write-Host '--- register.log ---'
        Get-Content $regLog -ErrorAction SilentlyContinue | Select-Object -Last 60
    }
}

# ---- Kich ban (1): PER-USER - khong /ALLUSERS, khong elevation ----
# /CURRENTUSER + /DIR. Runner GHA chay elevated va Inno co the mac dinh admin
# mode bat chap /CURRENTUSER ({autopf} ve Program Files a refusal + exit 10):
# phat hien qua dong Log "refused elevated TSF registration" thi SKIP co kiem
# soat a duong per-user that su da duoc portable scenario phu (TextVN.exe tu
# dang ky user scope); may non-admin thi {autopf}={userpf} khop va nhanh per-user
# cua .iss duoc test that.
$userApp = Join-Path $env:LOCALAPPDATA 'Programs\TextVN'
$p = Start-Process -FilePath $Setup -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/CURRENTUSER', "/DIR=$userApp", "/LOG=$log") -Wait -PassThru
$setupLog = (Get-Content $log -ErrorAction SilentlyContinue | Out-String)
if ($p.ExitCode -eq 10 -and $setupLog -match 'refused elevated TSF registration outside Program Files') {
    Write-Host 'NOTE runner elevated: Inno admin mode despite /CURRENTUSER - per-user installer path skipped here (portable scenario covers user-scope registration)'
    $pu = Start-Process -FilePath (Join-Path $userApp 'unins000.exe') -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART') -Wait -PassThru
    for ($i = 0; $i -lt 60 -and (Test-Path (Join-Path $userApp 'TextVN.exe')); $i++) { Start-Sleep -Milliseconds 500 }
    if (Test-Path $userInproc) { throw 'skipped per-user probe left HKCU registration behind' }
} elseif ($p.ExitCode -ne 0) {
    Get-Content $log -ErrorAction SilentlyContinue | Select-Object -Last 40
    Show-RegisterLogTail
    throw "per-user setup exit $($p.ExitCode)"
} else {
    foreach ($f in $expectedBins) {
        if (-not (Test-Path (Join-Path $userApp $f))) { throw "per-user installed file missing: $f" }
    }
    # 0.2.19: silent install = pure file copy (khong dang ky TSF trong installer
    # de tranh tre API TSF trong sandbox validator). Mo TextVN mot lan -> tu
    # dang ky - dung luong that cua nguoi dung sau khi cai tu Store.
    Start-Process -FilePath (Join-Path $userApp 'TextVN.exe') -WorkingDirectory $userApp | Out-Null
    $selfReg = $false
    for ($i = 0; $i -lt 40 -and -not $selfReg; $i++) {
        Start-Sleep -Milliseconds 500
        $v = (Get-ItemProperty -Path $userInproc -ErrorAction SilentlyContinue).'(default)'
        $selfReg = ($v -eq (Join-Path $userApp 'textvn-tsf.dll'))
    }
    if (-not $selfReg) { throw 'TextVN.exe first run did not self-register TSF per-user' }
    Write-Host 'PASS TextVN.exe first run self-registered TSF per-user'
    Stop-Process -Name TextVN -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 500
    $v = (Get-ItemProperty -Path $userInproc -ErrorAction SilentlyContinue).'(default)'
    if ($v -ne (Join-Path $userApp 'textvn-tsf.dll')) { throw "per-user TSF CLSID not registered to installed DLL (got '$v')" }
    if (Test-Path $inproc) { throw 'per-user install must not write machine HKLM COM registration' }
    & (Join-Path $userApp 'textvn-cli.exe') register status | Out-Host
    if ($LASTEXITCODE -ne 0) { throw 'per-user TSF registration is not usable without admin' }
    $pu = Start-Process -FilePath (Join-Path $userApp 'unins000.exe') -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART') -Wait -PassThru
    for ($i = 0; $i -lt 60 -and (Test-Path (Join-Path $userApp 'TextVN.exe')); $i++) { Start-Sleep -Milliseconds 500 }
    if (Test-Path (Join-Path $userApp 'TextVN.exe')) { throw 'per-user TextVN.exe still present after uninstall' }
    if (Test-Path $userInproc) { throw 'per-user COM registration left behind after uninstall' }
    Write-KeyboardState 'after-per-user-uninstall'
    Write-Host 'PASS silent per-user install + TSF registration WITHOUT admin (files, TSF, uninstall)'
}

# ---- Kich ban (2): /ALLUSERS - machine + user activation ----
# R2-124: ban PER-USER con sot (bat that 2026-10-25: per-user 0.2.33 + may 0.2.45
# cung ton tai, muc Run HKCU tro exe cu). Gia lap ban per-user bang muc ARP HKCU
# cua chinh AppId (uninstaller gia = whoami.exe: thoat ngay, khong xoa gi) + muc
# Run HKCU tro vao thu muc do -> bo cai may phai PHAT HIEN, chay uninstaller cua
# no va don muc Run cu. Runner elevated khong tao duoc ban per-user Inno that
# (xem kich ban 1) nen day la cach kiem duong phat hien tren CI.
$arpUser = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\{9C5E4A7D-092E-4D23-9F93-87B75F3FA7B3}_is1'
$runUser = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$fakeUserApp = Join-Path $env:TEMP 'TextVN-fake-peruser'
New-Item -ItemType Directory -Force -Path $fakeUserApp | Out-Null
New-Item -Path $arpUser -Force | Out-Null
Set-ItemProperty -Path $arpUser -Name 'UninstallString' -Value ('"' + (Join-Path $env:SystemRoot 'System32\whoami.exe') + '"')
Set-ItemProperty -Path $arpUser -Name 'InstallLocation' -Value ($fakeUserApp + '\')
$prevRunUser = (Get-ItemProperty -Path $runUser -ErrorAction SilentlyContinue).TextVN
Set-ItemProperty -Path $runUser -Name 'TextVN' -Value ('"' + (Join-Path $fakeUserApp 'TextVN.exe') + '" --autostart')

# E262: dung lai trang thai sot do duoc tren CI (Preload d001042a -> 0000042a) de kich ban luon kiem
# duoc viec don, khong phu thuoc thoi diem Windows tu gan ban phim.
if ((Get-StaleVnPreload).Count -eq 0) {
    $preKey = 'HKCU:\Keyboard Layout\Preload'
    $subKey = 'HKCU:\Keyboard Layout\Substitutes'
    if (-not (Test-Path $subKey)) { New-Item -Path $subKey -Force | Out-Null }
    $nextIndex = 1 + (@((Get-Item -LiteralPath $preKey).GetValueNames()) | ForEach-Object { [int]$_ } | Measure-Object -Maximum).Maximum
    Set-ItemProperty -Path $subKey -Name 'd001042a' -Value '0000042a'
    Set-ItemProperty -Path $preKey -Name ([string]$nextIndex) -Value 'd001042a'
}
if ((Get-StaleVnPreload).Count -eq 0) { throw 'E262: stale Vietnamese keyboard was not staged - the cleanup check would be vacuous' }
Write-KeyboardState 'before-machine-install'

$p = Start-Process -FilePath $Setup -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/ALLUSERS', "/LOG=$log") -Wait -PassThru
$setupLog = (Get-Content $log -ErrorAction SilentlyContinue | Out-String)
Remove-Item -Path $arpUser -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item -Path $fakeUserApp -Recurse -Force -ErrorAction SilentlyContinue
$staleRun = (Get-ItemProperty -Path $runUser -ErrorAction SilentlyContinue).TextVN
if ($prevRunUser) { Set-ItemProperty -Path $runUser -Name 'TextVN' -Value $prevRunUser }
if ($p.ExitCode -ne 0) {
    Get-Content $log -ErrorAction SilentlyContinue | Select-Object -Last 40
    Show-RegisterLogTail
    throw "setup exit $($p.ExitCode)"
}
if ($setupLog -notmatch 'R2-124: per-user TextVN found') { throw 'R2-124: machine install did not detect the per-user install (same AppId, HKCU ARP)' }
if ($staleRun -and $staleRun -like "*TextVN-fake-peruser*") { throw "R2-124: stale HKCU Run entry of the per-user install left behind ('$staleRun')" }
Write-Host 'PASS R2-124 machine install detects + removes the per-user install (uninstaller run, stale HKCU Run cleaned)'
foreach ($f in $expectedBins) {
    if (-not (Test-Path (Join-Path $app $f))) { throw "installed file missing: $f" }
}
# E225: gia lap may vua go ban CU roi cai lai: state.json con (khong phai lan dau), khong co marker.
$stateFile = Join-Path $env:APPDATA 'TextVN\state.json'
New-Item -ItemType Directory -Force -Path (Split-Path $stateFile) | Out-Null
[IO.File]::WriteAllText($stateFile, '{"global_enabled":true,"apps":{},"last_version":"0.2.118","assist_enabled":true,"assist_default_on":true}')
if (Test-Path 'HKCU:\Software\Microsoft\CTF\TIP\{6F2B9C31-8E47-4D2A-9C84-1D5A3E70F9B8}') { throw 'E225: account already has TIP keys - the reinstall check would be vacuous' }
# E225: cai im lang ca may phai dang ky HKLM NGAY, truoc khi TextVN.exe chay lan nao (Windows 11
# moi tu choi TIP chi dang ky per-user; tai khoan thuong khong tu nang quyen duoc).
$machineDll = (Get-ItemProperty -Path 'HKLM:\SOFTWARE\Classes\CLSID\{6F2B9C31-8E47-4D2A-9C84-1D5A3E70F9B8}\InprocServer32' -ErrorAction SilentlyContinue).'(default)'
if ($machineDll -ne (Join-Path $app 'textvn-tsf.dll')) {
    Show-RegisterLogTail
    throw "E225: silent machine install did not register the machine TSF COM server (got '$machineDll')"
}
foreach ($lang in '0x0000042a', '0x00000409') {
    $prof = "HKLM:\SOFTWARE\Microsoft\CTF\TIP\{6F2B9C31-8E47-4D2A-9C84-1D5A3E70F9B8}\LanguageProfile\$lang"
    if (-not (Test-Path $prof)) { throw "E225: silent machine install did not register the TSF profile $lang" }
}
Write-Host 'PASS E225 silent machine install registered TSF for the whole machine (COM + VI/EN profiles)'
# 0.2.19: TextVN.exe first run tu dang ky TSF cho tai khoan (HKCU COM -> DLL trong Program Files).
Start-Process -FilePath (Join-Path $app 'TextVN.exe') -WorkingDirectory $app | Out-Null
# E225: HKLM da dung DLL nen ban user co the khong ghi HKCU COM; dieu phai co la danh sach ban phim
# cua tai khoan nay co TextVN. HKCU COM neu co van phai tro dung DLL da cai (che HKLM).
$viTip = '042A:{6F2B9C31-8E47-4D2A-9C84-1D5A3E70F9B8}{C4A91F52-77B3-4E19-8A6D-2F8C0B6E5A13}'
$selfReg = $false
for ($i = 0; $i -lt 40 -and -not $selfReg; $i++) {
    Start-Sleep -Milliseconds 500
    $vi = Get-Item -LiteralPath 'HKCU:\Control Panel\International\User Profile\vi' -ErrorAction SilentlyContinue
    $selfReg = [bool]($vi -and ($vi.GetValueNames() -contains $viTip))
}
if (-not $selfReg) { Show-RegisterLogTail; throw 'TextVN.exe did not add TextVN to the keyboard list of this account' }
if (Test-Path -LiteralPath (Join-Path $env:APPDATA 'TextVN\reinstall_pending')) { Start-Sleep -Seconds 3 }
if (Test-Path -LiteralPath (Join-Path $env:APPDATA 'TextVN\reinstall_pending')) { throw 'E225: reinstall marker still present after registration' }
Write-Host 'PASS TextVN.exe first run self-registered TSF per-user (from machine install)'
for ($i = 0; $i -lt 20 -and (Get-StaleVnPreload).Count -gt 0; $i++) { Start-Sleep -Milliseconds 500 }
Write-KeyboardState 'after-machine-first-run'
if ((Get-StaleVnPreload).Count -gt 0) { Show-RegisterLogTail; throw 'E262: registration left the stale Windows Vietnamese keyboard in Preload' }
Write-Host 'PASS E262 registration removed the stale Windows Vietnamese keyboard (Preload/Substitutes)'
Stop-Process -Name TextVN -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 500
$v = (Get-ItemProperty -Path $userInproc -ErrorAction SilentlyContinue).'(default)'
if (-not $v) { $v = $machineDll }
if ($v -ne (Join-Path $app 'textvn-tsf.dll')) { throw "TSF CLSID not registered to installed DLL (got '$v')" }
$run = (Get-ItemProperty -Path 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Run' -ErrorAction SilentlyContinue).TextVN
if (-not $run -or $run -notlike '*TextVN.exe*--autostart*') { throw "autostart Run key missing (got '$run')" }
$layout = (Get-ItemProperty -Path $toggle -ErrorAction SilentlyContinue).'Layout Hotkey'
if ($layout -eq '2') { throw 'installer did not free Ctrl+Shift from the Windows layout hotkey' }
& (Join-Path $app 'textvn-cli.exe') register status | Out-Host
if ($LASTEXITCODE -ne 0) { throw 'TSF profile is not enabled for the installing user' }
$wowInproc = (Get-ItemProperty 'Registry::HKEY_CLASSES_ROOT\WOW6432Node\CLSID\{6F2B9C31-8E47-4D2A-9C84-1D5A3E70F9B8}\InprocServer32' -ErrorAction SilentlyContinue).'(default)'
if (-not $wowInproc -or $wowInproc -notlike '*textvn-tsf-x86.dll') { throw "WOW6432Node COM (32-bit view) missing or not pointing at x86 DLL (got '$wowInproc')" }
Write-Host 'PASS WOW6432Node COM registered to textvn-tsf-x86.dll (Zalo/Office 32-bit)'
Write-Host 'PASS silent machine install + user TSF activation (files, TSF, autostart, Ctrl+Shift for TextVN)'

# ARM-W5b: TIP DA CAI nap DUNG kien truc trong tien trinh that (CoCreateInstance qua InprocServer32
# cua bo cai) - khong can route input (E89). Chi job ARM64 dat TEXTVN_TIP_PROBES = "exe,dll;exe,dll".
if ($env:TEXTVN_TIP_PROBES) {
    $probes = @($env:TEXTVN_TIP_PROBES -split ';' | Where-Object { $_ })
    foreach ($pair in $probes) {
        $exe, $dll = $pair -split ',', 2
        & $exe $dll
        if ($LASTEXITCODE -ne 0) { throw "ARM-W5b: $exe khong nap dung $dll (exit $LASTEXITCODE)" }
    }
    Write-Host "PASS ARM-W5b TIP nap dung kien truc trong $($probes.Count) tien trinh (CoCreateInstance qua registry that)"
    # E93: dot bien BAT BUOC mac dinh (chi tat tuong minh bang TEXTVN_TIP_PROBE_MUTATION=0) - truoc day
    # cmd 'echo X=1>>file' ghi X rong (1>> = chuyen huong handle 1) nen dot bien bi bo qua im lang.
    if ($env:TEXTVN_TIP_PROBE_MUTATION -ne '0') {
        # Dot bien: forwarder ARM64X bi thay bang DLL ARM64 thuong => tien trinh x64 KHONG duoc nap TIP.
        $x64 = $probes | Where-Object { $_ -like '*,textvn-tsf-x64.dll' } | Select-Object -First 1
        if (-not $x64) { throw 'ARM-W5b mutation: thieu probe x64' }
        $exe, $dll = $x64 -split ',', 2
        $fwd = Join-Path $app 'textvn-tsf.dll'
        $bakName = 'textvn-tsf.dll.w5b-bak'
        Rename-Item -LiteralPath $fwd -NewName $bakName
        try {
            Copy-Item -LiteralPath (Join-Path $app 'textvn-tsf-arm64.dll') -Destination $fwd
            & $exe $dll
            $mut = $LASTEXITCODE
        } finally {
            # E199: tien trinh ARM64 dang chay co the da nap ban dot bien => khong xoa duoc, phai doi di.
            $movedMut = Restore-SwappedDll -Path $fwd -BackupName $bakName
            if ($movedMut) { Write-Host "INFO E199 ban dot bien dang bi nap, da doi sang $movedMut" }
        }
        if ($mut -eq 0) { throw 'ARM-W5b mutation: x64 van nap TIP khi forwarder bi thay bang DLL ARM64 - probe vo gia tri' }
        Write-Host "PASS ARM-W5b dot bien: thay forwarder bang DLL ARM64 => probe x64 do (exit $mut)"
        & $exe $dll
        if ($LASTEXITCODE -ne 0) { throw 'ARM-W5b: khoi phuc forwarder that bai (probe x64 khong con nap duoc)' }
    }
}

& (Join-Path $PSScriptRoot 'test-typing.ps1') -Dir $app

# R2-100: bang chung kich ban co nghia - cai xong thi ngon ngu TextVN them phai CO MAT.
$langsMid = @((Get-ItemProperty $userProfile -ErrorAction SilentlyContinue).Languages)
Write-Host ('languages after install: ' + ($langsMid -join ', '))
if (($langsBefore -notcontains 'vi') -and ($langsMid -notcontains 'vi')) { throw 'install did not add vi to the language list - R2-100 check would be vacuous' }

# R2-105: nang cap tai cho khi tray cua BAN TEXTVN KHAC (vd. portable) dang chay - bo cai chi
# duoc dung tray chay tu {app} (R2-93) hoac tray cua ban dang la bo go (UPG-04). Tray "khac" chay tu ban sao trong thu muc tam,
# TEXTVN_SKIP_TSF_REGISTRATION=1 de khong dong vao dang ky TSF (R2-91); bien moi truong
# go ngay sau khi khoi dong de bo cai va tien trinh con khong ke thua.
function Wait-TrayRunning([string]$Exe) {
    for ($i = 0; $i -lt 30; $i++) {
        Start-Sleep -Milliseconds 500
        if ((& $Exe --status 2>&1 | Out-String) -match 'RUNNING') { return $true }
    }
    return $false
}
$otherDir = Join-Path $env:TEMP ('textvn-other-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $otherDir | Out-Null
Copy-Item -LiteralPath (Join-Path $app 'TextVN.exe') -Destination $otherDir
$otherExe = Join-Path $otherDir 'TextVN.exe'
$env:TEXTVN_SKIP_TSF_REGISTRATION = '1'
$other = Start-Process -FilePath $otherExe -ArgumentList '--autostart' -WorkingDirectory $otherDir -PassThru
Remove-Item Env:TEXTVN_SKIP_TSF_REGISTRATION
try {
    if (-not (Wait-TrayRunning $otherExe)) { throw 'tray from another location did not start' }
    $p = Start-Process -FilePath $Setup -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/ALLUSERS', "/LOG=$log") -Wait -PassThru
    if ($p.ExitCode -ne 0) {
        Get-Content $log -ErrorAction SilentlyContinue | Select-Object -Last 40
        throw "upgrade setup exit $($p.ExitCode) (another location's tray running)"
    }
    $other.Refresh()
    if ($other.HasExited) { throw 'upgrade stopped the tray of ANOTHER TextVN location (R2-105 / R2-93)' }
    Write-Host 'PASS upgrade left the tray of another TextVN location running (R2-105)'
} finally {
    & $otherExe --stop *> $null
    [void]$other.WaitForExit(8000)
    Remove-Item -LiteralPath $otherDir -Recurse -Force -ErrorAction SilentlyContinue
}

# UPG-04 (E244): ban giai nen DANG LA BO GO cua tai khoan (muc Run HKCU tro vao no) thi bo cai
# moi phai thay: dung khay cua no, bo muc Run, KHONG xoa thu muc va cau hinh. Kem ban per-user cua
# tai khoan goc: bo go gia lan goi dau khong lam gi (nhu khi HKCU cua Setup la cua admin khac nen
# HandleOtherScopeInstall khong go duoc), lan sau moi xoa khoa ARP -> phai do UPG-04 go.
$portDir = Join-Path $env:TEMP ('textvn-port-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $portDir | Out-Null
Copy-Item -LiteralPath (Join-Path $app 'TextVN.exe') -Destination $portDir
$portExe = Join-Path $portDir 'TextVN.exe'
$fakeUnins = Join-Path $portDir 'unins000.exe'
Add-Type -OutputAssembly $fakeUnins -OutputType ConsoleApplication -TypeDefinition @'
public static class FakeUninstaller {
    public static void Main() {
        string mark = System.Reflection.Assembly.GetExecutingAssembly().Location + ".called";
        if (!System.IO.File.Exists(mark)) { System.IO.File.WriteAllText(mark, "1"); return; }
        Microsoft.Win32.Registry.CurrentUser.DeleteSubKeyTree(
            @"Software\Microsoft\Windows\CurrentVersion\Uninstall\{9C5E4A7D-092E-4D23-9F93-87B75F3FA7B3}_is1", false);
    }
}
'@
$keepFile = Join-Path $env:APPDATA 'TextVN\zz-upg04-keep.txt'
Set-Content -LiteralPath $keepFile -Value 'giu' -Encoding ascii
$prevRunUser = (Get-ItemProperty -Path $runUser -ErrorAction SilentlyContinue).TextVN
$env:TEXTVN_SKIP_TSF_REGISTRATION = '1'
$port = Start-Process -FilePath $portExe -ArgumentList '--autostart' -WorkingDirectory $portDir -PassThru
Remove-Item Env:TEXTVN_SKIP_TSF_REGISTRATION
try {
    if (-not (Wait-TrayRunning $portExe)) { throw 'UPG-04: portable tray did not start' }
    Set-ItemProperty -Path $runUser -Name 'TextVN' -Value ('"' + $portExe + '" --autostart')
    New-Item -Path $arpUser -Force | Out-Null
    Set-ItemProperty -Path $arpUser -Name 'UninstallString' -Value ('"' + $fakeUnins + '"')
    $p = Start-Process -FilePath $Setup -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/ALLUSERS', "/LOG=$log") -Wait -PassThru
    $setupLog = (Get-Content $log -ErrorAction SilentlyContinue | Out-String)
    if ($p.ExitCode -ne 0) { throw "UPG-04: setup exit $($p.ExitCode) over a portable copy in use" }
    if ($setupLog -notmatch 'UPG-04: old copy scan result=17 ') {
        ($setupLog -split "`n") | Where-Object { $_ -match 'UPG-04|R2-124' } | Out-Host
        throw 'UPG-04: expected result=17 (per-user removed + portable replaced)'
    }
    $port.Refresh()
    if (-not $port.HasExited) { throw 'UPG-04: portable tray in use was not stopped' }
    if (Test-Path $arpUser) { throw 'UPG-04: per-user install of the original account still present' }
    $run = (Get-ItemProperty -Path $runUser -ErrorAction SilentlyContinue).TextVN
    if ($run) { throw "UPG-04: Run entry of the portable copy still present ('$run')" }
    if (-not (Test-Path -LiteralPath $portExe)) { throw 'UPG-04: setup deleted the extracted folder of the user' }
    if (-not (Test-Path -LiteralPath $keepFile)) { throw 'UPG-04: setup removed user data in %APPDATA%\TextVN' }
    Write-Host 'PASS UPG-04 new setup replaced the portable copy in use and the per-user install (folder + user data kept)'
} finally {
    if (-not $port.HasExited) { & $portExe --stop *> $null; [void]$port.WaitForExit(8000) }
    Remove-Item -Path $arpUser -Recurse -Force -ErrorAction SilentlyContinue
    if ($prevRunUser) { Set-ItemProperty -Path $runUser -Name 'TextVN' -Value $prevRunUser }
    Remove-Item -LiteralPath $portDir -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $keepFile -Force -ErrorAction SilentlyContinue
}
# Bien: khong con ban cu nao thi UPG-04 khong duoc bao da go gi (kiem o lan nang cap ngay duoi).

# A3 + R2-105: nang cap tai cho khi tray CUA {app} dang chay (autostart - ca nang cap pho
# bien nhat): PrepareToInstall phai dung tray truoc khi chep file, khong thi file bi khoa.
$own = Start-Process -FilePath (Join-Path $app 'TextVN.exe') -ArgumentList '--autostart' -WorkingDirectory $app -PassThru
if (-not (Wait-TrayRunning (Join-Path $app 'TextVN.exe'))) { throw 'installed tray did not start before the upgrade-over-running-tray test' }
# R2-130: nang cap tai cho phai DON SACH phan cua ban cu - gia lap file ban cu da bo
# (data doi ten, tu dien .dic ngung phat hanh, textvn_ffi.dll cua ban <= 0.2.0).
$staleData = Join-Path $app 'data\zz-stale-r2-130.txt'
$staleDic = Join-Path $app 'data\assist\zz-stale-r2-130.dic'
$staleFfi = Join-Path $app 'textvn_ffi.dll'
New-Item -ItemType Directory -Force -Path (Join-Path $app 'data\assist') | Out-Null
foreach ($f in @($staleData, $staleDic, $staleFfi)) { Set-Content -Path $f -Value 'stale' -Encoding ascii }
$p = Start-Process -FilePath $Setup -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/ALLUSERS', "/LOG=$log") -Wait -PassThru
$setupLog = (Get-Content $log -ErrorAction SilentlyContinue | Out-String)
if ($p.ExitCode -ne 0) {
    $setupLog -split "`n" | Select-Object -Last 40
    throw "upgrade over the running tray: setup exit $($p.ExitCode)"
}
$own.Refresh()
if (-not $own.HasExited) { throw 'upgrade did not stop the running tray of {app} before replacing files (A3)' }
if ($setupLog -notmatch 'Tray stop exit code: 0') { throw 'PrepareToInstall did not report a clean tray stop (A3/R2-105)' }
Write-Host 'PASS upgrade over a running tray: tray stopped first, files replaced, exit 0 (A3/R2-105)'
if ($setupLog -notmatch 'UPG-04: old copy scan result=0 ') { throw 'UPG-04: no old copy left but the scan did not report 0' }
Write-Host 'PASS UPG-04 nothing to replace: scan result 0'
if ($setupLog -notmatch 'R2-130: previous same-scope TextVN') { throw 'R2-130: upgrade did not scan/log the previous same-scope install' }
foreach ($f in @($staleData, $staleDic, $staleFfi)) { if (Test-Path $f) { throw "R2-130: in-place upgrade left a file of the old version: $f" } }
if (-not (Test-Path (Join-Path $app 'data\appdb.default.json'))) { throw 'R2-130: data dir not re-installed after the clean upgrade' }
Write-Host 'PASS R2-130 in-place upgrade removed old-version leftovers (data, .dic, textvn_ffi.dll) and re-installed data'

# R2-99: go cai dat khi tray DANG CHAY (nguoi dung bam "Go cai dat" luc TextVN dang bat):
# bo go phai dung tray truoc moi buoc - tray con chay thi khoa TextVN.exe, go khong sach.
Start-Process -FilePath (Join-Path $app 'TextVN.exe') -ArgumentList '--autostart' -WorkingDirectory $app | Out-Null
$trayUp = $false
for ($i = 0; $i -lt 30 -and -not $trayUp; $i++) {
    Start-Sleep -Milliseconds 500
    $trayUp = ((& (Join-Path $app 'TextVN.exe') --status 2>&1 | Out-String) -match 'RUNNING')
}
if (-not $trayUp) { throw 'TextVN tray did not start before the uninstall-while-running test' }

# E225: dau "da hoi UAC" cua lan cai truoc khong duoc song sot qua go cai dat.
$uacMarker = Join-Path $env:APPDATA 'TextVN\uac_prompt_done'
New-Item -ItemType Directory -Force -Path (Split-Path $uacMarker) | Out-Null
Set-Content -LiteralPath $uacMarker -Value '1' -Encoding ascii
$u = Start-Process -FilePath (Join-Path $app 'unins000.exe') -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART') -Wait -PassThru
# Trinh go cai dat chay ban sao trong %TEMP% roi thoat: cho no xoa xong.
for ($i = 0; $i -lt 60 -and (Test-Path (Join-Path $app 'TextVN.exe')); $i++) { Start-Sleep -Milliseconds 500 }
if (Test-Path (Join-Path $app 'TextVN.exe')) { throw 'TextVN.exe still present after uninstall (tray not stopped first?)' }
$leftTray = @(Get-Process -Name TextVN -ErrorAction SilentlyContinue |
    Where-Object { $_.Path -and $_.Path.StartsWith($app + '\', [System.StringComparison]::OrdinalIgnoreCase) })
if ($leftTray.Count -gt 0) { throw ('uninstall left the TextVN tray running (PID ' + (($leftTray | ForEach-Object { $_.Id }) -join ',') + ')') }
Write-Host 'PASS uninstall stopped the running tray first and removed TextVN.exe (R2-99)'
if (Test-Path $inproc) { throw 'TSF CLSID still registered after uninstall' }
# R2-40: go cai dat tra Ctrl + Shift ve DUNG gia tri truoc khi cai ('2', dat o dau
# script) theo marker do --free-ctrl-shift ghi. usPostUninstall co the chay sau khi
# TextVN.exe da bi xoa -> cho toi 30 s.
$marker = Join-Path $env:APPDATA 'TextVN\ctrl_shift_default_applied'
for ($i = 0; $i -lt 60 -and (Test-Path -LiteralPath $marker); $i++) { Start-Sleep -Milliseconds 500 }
$layout = (Get-ItemProperty -Path $toggle -ErrorAction SilentlyContinue).'Layout Hotkey'
if ($layout -ne '2') { throw "uninstall did not give Ctrl+Shift back (Layout Hotkey='$layout', expected '2' as before install)" }
Write-Host 'PASS uninstall restored the Windows Ctrl+Shift hotkey to its pre-install value (R2-40)'
for ($i = 0; $i -lt 20 -and (Test-Path -LiteralPath $uacMarker); $i++) { Start-Sleep -Milliseconds 500 }
if (Test-Path -LiteralPath $uacMarker) { throw 'E225: uninstall left uac_prompt_done behind (a reinstall would never ask for admin rights again)' }
if (-not (Test-Path -LiteralPath (Join-Path $env:APPDATA 'TextVN\reinstall_pending'))) { throw 'E225: uninstall did not leave the reinstall marker' }
Write-Host 'PASS E225 uninstall cleared the one-time admin prompt marker and left the reinstall marker'

# Vong 13 (ghost uninstall): quet moi key/value con chua GUID TIP sau khi go -
# bat that: go 0.2.19 con sot 27 path (Assemblies Default + InputMethodOverride
# + HKLM machine tree). Cai machine chay elevated nen phai SACH ca HKLM.
$guid = '6F2B9C31-8E47-4D2A-9C84-1D5A3E70F9B8'
function Test-TipGhost {
    param([string[]]$Roots)
    $hits = @()
    foreach ($r in $Roots) {
        if (-not (Test-Path $r)) { continue }
        $keys = Get-ChildItem $r -Recurse -ErrorAction SilentlyContinue |
            Where-Object { $_.PSChildName -like "*$guid*" -or $_.Name -like "*$guid*" }
        foreach ($k in $keys) {
            $p = Get-ItemProperty $k.PSPath -ErrorAction SilentlyContinue
            $valHit = $p -and ($p.PSObject.Properties | Where-Object {
                $_.Name -notlike 'PS*' -and ($_.Value -is [string]) -and ($_.Value -like "*$guid*")
            })
            if ($valHit) { $hits += $k.Name }
        }
    }
    return $hits
}
$ghostUser = Test-TipGhost @(
    'HKCU:\Software\Classes\CLSID',
    'HKCU:\Software\Classes\WOW6432Node\CLSID',
    'HKCU:\Software\Microsoft\CTF',
    'HKCU:\Software\WOW6432Node\Microsoft\CTF',
    'HKCU:\Control Panel\International\User Profile'
)
if ($ghostUser.Count -gt 0) { throw ("ghost HKCU keys with TIP GUID left after uninstall: " + ($ghostUser -join '; ')) }
$ghostMachine = Test-TipGhost @(
    'HKLM:\SOFTWARE\Classes\CLSID',
    'HKLM:\SOFTWARE\WOW6432Node\CLSID',
    'HKLM:\SOFTWARE\Microsoft\CTF\TIP',
    'HKLM:\SOFTWARE\WOW6432Node\Microsoft\CTF\TIP'
)
if ($ghostMachine.Count -gt 0) { throw ("ghost HKLM keys with TIP GUID left after machine uninstall: " + ($ghostMachine -join '; ')) }
$imo = (Get-ItemProperty 'HKCU:\Control Panel\International\User Profile' -ErrorAction SilentlyContinue).InputMethodOverride
if ($imo -and $imo -like "*$guid*") { throw 'InputMethodOverride still points at TextVN TIP after uninstall' }
Write-Host 'PASS no TIP ghost keys left after uninstall (HKCU + HKLM + InputMethodOverride)'

# R2-100: danh sach ngon ngu ve dung nhu truoc khi cai (khong sot "vi" do TextVN them).
$langsAfter = @((Get-ItemProperty $userProfile -ErrorAction SilentlyContinue).Languages)
Write-Host ('languages after uninstall: ' + ($langsAfter -join ', '))
if (@('vi', 'en-US' | Where-Object { ($langsBefore -contains $_) -ne ($langsAfter -contains $_) }).Count -gt 0) {
    Get-WinUserLanguageList | ForEach-Object { Write-Host ('  ' + $_.LanguageTag + ': ' + ($_.InputMethodTips -join ', ')) }
    throw ('uninstall did not restore the language list (before: ' + ($langsBefore -join ', ') + '; after: ' + ($langsAfter -join ', ') + ')')
}
Write-Host 'PASS uninstall restored the language list to its pre-install state (R2-100)'

Write-KeyboardState 'after-uninstall'
if ((Get-StaleVnPreload).Count -gt 0) { Show-RegisterLogTail; throw 'E262: uninstall left the stale Windows Vietnamese keyboard in Preload' }
Write-Host 'PASS E262 uninstall left no stale Windows Vietnamese keyboard'

$run = (Get-ItemProperty -Path 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Run' -ErrorAction SilentlyContinue).TextVN
if ($run) { throw 'autostart Run key left behind' }
if (Test-Path (Join-Path $app 'textvn-tsf.dll')) {
    Write-Host 'NOTE textvn-tsf.dll still loaded by a running app; Windows removes it after sign-out'
}
if (-not (Test-Path (Join-Path $env:APPDATA 'TextVN'))) { throw 'user config was not kept' }
Write-Host 'PASS installer: install -> type -> uninstall'
