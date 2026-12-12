$ErrorActionPreference = 'Continue'
gh release download v0.2.117 -R hunglinhpt/TextVN -p 'TextVN-portable-0.2.117-windows-x64-*.zip' -D C:\dl
$zip = Get-ChildItem C:\dl\*.zip | Select-Object -First 1
Expand-Archive $zip.FullName C:\tvx -Force
$root = (Get-ChildItem C:\tvx -Recurse -Filter textvn-cli.exe | Select-Object -First 1).DirectoryName
Write-Host "root=$root"
# Cho user thuong doc/ghi thu muc goi
icacls $root /grant "Users:(OI)(CI)RX" /T | Out-Null

$probeCs = @'
using System; using System.Runtime.InteropServices; using System.Text;
[StructLayout(LayoutKind.Sequential)] public struct TFP { public uint type; public ushort lang; public Guid clsid; public Guid prof; public Guid catid; public IntPtr hklSub; public uint caps; public IntPtr hkl; public uint flags; }
[ComImport, Guid("71c6e74d-0f28-11d8-a82a-00065b84435c"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
public interface IEnumP { [PreserveSig] int Clone(out IntPtr e); [PreserveSig] int Next(uint n, out TFP p, out uint f); }
[ComImport, Guid("71c6e74c-0f28-11d8-a82a-00065b84435c"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
public interface IMgr { [PreserveSig] int ActivateProfile(uint t, ushort l, ref Guid c, ref Guid p, IntPtr hkl, uint f);
 [PreserveSig] int DeactivateProfile(uint t, ushort l, ref Guid c, ref Guid p, IntPtr hkl, uint f);
 [PreserveSig] int GetProfile(uint t, ushort l, ref Guid c, ref Guid p, IntPtr hkl, out TFP o);
 [PreserveSig] int EnumProfiles(ushort l, out IEnumP e); }
public static class P { public static string Run(ushort lang) {
  var mgr = (IMgr)Activator.CreateInstance(Type.GetTypeFromCLSID(new Guid("33C53A50-F456-4884-B049-85FD643ECFED")));
  Guid tv = new Guid("6F2B9C31-8E47-4D2A-9C84-1D5A3E70F9B8");
  IEnumP e; int hr = mgr.EnumProfiles(lang, out e);
  var sb = new StringBuilder(String.Format("EnumProfiles(0x{0:X4}) hr=0x{1:X8}:", lang, hr));
  if (hr != 0) return sb.ToString();
  int n = 0; bool found = false; TFP p; uint f;
  while (e.Next(1, out p, out f) == 0 && f == 1) { n++; if (p.clsid == tv) { found = true; sb.AppendFormat(" TEXTVN(lang=0x{0:X4} flags=0x{1:X})", p.lang, p.flags); } }
  sb.AppendFormat(" tong={0} textvn={1}", n, found); return sb.ToString(); } }
'@
Set-Content C:\tvx\probe.cs $probeCs
$probePs = @'
Add-Type -Path C:\tvx\probe.cs
"whoami=" + (whoami) + " admin=" + ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
[P]::Run(0x042A); [P]::Run(0x0409); [P]::Run(0)
"HKLM TIP=" + (Test-Path 'HKLM:\SOFTWARE\Microsoft\CTF\TIP\{6F2B9C31-8E47-4D2A-9C84-1D5A3E70F9B8}')
"HKCU TIP=" + (Test-Path 'HKCU:\SOFTWARE\Microsoft\CTF\TIP\{6F2B9C31-8E47-4D2A-9C84-1D5A3E70F9B8}')
'@
Set-Content C:\tvx\probe.ps1 $probePs
icacls C:\tvx /grant "Users:(OI)(CI)RX" /T | Out-Null

$pw = 'Tv!' + [guid]::NewGuid().ToString('N').Substring(0,12) + 'aA1'
New-LocalUser -Name tvstd -Password (ConvertTo-SecureString $pw -AsPlainText -Force) -PasswordNeverExpires | Out-Null
Add-LocalGroupMember -Group Users -Member tvstd -ErrorAction SilentlyContinue
Get-LocalUser tvstd | Format-List Name,Enabled
$cred = New-Object PSCredential('tvstd', (ConvertTo-SecureString $pw -AsPlainText -Force))

function AsStd($file, $argList, $tag) {
  $out = "C:\tvx\$tag.out"; $err = "C:\tvx\$tag.err"
  New-Item -ItemType File $out -Force | Out-Null; New-Item -ItemType File $err -Force | Out-Null
  icacls $out /grant "tvstd:F" | Out-Null; icacls $err /grant "tvstd:F" | Out-Null
  $p = Start-Process -FilePath $file -ArgumentList $argList -Credential $cred -LoadUserProfile -Wait -PassThru -WorkingDirectory C:\tvx -RedirectStandardOutput $out -RedirectStandardError $err
  Write-Host "----- [$tag] exit=$($p.ExitCode)"
  Get-Content $out; Get-Content $err
}
$cli = Join-Path $root 'textvn-cli.exe'; $dll = Join-Path $root 'textvn-tsf.dll'
Write-Host "===== 1. User THUONG: register portable (HKCU) ====="
AsStd $cli @('register','--dll',"`"$dll`"") 'std-register'
Get-Content C:\Users\tvstd\AppData\Local\TextVN\logs\*.log -ErrorAction SilentlyContinue
AsStd 'powershell.exe' @('-NoProfile','-ExecutionPolicy','Bypass','-File','C:\tvx\probe.ps1') 'std-probe'
Write-Host "===== 2. Admin (runner): probe cung TIP (chi co HKCU cua tvstd) ====="
powershell -NoProfile -ExecutionPolicy Bypass -File C:\tvx\probe.ps1
Write-Host "===== 3. Admin dang ky pham vi may (HKLM) roi user thuong probe lai ====="
$pf = 'C:\Program Files\TextVNProbe'; Copy-Item $root $pf -Recurse -Force
& (Join-Path $pf 'textvn-cli.exe') register --scope machine --dll (Join-Path $pf 'textvn-tsf.dll')
Write-Host "machine exit=$LASTEXITCODE"
powershell -NoProfile -ExecutionPolicy Bypass -File C:\tvx\probe.ps1
AsStd 'powershell.exe' @('-NoProfile','-ExecutionPolicy','Bypass','-File','C:\tvx\probe.ps1') 'std-probe-after-hklm'
AsStd $cli @('activate') 'std-activate-after-hklm'
