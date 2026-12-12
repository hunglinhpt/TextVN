$ErrorActionPreference = 'Continue'
[Environment]::OSVersion.Version.ToString()
(Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion').DisplayVersion
gh release download v0.2.117 -R hunglinhpt/TextVN -p 'TextVN-portable-0.2.117-windows-x64-*.zip' -D C:\dl
$zip = Get-ChildItem C:\dl\*.zip | Select-Object -First 1
Expand-Archive $zip.FullName C:\tvx -Force
icacls C:\tvx /grant '*S-1-5-32-545:(OI)(CI)RX' /T | Out-Null
$cli = 'C:\tvx\textvn-cli.exe'; $dll = 'C:\tvx\textvn-tsf.dll'
$tip = '{6F2B9C31-8E47-4D2A-9C84-1D5A3E70F9B8}'
$log = Join-Path $env:LOCALAPPDATA 'TextVN\logs\register.log'

Write-Host '===== A. register bang token THUONG (runas /trustlevel:0x20000) cung tai khoan, cung phien ====='
Set-Content C:\tvx\reg.cmd "@`"$cli`" register --dll `"$dll`" > C:\tvx\reg.out 2>&1`r`n@echo done> C:\tvx\reg.done"
runas /trustlevel:0x20000 "cmd /c C:\tvx\reg.cmd"
for ($i = 0; $i -lt 60 -and -not (Test-Path C:\tvx\reg.done); $i++) { Start-Sleep 1 }
if (Test-Path $log) { Get-Content $log -Encoding UTF8 }
"HKLM TIP=" + (Test-Path "HKLM:\SOFTWARE\Microsoft\CTF\TIP\$tip")
"HKCU TIP=" + (Test-Path "HKCU:\SOFTWARE\Microsoft\CTF\TIP\$tip")
"HKCU COM=" + (Test-Path "HKCU:\Software\Classes\CLSID\$tip\InprocServer32")

Write-Host '===== B. activate (phien tuong tac cua runner) voi CHI dang ky HKCU ====='
& $cli activate; "activate exit=$LASTEXITCODE"
& $cli activate --check; "check exit=$LASTEXITCODE"
Write-Host '===== B2. go that trong Notepad voi CHI dang ky HKCU ====='
Start-Process C:\tvx\TextVN.exe -ArgumentList '--autostart' -WorkingDirectory C:\tvx
Start-Sleep 5
powershell -NoProfile -ExecutionPolicy Bypass -File installer\windows\tests\test-typing.ps1 -Dir C:\tvx
"typing(HKCU only) exit=$LASTEXITCODE"
& C:\tvx\TextVN.exe --stop; Start-Sleep 2

Write-Host '===== C. doi chung: dang ky pham vi may (HKLM) roi activate + go ====='
$pf = 'C:\Program Files\TextVNProbe'; Copy-Item C:\tvx $pf -Recurse -Force
& "$pf\textvn-cli.exe" register --scope machine --dll "$pf\textvn-tsf.dll"; "machine exit=$LASTEXITCODE"
& "$pf\textvn-cli.exe" register --dll "$pf\textvn-tsf.dll"; "user exit=$LASTEXITCODE"
& "$pf\textvn-cli.exe" activate; "activate exit=$LASTEXITCODE"
Start-Process "$pf\TextVN.exe" -ArgumentList '--autostart' -WorkingDirectory $pf
Start-Sleep 5
powershell -NoProfile -ExecutionPolicy Bypass -File installer\windows\tests\test-typing.ps1 -Dir $pf
"typing(HKLM) exit=$LASTEXITCODE"
exit 0
