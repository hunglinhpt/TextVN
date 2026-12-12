# SPDX-License-Identifier: GPL-3.0-or-later
# lib-dll-swap.ps1 - E199: khoi phuc DLL sau buoc dot bien ARM-W5b (dot-source).
#
# Dot bien thay forwarder textvn-tsf.dll bang ban ARM64. TSF da bat nen mot tien trinh ARM64 dang chay co
# the NAP ban dot bien (anh DLL duoc map) => Windows khong cho XOA, nhung NTFS van cho DOI TEN tep dang map.
# Truoc day Remove-Item -ErrorAction SilentlyContinue that bai im lang roi Rename-Item ban sao luu do
# "Cannot create a file when that file already exists" (PR #410 run 48989163210, windows-11-arm).

# Tra duong dan noi ban dot bien bi doi toi ('' neu xoa duoc ngay).
function Restore-SwappedDll {
    param(
        [Parameter(Mandatory = $true)][string]$Path,
        [Parameter(Mandatory = $true)][string]$BackupName
    )
    $dir = Split-Path -Parent $Path
    $backup = Join-Path $dir $BackupName
    if (-not (Test-Path -LiteralPath $backup)) { throw "E199: thieu ban sao luu $backup - khong khoi phuc duoc" }
    $moved = ''
    if (Test-Path -LiteralPath $Path) {
        Remove-Item -LiteralPath $Path -Force -ErrorAction SilentlyContinue
        if (Test-Path -LiteralPath $Path) {
            # Dang bi nap: doi di bang doi ten (cung thu muc - khong can chep, khong phu thuoc o cua TEMP).
            $moved = Join-Path $dir ((Split-Path -Leaf $Path) + '.e199-' + [guid]::NewGuid().ToString('N') + '.old')
            Rename-Item -LiteralPath $Path -NewName (Split-Path -Leaf $moved) -ErrorAction Stop
            # Thu xoa lan nua; con bi nap thi de lai (ten .old, khong ai nap theo ten nay).
            Remove-Item -LiteralPath $moved -Force -ErrorAction SilentlyContinue
        }
    }
    Rename-Item -LiteralPath $backup -NewName (Split-Path -Leaf $Path) -ErrorAction Stop
    if (-not (Test-Path -LiteralPath $Path)) { throw "E199: khoi phuc $Path that bai" }
    return $moved
}
