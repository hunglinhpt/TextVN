# SPDX-License-Identifier: GPL-3.0-or-later
<#
.SYNOPSIS
    Safe disk space inspection and cleanup helper for TextVN Cargo target artifacts.
.DESCRIPTION
    Inspects Cargo target directory breakdown, verifies no build or IDE processes
    are actively locking files under target/, and safely reclaims disk space via
    targeted cleanup or cargo clean.

    E259 (-Mode Workspace): run after every version bump or release. Cargo keys
    intermediate files by package version, so each TextVN version leaves a full stale
    set (about 2.8 GB of test builds) that is never reused. Removes the intermediates
    of TextVN's own crates in every profile and target triple, plus leftovers of the
    pre-1.100 Cargo layout (deps/, .fingerprint/, build/<pkg>-<hash>/). Keeps
    third-party crates warm and final binaries (target/release/*.exe, *.dll) intact.
    cargo-sweep is not used: 0.8.0 only knows the old layout and silently does nothing.

    -Mode DebugBuild removes debug/build. Since Cargo 1.100 that directory holds ALL
    debug intermediates, third-party crates included, so the next build starts cold.

    G27 (-Mode Worktrees): lists every git worktree except the main checkout with its
    size, dirty state (including untracked files) and whether its HEAD is already in
    origin/main; by default lists only (safe across concurrent agents). Pass
    -WorktreePath <path> to remove ONLY specified worktree(s) that are clean AND
    merged (never --force, never the main checkout, never dirty or unmerged work,
    nothing at all with -DryRun).
#>
[CmdletBinding()]
param(
    [ValidateSet('All', 'Incremental', 'StaleTriples', 'Workspace', 'DebugBuild', 'Worktrees')]
    [string]$Mode = 'All',

    [string[]]$WorktreePath = @(),

    [switch]$Force,

    [switch]$DryRun
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Format-Bytes {
    param([long]$Bytes)
    if ($Bytes -ge 1GB) {
        return ('{0:N2} GiB ({1:N2} GB)' -f ($Bytes / 1GB), ($Bytes / 1000000000.0))
    }
    if ($Bytes -ge 1MB) {
        return ('{0:N2} MiB' -f ($Bytes / 1MB))
    }
    if ($Bytes -ge 1KB) {
        return ('{0:N2} KiB' -f ($Bytes / 1KB))
    }
    return ('{0} B' -f $Bytes)
}

function Get-DirectoryStats {
    param([string]$RootPath)
    if (-not (Test-Path -LiteralPath $RootPath)) {
        return [pscustomobject]@{ Bytes = [long]0; Files = [long]0 }
    }
    [long]$totalBytes = 0
    [long]$totalFiles = 0
    $pending = New-Object 'System.Collections.Generic.Stack[string]'
    $pending.Push($RootPath)
    while ($pending.Count -gt 0) {
        $current = $pending.Pop()
        try {
            $dirInfo = [System.IO.DirectoryInfo]::new($current)
            foreach ($file in $dirInfo.EnumerateFiles()) {
                $totalBytes += $file.Length
                $totalFiles++
            }
            foreach ($sub in $dirInfo.EnumerateDirectories()) {
                if (($sub.Attributes -band [System.IO.FileAttributes]::ReparsePoint) -eq 0) {
                    $pending.Push($sub.FullName)
                }
            }
        } catch {
            Write-Verbose ("Skipped inaccessible path {0}: {1}" -f $current, $_.Exception.Message)
        }
    }
    return [pscustomobject]@{ Bytes = $totalBytes; Files = $totalFiles }
}

function Get-LockingProcesses {
    param([string]$TargetPath)
    $normalized = [System.IO.Path]::GetFullPath($TargetPath).TrimEnd('\', '/')
    $toolNames = @('cargo', 'rustc', 'rust-analyzer', 'rust-analyzer-proc-macro-srv', 'link', 'lld-link')
    $hits = @()
    foreach ($proc in (Get-Process -ErrorAction SilentlyContinue)) {
        $procName = $proc.ProcessName
        $procPath = $null
        try { $procPath = $proc.Path } catch { $procPath = $null }

        $isBuildTool = $toolNames -contains $procName.ToLowerInvariant()
        if ($isBuildTool -and $procName -ieq 'cargo') {
            # G26: `cargo board watch` runs all session and never touches target artifacts.
            $cmdLine = $null
            try {
                $cmdLine = (Get-CimInstance Win32_Process -Filter ("ProcessId = {0}" -f $proc.Id) -ErrorAction Stop).CommandLine
            } catch { $cmdLine = $null }
            if ($cmdLine -and $cmdLine -match '\bboard\b') { $isBuildTool = $false }
        }
        $insideTarget = $false
        if ($procPath) {
            $fullProcPath = [System.IO.Path]::GetFullPath($procPath)
            if ($fullProcPath.StartsWith($normalized + '\', [System.StringComparison]::OrdinalIgnoreCase) -or
                $fullProcPath.StartsWith($normalized + '/', [System.StringComparison]::OrdinalIgnoreCase)) {
                $insideTarget = $true
            }
        }
        if ($isBuildTool -or $insideTarget) {
            $hits += [pscustomobject]@{
                Id   = $proc.Id
                Name = $procName
                Path = $(if ($procPath) { $procPath } else { '<unavailable>' })
            }
        }
    }
    return $hits
}

function Test-CargoNewTargetLayout {
    # E259 / E272: Cargo >= 1.100 uses target/<profile>/build/<pkg>/<hash>;
    # Cargo < 1.100 falls back to `cargo clean --workspace` (+ `--release`).
    $versionText = [string](& cargo --version)
    if ($LASTEXITCODE -ne 0 -or $versionText -notmatch '^cargo (\d+)\.(\d+)') {
        throw 'Cannot read the cargo version.'
    }
    return (([int]$Matches[1] * 1000 + [int]$Matches[2]) -ge 1100)
}

function Get-WorkspaceStalePaths {
    # E259: directories -Mode Workspace may delete on Cargo >= 1.100.
    param([string]$TargetPath)
    if (-not (Test-CargoNewTargetLayout)) {
        throw 'Get-WorkspaceStalePaths requires Cargo >= 1.100.'
    }
    $metadata = [string]::Join("`n", @(& cargo metadata --no-deps --offline --format-version 1))
    if ($LASTEXITCODE -ne 0) { throw 'cargo metadata failed.' }
    $members = @(($metadata | ConvertFrom-Json).packages | ForEach-Object { $_.name })
    if ($members.Count -eq 0) { throw 'cargo metadata returned no workspace packages.' }

    # A profile directory is target/<profile> or target/<triple>/<profile>; it always has build/.
    $level1 = @(Get-ChildItem -LiteralPath $TargetPath -Directory -Force)
    $level2 = @($level1 | Where-Object { $_.Name -like '*-*-*' } |
        ForEach-Object { Get-ChildItem -LiteralPath $_.FullName -Directory -Force })
    foreach ($profileDir in @($level1 + $level2)) {
        $buildDir = Join-Path $profileDir.FullName 'build'
        if (-not (Test-Path -LiteralPath $buildDir)) { continue }
        foreach ($legacy in @('.fingerprint', 'deps')) {
            $p = Join-Path $profileDir.FullName $legacy
            if (Test-Path -LiteralPath $p) { $p }
        }
        foreach ($pkg in @(Get-ChildItem -LiteralPath $buildDir -Directory -Force)) {
            if ($members -ccontains $pkg.Name) {
                # One entry per unit: build/<package>/<hash>.
                Get-ChildItem -LiteralPath $pkg.FullName -Directory -Force | ForEach-Object { $_.FullName }
            } elseif ($pkg.Name -cmatch '-[0-9a-f]{16}$') {
                $pkg.FullName
            }
        }
    }
}

function Remove-BuildUnit {
    # Fingerprint first: if a loaded DLL blocks the rest, Cargo rebuilds instead of trusting a partial unit.
    param([string]$UnitPath)
    try {
        $fingerprint = Join-Path $UnitPath 'fingerprint'
        if (Test-Path -LiteralPath $fingerprint) {
            Remove-Item -LiteralPath $fingerprint -Recurse -Force -ErrorAction Stop
        }
        Remove-Item -LiteralPath $UnitPath -Recurse -Force -ErrorAction Stop
        return $true
    } catch {
        Write-Warning ('Kept (in use?): {0}: {1}' -f $UnitPath, $_.Exception.Message)
        return $false
    }
}

$RepoRoot = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$TargetDir = if ($env:CARGO_TARGET_DIR -and $env:CARGO_TARGET_DIR.Trim()) {
    [System.IO.Path]::GetFullPath($env:CARGO_TARGET_DIR.Trim())
} else {
    Join-Path $RepoRoot 'target'
}

$isDryRun = $DryRun.IsPresent

Write-Host ('Repo root : {0}' -f $RepoRoot)
Write-Host ('Target dir: {0}' -f $TargetDir)
Write-Host ('Mode      : {0}{1}' -f $Mode, $(if ($isDryRun) { ' [DRY-RUN]' } else { '' }))

if ($Mode -eq 'Worktrees') {
    $targetWorktrees = @(
        foreach ($p in $WorktreePath) {
            if ($p -and $p.Trim()) {
                [System.IO.Path]::GetFullPath($p.Trim()).TrimEnd('\', '/')
            }
        }
    )
    Push-Location $RepoRoot
    try {
        & git fetch -q origin 2>$null
        $porcelain = @(& git worktree list --porcelain)
        $trees = @()
        $cur = $null
        foreach ($line in $porcelain) {
            if ($line -like 'worktree *') {
                if ($cur) { $trees += $cur }
                $cur = [pscustomobject]@{ Path = $line.Substring(9); Head = '' }
            } elseif ($line -like 'HEAD *' -and $cur) {
                $cur.Head = $line.Substring(5)
            }
        }
        if ($cur) { $trees += $cur }
        $mainPath = [System.IO.Path]::GetFullPath($RepoRoot).TrimEnd('\', '/')
        $removed = 0
        foreach ($t in $trees) {
            $full = [System.IO.Path]::GetFullPath($t.Path).TrimEnd('\', '/')
            if ($full -ieq $mainPath) { continue }
            if (-not (Test-Path -LiteralPath $full)) {
                Write-Host ('stale (missing dir): {0} -> git worktree prune' -f $full)
                continue
            }
            # E134: count ALL porcelain entries including untracked ('??') files; fail closed as DIRTY on git error.
            $statusLines = @(& git -C $full status --porcelain 2>$null)
            if ($LASTEXITCODE -ne 0) {
                $dirty = 1
            } else {
                $dirty = @($statusLines | Where-Object { $_ -and $_.Trim().Length -gt 0 }).Count
            }
            & git merge-base --is-ancestor $t.Head origin/main 2>$null
            $merged = ($LASTEXITCODE -eq 0)
            $size = Format-Bytes (Get-DirectoryStats -RootPath $full).Bytes
            $state = if ($dirty -gt 0) { 'DIRTY' } elseif (-not $merged) { 'UNMERGED' } else { 'clean+merged' }
            Write-Host ('{0,-14} {1,18}  {2}' -f $state, $size, $full)
            $selected = @($targetWorktrees | Where-Object { $_ -ieq $full }).Count -gt 0
            if ($selected) {
                if ($state -ne 'clean+merged') {
                    Write-Warning ('Refusing to remove {0} worktree: {1}' -f $state, $full)
                } elseif ($isDryRun) {
                    Write-Host ('[DRY-RUN] Would remove worktree: {0}' -f $full)
                } else {
                    # E134: never pass --force so any concurrent race or untracked state fails safely.
                    & git worktree remove $full
                    if ($LASTEXITCODE -eq 0) { $removed++ }
                }
            }
        }
        if ($targetWorktrees.Count -eq 0) {
            Write-Host "List-only mode (E134/G2): pass -WorktreePath <your-worktree> or run 'git worktree remove <path>' to remove your own clean+merged worktree."
        }
        if ($removed -gt 0 -and -not $isDryRun) { & git worktree prune }
        Write-Host ('Removed {0} worktree(s). Dirty (incl. untracked) and unmerged trees are kept (E134/G2).' -f $removed)
        Write-Host 'Also delete any CARGO_TARGET_DIR you created outside the repo target/ (G27).'
    } finally {
        Pop-Location
    }
    exit 0
}

if (-not (Test-Path -LiteralPath $TargetDir)) {
    Write-Host 'Target directory does not exist; nothing to clean.'
    exit 0
}

$lockers = @(Get-LockingProcesses -TargetPath $TargetDir)
if ($lockers.Count -gt 0) {
    Write-Warning 'Detected active build/IDE processes that may lock target artifacts:'
    foreach ($l in $lockers) {
        Write-Warning ('  PID {0}: {1} ({2})' -f $l.Id, $l.Name, $l.Path)
    }
    if (-not $Force -and -not $isDryRun) {
        Write-Error 'Aborting cleanup. Close locking tools (cargo/rustc/rust-analyzer) or re-run with -Force.'
        exit 1
    }
}

$beforeStats = Get-DirectoryStats -RootPath $TargetDir
Write-Host ''
Write-Host ('Before cleanup: {0} across {1:N0} files' -f (Format-Bytes $beforeStats.Bytes), $beforeStats.Files)

$topDirs = @(Get-ChildItem -LiteralPath $TargetDir -Directory -Force -ErrorAction SilentlyContinue | Sort-Object Name)
foreach ($d in $topDirs) {
    $s = Get-DirectoryStats -RootPath $d.FullName
    Write-Host ('  - {0,-32} {1,22} ({2:N0} files)' -f $d.Name, (Format-Bytes $s.Bytes), $s.Files)
}

$driveRoot = [System.IO.Path]::GetPathRoot($TargetDir).TrimEnd('\', ':')
$driveBefore = (Get-PSDrive -Name $driveRoot -ErrorAction SilentlyContinue).Free

Push-Location $RepoRoot
try {
    switch ($Mode) {
        'Workspace' {
            if (Test-CargoNewTargetLayout) {
                $stale = @(Get-WorkspaceStalePaths -TargetPath $TargetDir)
                Write-Host ''
                if ($isDryRun) {
                    [long]$staleBytes = 0
                    foreach ($p in $stale) { $staleBytes += (Get-DirectoryStats -RootPath $p).Bytes }
                    Write-Host ('[DRY-RUN] Would remove {0} directories, {1}' -f $stale.Count, (Format-Bytes $staleBytes))
                } else {
                    $kept = @($stale | Where-Object { -not (Remove-BuildUnit -UnitPath $_) }).Count
                    Write-Host ('Removed {0} of {1} directories.' -f ($stale.Count - $kept), $stale.Count)
                }
            } else {
                # E272: Cargo < 1.100 fallback via built-in `cargo clean --workspace`.
                Write-Host ''
                if ($isDryRun) {
                    Write-Host '[DRY-RUN] Cargo < 1.100 detected; delegating to cargo clean --workspace --dry-run (+ --release).'
                    & cargo clean --workspace --dry-run
                    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
                    & cargo clean --workspace --release --dry-run
                    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
                } else {
                    Write-Host 'Cargo < 1.100 detected; delegating to cargo clean --workspace (+ --release).'
                    & cargo clean --workspace
                    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
                    & cargo clean --workspace --release
                    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
                }
            }
        }
        'Incremental' {
            $incDirs = @()
            foreach ($cand in @('debug\incremental', 'release\incremental')) {
                $p = Join-Path $TargetDir $cand
                if (Test-Path -LiteralPath $p) { $incDirs += $p }
            }
            foreach ($d in $topDirs) {
                if ($d.Name -like '*-*-*') {
                    foreach ($sub in @('debug\incremental', 'release\incremental')) {
                        $p = Join-Path $d.FullName $sub
                        if (Test-Path -LiteralPath $p) { $incDirs += $p }
                    }
                }
            }
            Write-Host ''
            if ($incDirs.Count -eq 0) {
                Write-Host 'No incremental cache directories found.'
            } else {
                foreach ($inc in $incDirs) {
                    if ($isDryRun) {
                        Write-Host ('[DRY-RUN] Would remove: {0}' -f $inc)
                    } else {
                        Remove-Item -LiteralPath $inc -Recurse -Force
                        Write-Host ('Removed: {0}' -f $inc)
                    }
                }
            }
        }
        'StaleTriples' {
            $tripleDirs = @($topDirs | Where-Object { $_.Name -like '*-*-*' })
            Write-Host ''
            if ($tripleDirs.Count -eq 0) {
                Write-Host 'No target-triple subdirectories found.'
            } else {
                foreach ($td in $tripleDirs) {
                    if ($isDryRun) {
                        Write-Host ('[DRY-RUN] Would remove: {0}' -f $td.FullName)
                    } else {
                        Remove-Item -LiteralPath $td.FullName -Recurse -Force
                        Write-Host ('Removed: {0}' -f $td.FullName)
                    }
                }
            }
        }
        'DebugBuild' {
            $debugBuildDirs = @()
            $rootDebugBuild = Join-Path $TargetDir 'debug\build'
            if (Test-Path -LiteralPath $rootDebugBuild) {
                $debugBuildDirs += $rootDebugBuild
            }
            foreach ($d in $topDirs) {
                if ($d.Name -like '*-*-*') {
                    $tripleDebugBuild = Join-Path $d.FullName 'debug\build'
                    if (Test-Path -LiteralPath $tripleDebugBuild) {
                        $debugBuildDirs += $tripleDebugBuild
                    }
                }
            }
            Write-Host ''
            if ($debugBuildDirs.Count -eq 0) {
                Write-Host 'No debug\build directories found.'
            } else {
                foreach ($dbDir in $debugBuildDirs) {
                    if ($isDryRun) {
                        Write-Host ('[DRY-RUN] Would remove: {0}' -f $dbDir)
                    } else {
                        Remove-Item -LiteralPath $dbDir -Recurse -Force
                        Write-Host ('Removed: {0}' -f $dbDir)
                    }
                }
            }
        }
        'All' {
            Write-Host ''
            if ($isDryRun) {
                Write-Host ('[DRY-RUN] Would run: cargo clean (target: {0})' -f $TargetDir)
            } else {
                & cargo clean
                if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
            }
        }
    }
} finally {
    Pop-Location
}

$afterStats = Get-DirectoryStats -RootPath $TargetDir
$reclaimed = [Math]::Max([long]0, $beforeStats.Bytes - $afterStats.Bytes)
$driveAfter = (Get-PSDrive -Name $driveRoot -ErrorAction SilentlyContinue).Free

Write-Host ''
Write-Host ('After cleanup : {0} across {1:N0} files' -f (Format-Bytes $afterStats.Bytes), $afterStats.Files)
Write-Host ('Reclaimed     : {0}' -f (Format-Bytes $reclaimed))
if ($null -ne $driveBefore -and $null -ne $driveAfter) {
    Write-Host ('Drive {0}:\ free: {1} -> {2}' -f $driveRoot, (Format-Bytes ([long]$driveBefore)), (Format-Bytes ([long]$driveAfter)))
}
