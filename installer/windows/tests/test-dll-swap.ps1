# SPDX-License-Identifier: GPL-3.0-or-later
# test-dll-swap.ps1 - E199 (P/N/B) cho Restore-SwappedDll, voi DLL bi NAP THAT bang LoadLibrary
# (dung tinh huong tien trinh ARM64 dang chay nap ban dot bien cua ARM-W5b).
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'lib-dll-swap.ps1')

Add-Type -Namespace E199 -Name Native -MemberDefinition @'
[DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
public static extern System.IntPtr LoadLibraryW(string path);
[DllImport("kernel32.dll", SetLastError = true)]
public static extern bool FreeLibrary(System.IntPtr h);
'@

$root = Join-Path $env:TEMP ('tvn-e199-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $root | Out-Null
$src = Join-Path $env:WINDIR 'System32\version.dll'
$fwd = Join-Path $root 'textvn-tsf.dll'
$bak = 'textvn-tsf.dll.w5b-bak'
function Reset-Pair {
    Get-ChildItem -LiteralPath $root -Force | Remove-Item -Force -ErrorAction SilentlyContinue
    Set-Content -LiteralPath (Join-Path $root $bak) -Value 'REAL' -NoNewline
    Copy-Item -LiteralPath $src -Destination $fwd
}

# Duong: ban dot bien KHONG bi nap => xoa duoc, khoi phuc ban that, khong de lai gi.
Reset-Pair
$moved = Restore-SwappedDll -Path $fwd -BackupName $bak
if ($moved -ne '') { throw "E199 P: khong bi nap ma van phai doi ($moved)" }
if ((Get-Content -LiteralPath $fwd -Raw) -ne 'REAL') { throw 'E199 P: khong khoi phuc ban that' }
if (@(Get-ChildItem -LiteralPath $root -Force).Count -ne 1) { throw 'E199 P: con tep thua' }
Write-Host 'PASS E199 P: ban dot bien khong bi nap => xoa, khoi phuc ban that'

# Bien: ban dot bien DANG BI NAP (LoadLibrary) => khong xoa duoc nhung van khoi phuc duoc ban that.
Reset-Pair
$h = [E199.Native]::LoadLibraryW($fwd)
if ($h -eq [IntPtr]::Zero) { throw 'E199 B: LoadLibrary that bai - test vo gia tri' }
Remove-Item -LiteralPath $fwd -Force -ErrorAction SilentlyContinue
if (-not (Test-Path -LiteralPath $fwd)) { throw 'E199 B: DLL dang nap ma van xoa duoc - test khong tai hien duoc loi' }
try {
    $moved = Restore-SwappedDll -Path $fwd -BackupName $bak
} finally {
    [void][E199.Native]::FreeLibrary($h)
}
if ((Get-Content -LiteralPath $fwd -Raw) -ne 'REAL') { throw 'E199 B: khong khoi phuc ban that khi DLL dot bien dang bi nap' }
if ($moved -notlike '*.e199-*.old') { throw "E199 B: khong doi ban dang nap sang ten .old (got '$moved')" }
Write-Host 'PASS E199 B: ban dot bien dang bi nap => doi sang .old, khoi phuc ban that'

# Am: thieu ban sao luu => bao loi ro, khong dung tep hien co.
Reset-Pair
Remove-Item -LiteralPath (Join-Path $root $bak) -Force
$threw = $false
try { [void](Restore-SwappedDll -Path $fwd -BackupName $bak) } catch { $threw = $_.Exception.Message -like 'E199:*' }
if (-not $threw) { throw 'E199 N: thieu ban sao luu ma khong bao loi E199' }
if (-not (Test-Path -LiteralPath $fwd)) { throw 'E199 N: xoa mat tep hien co khi khong co ban sao luu' }
Write-Host 'PASS E199 N: thieu ban sao luu => loi E199, khong dung tep'

Remove-Item -LiteralPath $root -Recurse -Force -ErrorAction SilentlyContinue
