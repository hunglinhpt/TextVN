# Doi chung: Firefox mo cung trang, KHONG co TextVN tren may.
param([int]$N, [string]$Sync)
$page = ([uri](Resolve-Path 'installer\windows\tests\chat-page.html').Path).AbsoluteUri
$prof = Join-Path $env:TEMP ('ff-' + [guid]::NewGuid().ToString('N'))
for ($i = 0; $i -lt $N; $i++) {
  if ($i % 6 -eq 0) { $prof = Join-Path $env:TEMP ('ff-' + [guid]::NewGuid().ToString('N')); New-Item -ItemType Directory $prof | Out-Null }
  $js = 'user_pref("browser.aboutwelcome.enabled", false);', 'user_pref("browser.shell.checkDefaultBrowser", false);', 'user_pref("browser.startup.homepage_override.mstone", "ignore");', 'user_pref("browser.sessionstore.resume_from_crash", false);', 'user_pref("datareporting.policy.dataSubmissionEnabled", false);', 'user_pref("termsofuse.bypassNotification", true);', 'user_pref("toolkit.startup.max_resumed_crashes", -1);', 'user_pref("toolkit.telemetry.reportingpolicy.firstRun", false);'
  if ($Sync -ne '') { $js += "user_pref(`"toolkit.storage.synchronous`", $Sync);" }
  Set-Content (Join-Path $prof 'user.js') $js -Encoding ASCII
  Start-Process "$env:ProgramFiles\Mozilla Firefox\firefox.exe" -ArgumentList '-no-remote', '-profile', "`"$prof`"", '-new-window', $page
  Start-Sleep -Seconds 14
  Get-Process firefox -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 } | ForEach-Object { Stop-Process -Id $_.Id -Force }
  Start-Sleep -Milliseconds 700
}
