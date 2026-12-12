# SPDX-License-Identifier: GPL-3.0-or-later
# test-nonadmin-register.ps1 -Zip <TextVN-portable-*.zip>
#
# E184: runner CI chay ELEVATED nen moi kich ban khac (test-portable/test-installer) deu ghi duoc
# HKLM - luong "tai khoan THUONG, khong co quyen quan tri" (may cong ty) chua bao gio duoc chay.
# Script nay tao mot tai khoan thuong tam, chay `textvn-cli register` cua ban portable bang tai
# khoan do va kiem: dang ky khong vo (exit 0), va register.log NOI RO can cai pham vi may (dong
# "(E184)") thay vi bao "Dang ky hoan tat. Dung Win+Space" khi Windows khong the nap TIP chi co HKCU.
# Tai khoan tam + thu muc tam duoc xoa o cuoi (ke ca khi fail).

param(
    [Parameter(Mandatory = $true)][string]$Zip
)
$ErrorActionPreference = 'Stop'

$principal = [Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    Write-Host 'SKIP E184: can quyen quan tri de tao tai khoan thuong tam (chi chay tren runner CI)'
    exit 0
}

$user = 'tvnstd' + (Get-Random -Maximum 99999)
$dir = Join-Path $env:SystemDrive ('textvn-nonadmin-' + [guid]::NewGuid().ToString('N'))
$out = Join-Path $dir 'register.out'
$failed = $false
try {
    Expand-Archive -Path $Zip -DestinationPath $dir
    $cli = Join-Path $dir 'textvn-cli.exe'
    $dll = Join-Path $dir 'textvn-tsf.dll'
    if (-not (Test-Path $cli) -or -not (Test-Path $dll)) { throw 'portable zip thieu textvn-cli.exe/textvn-tsf.dll' }
    icacls $dir /grant '*S-1-5-32-545:(OI)(CI)RX' /T | Out-Null
    New-Item -ItemType File $out -Force | Out-Null

    $pw = 'Tv!' + [guid]::NewGuid().ToString('N').Substring(0, 12) + 'aA1'
    $secure = ConvertTo-SecureString $pw -AsPlainText -Force
    New-LocalUser -Name $user -Password $secure -PasswordNeverExpires | Out-Null
    icacls $out /grant ($user + ':F') | Out-Null
    $cred = New-Object System.Management.Automation.PSCredential($user, $secure)

    $p = Start-Process -FilePath $cli -ArgumentList @('register', '--dll', ('"' + $dll + '"')) `
        -Credential $cred -LoadUserProfile -Wait -PassThru -WorkingDirectory $dir `
        -RedirectStandardOutput $out
    Write-Host "register (tai khoan thuong $user) exit=$($p.ExitCode)"

    $profileDir = (Get-CimInstance Win32_UserProfile | Where-Object { $_.LocalPath -like "*\$user*" } | Select-Object -First 1).LocalPath
    if (-not $profileDir) { $profileDir = Join-Path (Split-Path $env:USERPROFILE -Parent) $user }
    $log = Join-Path $profileDir 'AppData\Local\TextVN\logs\register.log'
    if (-not (Test-Path $log)) { throw "khong thay $log" }
    $text = Get-Content -LiteralPath $log -Raw -Encoding UTF8
    Write-Host '----- register.log (tai khoan thuong) -----'
    Write-Host $text

    if ($p.ExitCode -ne 0) { throw "E184: register bang tai khoan thuong phai giu exit 0 (luong khay B7), nhan $($p.ExitCode)" }
    if ($text -notmatch 'RegisterProfile qua API TSF') {
        throw 'E184: tai khoan thuong ma API TSF van ghi duoc HKLM? Moi truong khong dung kich ban'
    }
    if ($text -notmatch '\(E184\)') {
        throw 'E184: register.log khong noi ro can cai pham vi may (thieu dong E184)'
    }
    Write-Host 'PASS E184: tai khoan thuong - register.log chi dung cach xu ly (cai pham vi may mot lan)'
} catch {
    $failed = $true
    Write-Host ('FAIL ' + $_)
} finally {
    if (Get-LocalUser -Name $user -ErrorAction SilentlyContinue) {
        Get-CimInstance Win32_UserProfile | Where-Object { $_.LocalPath -like "*\$user*" } | Remove-CimInstance -ErrorAction SilentlyContinue
        Remove-LocalUser -Name $user -ErrorAction SilentlyContinue
    }
    Remove-Item -LiteralPath $dir -Recurse -Force -ErrorAction SilentlyContinue
}
if ($failed) { exit 1 }
