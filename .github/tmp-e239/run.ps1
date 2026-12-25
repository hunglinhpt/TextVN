$ErrorActionPreference = 'Stop'
$zip = Get-ChildItem rel -Recurse -Filter 'TextVN-portable-*.zip' | Where-Object { $_.Name -notmatch 'arm64|x86' } | Select-Object -First 1
if (-not $zip) { $zip = Get-ChildItem rel -Recurse -Filter 'TextVN-portable-*.zip' | Select-Object -First 1 }
$dir = Join-Path $env:RUNNER_TEMP 'tv'; Expand-Archive $zip.FullName $dir
Copy-Item target\release\textvn_win_tsf.dll (Join-Path $dir 'textvn-tsf.dll') -Force
Copy-Item target\release\textvn_win_tsf.pdb $dir -Force
$t = 'installer\windows\tests\test-typing.ps1'
$src = (Get-Content $t -Raw -Encoding UTF8) -replace "`r`n", "`n"
$a = $src.IndexOf('foreach ($a in $apps) {'); $b = $src.IndexOf('# AS-TSF (E212')
if ($a -lt 0 -or $b -lt $a) { throw 'marker1' }
$src = $src.Substring(0, $a) + "`$apps = @(`$apps | Where-Object { `$_.Name -eq 'notepad' })`n" + $src.Substring($b)
$a = $src.IndexOf('# EMO-TSF (E221'); $b = $src.IndexOf('# CH-TSF (E219, E170, E175')
if ($a -lt 0 -or $b -lt $a) { throw 'marker2' }
$src = $src.Substring(0, $a) + $src.Substring($b)
$as = "'alt', 'click', 'space', 'inert', 'esc', 'recall', 'undo', 'away', 'am'"
$n = $src.Replace("in $as)", "in (@('away', 'alt', 'away', 'esc', 'away') * [int]`$env:AS_N))").Replace("`$_.Exe -and (Test-Path `$_.Exe) }", "`$_.Name -eq 'firefox' }`n    `$browsers = @(`$browsers) * [int]`$env:FF_N").Replace("'refocus/next200', 'ck/next', 'pm/next', 'pm/multi')", "'refocus/next200')")
if ($n -notlike '*AS_N*' -or $n -notlike '*FF_N*') { throw 'marker3' }
$g = $n.Replace("            if (-not `$ok) { `$script:fail++ }`n            Write-Host", "            if (-not `$ok) { `$script:fail++; [uint32]`$fp = 0; [void][TvKeys]::GetWindowThreadProcessId(`$win, [ref]`$fp); Set-Content (Join-Path `$env:TV_W `"want-`$fp`") x; Start-Sleep -Milliseconds 2500 }`n            Write-Host")
if ($g -eq $n) { throw 'marker4' }
$n = $g
Set-Content $t $n -Encoding utf8
$w = Join-Path $env:RUNNER_TEMP 'w'; New-Item -ItemType Directory -Force $w | Out-Null
$env:TV_W = $w
$ErrorActionPreference = 'Continue'
$p = Start-Process powershell -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File',(Resolve-Path '.github\tmp-e239\watch.ps1').Path,'-Out',$w -PassThru -WindowStyle Hidden
if ($env:STRESS) { $st = Start-Process powershell -PassThru -WindowStyle Hidden -ArgumentList '-NoProfile','-Command',"`$b = New-Object byte[] 8388608; while (1) { `$f = [IO.File]::Create((Join-Path `$env:TEMP 'stress.bin')); for (`$i=0; `$i -lt 60; `$i++) { `$f.Write(`$b,0,`$b.Length); `$f.Flush(`$true) }; `$f.Close() }" }
if ($env:NO_TV) { powershell -NoProfile -ExecutionPolicy Bypass -File .github\tmp-e239\ff.ps1 -N 45 -Sync "$env:FF_SYNC" *> "$w\typing.log" }
else { powershell -NoProfile -ExecutionPolicy Bypass -File $t -Dir $dir *> "$w\typing.log" }
if ($st) { Stop-Process -Id $st.Id -Force }
Write-Host "typing rc=$LASTEXITCODE"
Get-Content "$w\typing.log" -Encoding UTF8 | Where-Object { $_ -match 'PASS|FAIL|SKIP|cham|mo lai|Exception' } | Group-Object | ForEach-Object { "$($_.Count) $($_.Name)" } | Select-Object -First 80
Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue
Write-Host '=== watch'; if (Test-Path "$w\watch.log") { Get-Content "$w\watch.log" }
$cdb = "${env:ProgramFiles(x86)}\Windows Kits\10\Debuggers\x64\cdb.exe"
Write-Host "cdb=$(Test-Path $cdb)"
$dumps = @(Get-ChildItem $w -Filter *.dmp | Sort-Object LastWriteTime)
if ($dumps -and (Test-Path $cdb)) {
  $env:_NT_SYMBOL_PATH = "srv*$env:RUNNER_TEMP\sym*https://msdl.microsoft.com/download/symbols*https://symbols.mozilla.org/;$dir"
  foreach ($d in $dumps) {
    if ($d.Name -match '^s\d+c') { continue }
    Write-Host "=== $($d.Name)"
    $cmd = if ($d.Name -match '^[sf]\d+p') { '.lines -e; ~*kc 22; q' } elseif ($d.Name -match '^s[12]a') { '.lines -e; ~0kn 90; ~*kc 16; q' } else { '.lines -e; ~0kn 90; q' }
    & $cdb -z $d.FullName -c $cmd 2>&1 | Select-Object -Skip 25 | Select-Object -First 1600 | ForEach-Object { "$_" }
  }
}
Write-Host '=== ca do'; $tl = @(Get-Content "$w\typing.log" -Encoding UTF8)
for ($k = 0; $k -lt $tl.Count; $k++) { if ($tl[$k] -match '^FAIL') { $tl[[Math]::Max(0,$k-3)..[Math]::Min($tl.Count-1,$k+60)] } }
Write-Host '=== typing loi'; Get-Content "$w\typing.log" -Encoding UTF8 -Tail 1500 | Select-String 'slow|assist show|click away' | Select-Object -Last 100
