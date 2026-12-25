$ErrorActionPreference = 'Stop'
$zip = Get-ChildItem rel -Recurse -Filter 'TextVN-portable-*.zip' | Where-Object { $_.Name -notmatch 'arm64|x86' } | Select-Object -First 1
if (-not $zip) { $zip = Get-ChildItem rel -Recurse -Filter 'TextVN-portable-*.zip' | Select-Object -First 1 }
$dir = Join-Path $env:RUNNER_TEMP 'tv'; Expand-Archive $zip.FullName $dir
if ($env:MODE -like 'old*') { Copy-Item .github\tmp-e240\old\* installer\windows\tests\ -Force }
$t = 'installer\windows\tests\test-typing.ps1'
$src = (Get-Content $t -Raw -Encoding UTF8) -replace "`r`n", "`n"
$a = $src.IndexOf('foreach ($a in $apps) {'); $b = $src.IndexOf('# CH-TSF (E219, E170, E175')
if ($a -lt 0 -or $b -lt $a) { throw 'marker1' }
$src = $src.Substring(0, $a) + $src.Substring($b)
$n = $src.Replace("`$_.Exe -and (Test-Path `$_.Exe) }", "`$_.Name -in 'chrome', 'msedge' }`n    `$browsers = @(`$browsers) * 4").Replace("'plain/click') +", "'plain/click')").Replace("        @(foreach (`$k in 'plain2', 'ck', 'pm')", "        [void]@(foreach (`$k in 'plain2', 'ck', 'pm')")
if ($n -notlike '*) * 4*') { throw 'marker2' }
if ($env:MODE -eq 'old-short') { $m = $n.Replace('$i -lt 60 -and -not $proc', '$i -lt $(if ($try -lt 2) { 2 } else { 60 }) -and -not $proc') }
elseif ($env:MODE -eq 'new-short') { $m = $n.Replace('$opening.ElapsedMilliseconds -lt 60000', '$opening.ElapsedMilliseconds -lt $(if ($try -lt 2) { 900 } else { 60000 })') }
if ($env:MODE -like '*short') { if ($m -eq $n) { throw 'marker3' }; $n = $m }
Set-Content $t $n -Encoding utf8
$ErrorActionPreference = 'Continue'
$log = Join-Path $env:RUNNER_TEMP 'typing.log'
powershell -NoProfile -ExecutionPolicy Bypass -File $t -Dir $dir *> $log
Write-Host "typing rc=$LASTEXITCODE mode=$env:MODE"
Get-Content $log | Where-Object { $_ -match 'PASS|FAIL|SKIP|cham|mo lai|dung \d+ ms|Exception|error|At ' } | ForEach-Object { "$_" }
Write-Host '=== cuoi'; Get-Content $log -Tail 40
