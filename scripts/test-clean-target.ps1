# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    E259: end-to-end check of clean-target.ps1 -Mode Workspace with the real installed Cargo.
.DESCRIPTION
    Builds a throwaway workspace (one member, one path dependency outside the workspace)
    in the temp directory, so a future Cargo layout change turns this red instead of
    making the cleanup silently do nothing.
#>
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Assert-True {
    param([bool]$Condition, [string]$What)
    if (-not $Condition) { throw ('FAIL: {0}' -f $What) }
    Write-Host ('ok: {0}' -f $What)
}

$shell = (Get-Process -Id $PID).Path
$root = Join-Path ([System.IO.Path]::GetTempPath()) ('textvn-clean-' + [guid]::NewGuid().ToString('N'))
$ws = Join-Path $root 'ws'
$savedTargetDir = $env:CARGO_TARGET_DIR
$env:CARGO_TARGET_DIR = $null

function Write-Text {
    param([string]$Path, [string]$Text)
    New-Item -ItemType Directory -Force -Path (Split-Path -Parent $Path) | Out-Null
    [System.IO.File]::WriteAllText($Path, $Text)
}

function Set-MemberVersion {
    param([string]$Version)
    Write-Text (Join-Path $ws 'app/Cargo.toml') ("[package]`nname = `"my-app`"`nversion = `"$Version`"`nedition = `"2021`"`n[dependencies]`nouter-dep = { path = `"../../outer-dep`" }`n")
}

function Invoke-Build {
    param([string[]]$Extra = @())
    & cargo build -q --offline @Extra
    if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }
}

function Invoke-Clean {
    param([string[]]$Extra = @())
    # -Force: other cargo processes on this machine do not touch the throwaway target.
    & $shell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $ws 'scripts/clean-target.ps1') -Mode Workspace -Force @Extra | Out-Host
    return $LASTEXITCODE
}

function Get-UnitCount {
    param([string]$BuildDir, [string]$Package)
    $p = Join-Path (Join-Path $ws $BuildDir) $Package
    if (-not (Test-Path -LiteralPath $p)) { return 0 }
    return @(Get-ChildItem -LiteralPath $p -Directory).Count
}

try {
    Write-Text (Join-Path $root 'outer-dep/Cargo.toml') "[package]`nname = `"outer-dep`"`nversion = `"1.0.0`"`nedition = `"2021`"`n[workspace]`n"
    Write-Text (Join-Path $root 'outer-dep/src/lib.rs') "pub fn one() -> u8 { 1 }`n"
    Write-Text (Join-Path $ws 'Cargo.toml') "[workspace]`nresolver = `"2`"`nmembers = [`"app`"]`n"
    Write-Text (Join-Path $ws 'app/src/main.rs') "fn main() { println!(`"{}`", outer_dep::one()); }`n"
    New-Item -ItemType Directory -Force -Path (Join-Path $ws 'scripts') | Out-Null
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'clean-target.ps1') -Destination (Join-Path $ws 'scripts')
    Push-Location $ws
    try {
        $triple = ((& rustc -vV) -match '^host: ')[0].Substring(6)
        $suffix = if ($triple -like '*windows*') { '.exe' } else { '' }

        Set-MemberVersion '0.0.1'
        Invoke-Build
        Set-MemberVersion '0.0.2'
        Invoke-Build
        Invoke-Build @('--release')
        Invoke-Build @('--target', $triple)
        Assert-True ((Get-UnitCount 'target/debug/build' 'my-app') -ge 2) 'a version bump leaves the old build behind'
        Assert-True ((Get-UnitCount "target/$triple/debug/build" 'my-app') -ge 1) 'the triple build uses the expected layout'

        $legacy = @('target/debug/deps/libold.rlib', 'target/debug/.fingerprint/old-0123456789abcdef/x', 'target/debug/build/old-0123456789abcdef/out/x')
        foreach ($f in $legacy) { Write-Text (Join-Path $ws $f) 'x' }

        Assert-True ((Invoke-Clean @('-DryRun')) -eq 0) 'dry run succeeds'
        Assert-True ((Get-UnitCount 'target/debug/build' 'my-app') -ge 2) 'dry run deletes nothing'
        Assert-True (Test-Path -LiteralPath $legacy[0]) 'dry run keeps old-layout files'

        Assert-True ((Invoke-Clean) -eq 0) 'cleanup succeeds'
        foreach ($d in @('target/debug/build', 'target/release/build', "target/$triple/debug/build")) {
            Assert-True ((Get-UnitCount $d 'my-app') -eq 0) "member files removed from $d"
            Assert-True ((Get-UnitCount $d 'outer-dep') -ge 1) "dependency kept in $d"
        }
        foreach ($f in $legacy) { Assert-True (-not (Test-Path -LiteralPath $f)) "old-layout file removed: $f" }
        Assert-True (Test-Path -LiteralPath "target/release/my-app$suffix") 'final binary kept'

        Assert-True ((Invoke-Clean) -eq 0) 'second cleanup with nothing left succeeds'
        Write-Text (Join-Path $ws 'app/src/main.rs') "fn main() { println!(`"{}`", outer_dep::one() + 1); }`n"
        Invoke-Build
        Assert-True ((& "target/debug/my-app$suffix") -eq '2') 'the next build is correct'

        # Broken manifest: must fail loudly and delete nothing.
        Write-Text (Join-Path $ws 'Cargo.toml') 'not toml ['
        Assert-True ((Invoke-Clean) -ne 0) 'broken manifest is reported as a failure'
        Assert-True ((Get-UnitCount 'target/debug/build' 'my-app') -ge 1) 'broken manifest deletes nothing'
    } finally {
        Pop-Location
    }
    Write-Host 'PASS: clean-target.ps1 -Mode Workspace (E259)'
} finally {
    $env:CARGO_TARGET_DIR = $savedTargetDir
    Remove-Item -LiteralPath $root -Recurse -Force -ErrorAction SilentlyContinue
}
