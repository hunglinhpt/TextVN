# SPDX-License-Identifier: GPL-3.0-or-later
# store-set-listing.ps1 - ghi "What's new" va mo ta vao JSON submission cua Microsoft Store.
#
# Vao:  -Submission  JSON tu `msstore submission get` (ban nhap dang cho)
#       -TextDir     thu muc cua `cargo xtask store-notes`: notes.{vi,en}.txt bat buoc,
#                    description.{vi,en}.txt tuy chon (khong co -> giu mo ta dang co)
# Ra:   -Out         JSON cho `msstore submission update --payload`
#
# KHONG in noi dung JSON: co FileUploadUrl (SAS ghi duoc), log Actions la cong khai.
# ASCII-only (quy tac G7/A5). Can PowerShell 7.
param(
    [Parameter(Mandatory)][string]$Submission,
    [Parameter(Mandatory)][string]$TextDir,
    [Parameter(Mandatory)][string]$Out
)
$ErrorActionPreference = 'Stop'

function Read-Text([string]$Name) {
    $path = Join-Path $TextDir $Name
    if (-not (Test-Path -LiteralPath $path)) { return $null }
    $text = [IO.File]::ReadAllText((Resolve-Path -LiteralPath $path).Path).Trim()
    if (-not $text) { throw "$Name rong" }
    return $text
}

try { $sub = [IO.File]::ReadAllText((Resolve-Path -LiteralPath $Submission).Path) | ConvertFrom-Json }
catch { throw 'Khong doc duoc JSON submission (khong in ra vi chua FileUploadUrl)' }
if ($sub.Status -ne 'PendingCommit') { throw "Submission dang '$($sub.Status)', chi sua duoc ban nhap PendingCommit" }
$listings = @(if ($sub.Listings) { $sub.Listings.PSObject.Properties })
if ($listings.Count -eq 0) { throw 'Submission khong co listing nao' }

foreach ($l in $listings) {
    $base = $l.Value.BaseListing
    if (-not $base) { throw "Listing $($l.Name) khong co BaseListing" }
    # Listing tieng Viet (vi, vi-vn) dung ban tieng Viet; moi ngon ngu khac dung tieng Anh.
    $lang = if ($l.Name -match '^vi($|-)') { 'vi' } else { 'en' }
    $notes = Read-Text "notes.$lang.txt"
    if (-not $notes) { throw "Thieu notes.$lang.txt" }
    $base | Add-Member -NotePropertyName ReleaseNotes -NotePropertyValue $notes -Force
    $done = "What's new $($notes.Length) ky tu"
    $description = Read-Text "description.$lang.txt"
    if ($description) {
        $base | Add-Member -NotePropertyName Description -NotePropertyValue $description -Force
        $done += ", mo ta $($description.Length) ky tu"
    } else {
        $done += ', giu mo ta cu'
    }
    "OK   listing $($l.Name): $done"
}

$json = $sub | ConvertTo-Json -Depth 64
[IO.File]::WriteAllText($Out, $json, [Text.UTF8Encoding]::new($false))
