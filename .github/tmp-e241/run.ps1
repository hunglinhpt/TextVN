$ErrorActionPreference = 'Stop'
$zip = Get-ChildItem rel -Recurse -Filter 'TextVN-portable-*.zip' | Where-Object { $_.Name -notmatch 'arm64|x86' } | Select-Object -First 1
if (-not $zip) { $zip = Get-ChildItem rel -Recurse -Filter 'TextVN-portable-*.zip' | Select-Object -First 1 }
$dir = Join-Path $env:RUNNER_TEMP 'tv'; Expand-Archive $zip.FullName $dir
if ($env:MODE -eq 'new') { Copy-Item target\release\textvn_win_tsf.dll (Join-Path $dir 'textvn-tsf.dll') -Force }
$t = 'installer\windows\tests\test-typing.ps1'
$src = (Get-Content $t -Raw -Encoding UTF8) -replace "`r`n", "`n"
$a = $src.IndexOf('foreach ($a in $apps) {'); $b = $src.IndexOf('# CH-TSF (E219, E170, E175')
if ($a -lt 0 -or $b -lt $a) { throw 'marker1' }
$src = $src.Substring(0, $a) + $src.Substring($b)
$n = $src.Replace("`$_.Exe -and (Test-Path `$_.Exe) }", "`$_.Name -eq 'python' }`n    `$browsers = @(`$browsers) * 8")
# Ba tin don mot loat: moi Enter phai dung dung cho.
$n = $n.Replace("'plain/next', 'plain/nextburst') }", "'plain/next', 'plain/nextburst', 'plain/next3') }")
$n = $n.Replace("                { `$_ -like 'next*' } {", "                'next3' { [TvKeys]::TypeBurst(`"chaof banj``rddi hocj``rveef nhaf``r`"); `$text = U 'ch\u00e0o b\u1ea1n/\u0111i h\u1ecdc/v\u1ec1 nh\u00e0'; break }`n                { `$_ -like 'next*' } {")
$n = $n.Replace("`$count = if (`$case -like 'next*') { 2 }", "`$count = if (`$case -eq 'next3') { 3 } elseif (`$case -like 'next*') { 2 }")
if ($n -notlike '*) * 8*' -or $n -notlike "*'next3') { 3 }*" -or $n -notlike "*'next3' { *" -or $n -notlike "*'plain/next3'*") { throw 'marker2' }
Set-Content $t $n -Encoding utf8
$ErrorActionPreference = 'Continue'
$log = Join-Path $env:RUNNER_TEMP 'typing.log'
powershell -NoProfile -ExecutionPolicy Bypass -File $t -Dir $dir *> $log
Write-Host "typing rc=$LASTEXITCODE mode=$env:MODE"
Get-Content $log | Where-Object { $_ -match 'PASS|FAIL|SKIP|cham|mo lai|dung \d+ ms|Exception|error|At ' } | ForEach-Object { "$_" }
Write-Host '=== cuoi'; Get-Content $log -Tail 40
Write-Host '=== do'; $k = (Select-String -Path $log -Pattern '^FAIL' | Select-Object -First 1).LineNumber; if ($k) { Get-Content $log | Select-Object -Skip ($k - 3) -First 140 }
