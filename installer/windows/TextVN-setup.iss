; SPDX-License-Identifier: GPL-3.0-or-later
; Script dong goi bo cai dat TextVN cho Windows bang Inno Setup 6 (WIN-054 / P1-4 §4).
; Ho tro cai dat linh hoat:
; TSF RegisterProfile/RegisterCategory can HKLM: cai machine mot lan, sau do
; bat profile trong user session. CLI elevated chi duoc chay tu Program Files.

; Ten/publisher ARP: ghi de duoc bang /D khi build de khop TUNG CHU voi Partner
; Center (STO-03 / B13f). Mac dinh la gia tri da dung tu 0.2.18; neu ten san pham
; tren Partner Center khac (vi du "TextVN - Bo go tieng Viet") thi build lai:
;   ISCC.exe /DMyAppName="Ten that" /DMyAppPublisher="Nha phat hanh that" ...
#ifndef MyAppName
  #define MyAppName "TextVN"
#endif
; Version: build-release.ps1 / build_installer.ps1 truyen /DMyAppVersion=<ver>
; (doc tu Cargo.toml). #ifndef de /D cua ISCC thang - #define tinh se de tham so
; va ket version cu (review R3 blocker 1). Fallback duoi day duoc gate
; `cargo xtask check-version-sync` giu khop Cargo.toml.
#ifndef MyAppVersion
  #define MyAppVersion "0.2.129"
#endif
; Publisher ARP PHAI khop TUNG CHU voi "Publisher display name" tren Partner
; Center. Lich su 7 vong (B13f/STO-03/B18) — chu tai khoan TIM DUOC dung trang
; trong account va CHINH SUA ngay tai do 2026-10-05:
;   0.2.16-0.2.20: "LinhBH.CoM"  -> chuoi DUNG, nhung cac vong do thua vi ly do
;                  khac (0.2.16 exit 10, 0.2.18 admin=740, 0.2.19 bay B13g
;                  "no changes") — khong phai vi chuoi sai
;   0.2.21:        "Linh βùi"    -> SAI (doc nham font: B U+0042 nhu β U+03B2)
;   0.2.22:        "Linh Bui"    -> SAI (suy dien tu lan doc sai thu hai)
;   0.2.23:        "LinhBH.CoM"  -> DUNG, xac nhan tu nguon su that
; Bai hoc B18 them: gia tri Publisher display name nam o trang KHAC voi nhung
; gi hien o overview/certificate — phai vao Account settings -> Publisher info
; va dump codepoint truoc khi tin bat ky chuoi nao.
#ifndef MyAppPublisher
  #define MyAppPublisher "LinhBH.CoM"
#endif
#define MyAppURL "https://github.com/hunglinhpt/TextVN"
#define MyAppExeName "TextVN.exe"

[Setup]
AppId={{9C5E4A7D-092E-4D23-9F93-87B75F3FA7B3}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
; ARP DisplayName = ĐÚNG tên sản phẩm trên Partner Center (validator đối chiếu từng chữ).
AppVerName={#MyAppName}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}
AppUpdatesURL={#MyAppURL}
; Vòng 11 (rà từng dòng lần 3) — 3 khe hở còn lại phía gói, đóng hết:
; 1) UninstallDisplayIcon: trước đây entry ARP THIẾU value `DisplayIcon` —
;    checker nào tra DisplayIcon (icon trong Programs and Features) sẽ thấy
;    entry "không hoàn chỉnh". Giờ trỏ vào exe chính.
UninstallDisplayIcon={app}\{#MyAppExeName}
; 2) VersionInfoTextVersion: trước đây chuỗi FileVersion của setup.exe TRỐNG
;    (chỉ có số) — checker đọc metadata file sẽ thấy FileVersion rỗng. Giờ đầy đủ.
VersionInfoTextVersion={#MyAppVersion}
; 3) SetupLogging: ghi log cài đặt vào %TEMP% — nếu validation lại fail và chủ
;    repo mở ticket với Microsoft, log trên VM của họ là bằng chứng duy nhất
;    ta có thể yêu cầu. Không ảnh hưởng thời gian cài (file text vài chục KB).
SetupLogging=yes
; Icon wizard cài đặt/uninstaller (trước đây dùng icon mặc định của Inno Setup)
SetupIconFile=..\..\tray\resources\textvn.ico
DefaultDirName={autopf}\{#MyAppName}
DisableDirPage=yes
UsePreviousAppDir=no
DefaultGroupName={#MyAppName}
AllowNoIcons=yes
LicenseFile=..\..\LICENSE
OutputDir=..\..\dist
; OutputSuffix cho phep build BIEN THE canh nhau ma khong ghi de (vi du
; ISCC /DOutputSuffix="-machine" -> TextVN-setup-<ver>-windows-x64-machine.exe).
#ifndef OutputSuffix
  #define OutputSuffix ""
#endif
#ifndef TargetArch
  #define TargetArch "x64"
#endif
#if TargetArch == "multi"
OutputBaseFilename=TextVN-setup-{#MyAppVersion}-windows{#OutputSuffix}
ArchitecturesAllowed=x64compatible arm64
ArchitecturesInstallIn64BitMode=x64compatible arm64
#elif TargetArch == "arm64"
OutputBaseFilename=TextVN-setup-{#MyAppVersion}-windows-arm64{#OutputSuffix}
ArchitecturesAllowed=arm64
ArchitecturesInstallIn64BitMode=arm64
#else
OutputBaseFilename=TextVN-setup-{#MyAppVersion}-windows-{#TargetArch}{#OutputSuffix}
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
#endif
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern

; MAC DINH = per-user (KHONG elevation): validator cua Store tu dong chay
; installer qua CreateProcess — exe co manifest requireAdministrator fail NGAY
; voi ERROR_ELEVATION_REQUIRED (740) truoc khi cai gi ca → ca 3 check (silent/
; ARP/bundleware) cung do vi KHONG CO LAN CAI NAO dien ra (bat that: exit=2
; trong shell non-elevated 2026-10-04; B13). Per-user chay duoc o moi ngu canh,
; ARP o HKCU — Programs and Features hien thi gop ca hai hive.
;
; BIEN THE MAY (lo trinh 2 cua audit vong 4 / STO-02 — chi dung khi gia thuyet
; "validator chi doc HKLM" duoc xac nhan):
;   ISCC.exe /DMyAppVersion=<ver> /DMachineInstall=1 /DOutputSuffix="-machine" installer\windows\TextVN-setup.iss
; → che do cai MAY: ARP + file o Program Files/HKLM (Inno lo het, khong tu ghi tay).
; ⚠️ DO THAT 2026-10-04: vi PrivilegesRequiredOverridesAllowed=commandline, manifest
; cua CA HAI ban deu la `asInvoker` (Inno tu relaunch elevated bang UAC khi che do
; can quyen admin) — KHONG the phan biet bang cach doc manifest, va trong moi
; truong khong tra loi duoc UAC thi ban may se fail y nhu 0.2.18 (exit=2).
; Vi vay: chi dung ban may khi VM cua Store duoc phep elevate; kiem bang
; `validate-store-package.ps1 -MachineOnly` tren runner elevated (co buoc CI).
#ifdef MachineInstall
PrivilegesRequired=admin
#else
PrivilegesRequired=lowest
#endif
PrivilegesRequiredOverridesAllowed=commandline
; /VERYSILENT van co the bi chan boi dialog chon ngon ngu khi locale cua may
; validator khong khop [Languages] (auto -> hien dialog khi khong tim duoc ngon
; ngu he thong) -> cai khong hoan tat = ca 3 check cua Store do (B13). Cam han:
; khong co dialog nao trong moi truong silent.
ShowLanguageDialog=no
DisableWelcomePage=no

[Languages]
Name: "vietnamese"; MessagesFile: "languages\Vietnamese.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Messages]
; R2-138: DLL bộ gõ nạp vào từng ứng dụng lúc ứng dụng mở — ứng dụng đang chạy giữ
; bản cũ tới khi mở lại (Zalo/VS Code chạy 0.2.45 qua 3 lần nâng cấp, chủ repo tưởng
; tính năng mới hỏng). Nhắc ngay ở trang cuối; tray nhắc thêm một lần (cài im lặng).
vietnamese.FinishedLabel=Quá trình cài đặt [name] đã thành công. Hãy mở lại các ứng dụng đang mở (Zalo, VS Code, Word…) để chúng dùng bộ gõ bản mới.
vietnamese.FinishedLabelNoIcons=Quá trình cài đặt [name] đã thành công. Hãy mở lại các ứng dụng đang mở (Zalo, VS Code, Word…) để chúng dùng bộ gõ bản mới.
english.FinishedLabel=Setup has finished installing [name]. Reopen the applications that are already running (Zalo, VS Code, Word…) so they use the new input method.
english.FinishedLabelNoIcons=Setup has finished installing [name]. Reopen the applications that are already running (Zalo, VS Code, Word…) so they use the new input method.

#ifndef TargetDir
  #if TargetArch == "arm64"
    #define TargetDir "..\..\target\aarch64-pc-windows-msvc\release"
  #else
    #define TargetDir "..\..\target\x86_64-pc-windows-msvc\release"
  #endif
#endif
#ifndef TargetDirArm64
  #define TargetDirArm64 "..\..\target\aarch64-pc-windows-msvc\release"
#endif

[InstallDelete]
; R2-130 (chu repo 2026-10-26: "truoc khi cai ban moi phai quet ban cu va go sach"):
; nang cap TAI CHO (cung pham vi) don sach phan cua ban cu truoc khi chep ban moi -
; du lieu/tai nguyen chep lai tron goi (file da doi ten/da bo cua ban cu khong con
; sot, ke ca tu dien GPL-2.0-only data\assist\*.dic ngung phat hanh - Fassist-98),
; file chuong trinh da ngung phat hanh. KHONG chay trinh go cua ban cu CUNG pham vi:
; no huy dang ky bo go + tra Ctrl+Shift, ma cai im lang khong dang ky lai -> mat bo
; go toi khi tray tu dang ky. Cau hinh nguoi dung o %APPDATA% giu nguyen.
Type: filesandordirs; Name: "{app}\data"
Type: filesandordirs; Name: "{app}\resources"
; textvn_ffi.dll: ban <= 0.2.0 (FFI tach DLL, nay link tinh vao TIP/CLI).
Type: files; Name: "{app}\textvn_ffi.dll"
#ifndef IncludeCompatibilityHook
; Ban co goi hook tuong thich: bo goi nay khong con thi khong de file cu chay lai.
Type: files; Name: "{app}\textvn-hook.exe"
#endif

[UninstallDelete]
; DLL cũ bị rename khi nâng cấp (RenameLockedTsfDll) — dọn cùng uninstaller;
; file còn bị nạp Windows sẽ tự xoá sau khi các tiến trình nhả (sau đăng xuất).
Type: files; Name: "{app}\textvn-tsf.dll.old-*"
Type: files; Name: "{app}\textvn-tsf-arm64.dll.old-*"
Type: files; Name: "{app}\textvn-tsf-x64.dll.old-*"
Type: files; Name: "{app}\textvn-tsf-x86.dll.old-*"
Type: files; Name: "{app}\TextVN.exe.old-*"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "autostart"; Description: "Tu dong khoi dong TextVN cung Windows"; GroupDescription: "Tuy chon khoi dong:"; Flags: checkedonce
; Windows mac dinh dung Ctrl+Shift de doi bo cuc ban phim - trung phim chuyen V/E (tray/src/hotkey.rs).
Name: "freectrlshift"; Description: "Danh Ctrl + Shift cho TextVN (tat phim Ctrl + Shift doi ban phim cua Windows)"; GroupDescription: "Phim chuyen tieng Viet:"; Flags: checkedonce

[Files]
#if TargetArch == "arm64"
; ARM-W4: Windows ARM64 (TSF-only) — forwarder ARM64X + 3 DLL companion + tray/CLI ARM64 native.
Source: "{#TargetDir}\TextVN.exe"; DestDir: "{app}"; Flags: ignoreversion; DestName: "TextVN.exe"
Source: "{#TargetDir}\textvn-cli.exe"; DestDir: "{app}"; Flags: ignoreversion; DestName: "textvn-cli.exe"
Source: "{#TargetDir}\textvn-tsf.dll"; DestDir: "{app}"; Flags: ignoreversion; DestName: "textvn-tsf.dll"
Source: "{#TargetDir}\textvn-tsf-arm64.dll"; DestDir: "{app}"; Flags: ignoreversion; DestName: "textvn-tsf-arm64.dll"
Source: "{#TargetDir}\textvn-tsf-x64.dll"; DestDir: "{app}"; Flags: ignoreversion; DestName: "textvn-tsf-x64.dll"
Source: "{#TargetDir}\textvn-tsf-x86.dll"; DestDir: "{app}"; Flags: ignoreversion; DestName: "textvn-tsf-x86.dll"
#elif TargetArch == "multi"
Source: "{#TargetDirArm64}\TextVN.exe"; DestDir: "{app}"; Flags: ignoreversion; DestName: "TextVN.exe"; Check: IsArm64Arch
Source: "{#TargetDirArm64}\textvn-cli.exe"; DestDir: "{app}"; Flags: ignoreversion; DestName: "textvn-cli.exe"; Check: IsArm64Arch
Source: "{#TargetDirArm64}\textvn-tsf.dll"; DestDir: "{app}"; Flags: ignoreversion; DestName: "textvn-tsf.dll"; Check: IsArm64Arch
Source: "{#TargetDirArm64}\textvn-tsf-arm64.dll"; DestDir: "{app}"; Flags: ignoreversion; DestName: "textvn-tsf-arm64.dll"; Check: IsArm64Arch
Source: "{#TargetDirArm64}\textvn-tsf-x64.dll"; DestDir: "{app}"; Flags: ignoreversion; DestName: "textvn-tsf-x64.dll"; Check: IsArm64Arch
Source: "{#TargetDirArm64}\textvn-tsf-x86.dll"; DestDir: "{app}"; Flags: ignoreversion; DestName: "textvn-tsf-x86.dll"; Check: IsArm64Arch
Source: "{#TargetDir}\TextVN.exe"; DestDir: "{app}"; Flags: ignoreversion; DestName: "TextVN.exe"; Check: not IsArm64Arch
Source: "{#TargetDir}\textvn-cli.exe"; DestDir: "{app}"; Flags: ignoreversion; DestName: "textvn-cli.exe"; Check: not IsArm64Arch
Source: "{#TargetDir}\textvn_win_tsf.dll"; DestDir: "{app}"; Flags: ignoreversion; DestName: "textvn-tsf.dll"; Check: not IsArm64Arch
Source: "{#TargetDir}\textvn-tsf-x86.dll"; DestDir: "{app}"; Flags: ignoreversion; DestName: "textvn-tsf-x86.dll"; Check: not IsArm64Arch
#else
Source: "{#TargetDir}\TextVN.exe"; DestDir: "{app}"; Flags: ignoreversion; DestName: "TextVN.exe"
#ifdef IncludeCompatibilityHook
Source: "{#TargetDir}\textvn-hook.exe"; DestDir: "{app}"; Flags: ignoreversion; DestName: "textvn-hook.exe"
#endif
Source: "{#TargetDir}\textvn-cli.exe"; DestDir: "{app}"; Flags: ignoreversion; DestName: "textvn-cli.exe"
Source: "{#TargetDir}\textvn_win_tsf.dll"; DestDir: "{app}"; Flags: ignoreversion; DestName: "textvn-tsf.dll"
; Vong 14 (Zalo 32-bit): TIP DLL x86 cho app WOW64 — build-release copy vao
; TargetDir voi ten textvn-tsf-x86.dll; register ghi mirror COM/CTF 32-bit view.
Source: "{#TargetDir}\textvn-tsf-x86.dll"; DestDir: "{app}"; Flags: ignoreversion; DestName: "textvn-tsf-x86.dll"
#endif
Source: "..\..\tray\resources\*"; DestDir: "{app}\resources"; Flags: ignoreversion recursesubdirs createallsubdirs
; Tu dien hunspell-vi (data/assist/*.dic) KHONG phat hanh: license nguon "GNU GPL"
; khong ro "or later" => GPL-2.0-only se khong tuong thich GPL-3.0 (Fassist-98, ADR-014).
; v1 dung spellchecker cua he dieu hanh (ADR-012 / D33).
Source: "..\..\data\*"; DestDir: "{app}\data"; Excludes: "assist\*.dic"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\CHANGELOG.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{group}\Kiem tra he thong (TextVN Doctor)"; Filename: "{app}\textvn-cli.exe"; Parameters: "doctor --pause"
Name: "{group}\{cm:UninstallProgram,{#MyAppName}}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Registry]
Root: HKA; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "{#MyAppName}"; ValueData: """{app}\{#MyAppExeName}"" --autostart"; Flags: uninsdeletevalue; Tasks: autostart

[Run]
Filename: "{app}\textvn-cli.exe"; Parameters: "config init"; Flags: runhidden runasoriginaluser skipifsilent
; KHONG skipifsilent: tu CR-17 tray khong tu "danh Ctrl + Shift" khi la ban Inno
; (de bo cai quyet dinh) -> cai im lang (Store /VERYSILENT, nang cap im lang) ma
; bo qua dong nay thi Ctrl + Shift trung phim doi bo cuc cua Windows. Task
; checkedonce: cai im lang lan dau = chon; user bo chon o lan cai tay duoc giu.
Filename: "{app}\{#MyAppExeName}"; Parameters: "--free-ctrl-shift"; Flags: runhidden runasoriginaluser; Tasks: freectrlshift
; Dang ky TSF TIP chay trong [Code] (CurStepChanged/ssPostInstall) de dung thu tu:
; machine elevated truoc, user session sau. Khong nang quyen binary o thu muc
; user-writable: path installer duoc khoa o {autopf}\TextVN.
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent; Check: RegistrationSucceeded

[UninstallRun]
; R2-93: chi go dang ky TSF thuoc {app} (hoac mo coi) - ban portable, Store hay ban
; cai o thu muc khac dang dung thi giu nguyen. {app} khong co '\' cuoi.
; R2-99: dung tray KHONG con o day - [UninstallRun] chay SAU usUninstall (luc do tray
; van khoa file); StopTrayBeforeUninstall trong [Code] dung tray truoc moi buoc.
Filename: "{app}\textvn-cli.exe"; Parameters: "unregister --if-owned-by ""{app}"""; Flags: runhidden; RunOnceId: "UnregisterUser"
; Vong 13: bo Check IsAdminInstallMode — may tung co dang ky may (portable
; self-heal B7) thi go per-user cung phai don not HKLM. Khong elevation thi CLI
; fail em (exit 1, log) - vo hai; chay elevated (go ban may, hoac chuot phai
; "Run as administrator") thi don sach. Ghost da bat that: go 0.2.19 con sot
; 27 path chua GUID TIP (Assemblies Default + InputMethodOverride + HKLM).
Filename: "{app}\textvn-cli.exe"; Parameters: "unregister --scope machine --if-owned-by ""{app}"""; Flags: runhidden; RunOnceId: "UnregisterMachine"

[Code]
const
  TipKey = 'SOFTWARE\Microsoft\CTF\TIP\{6F2B9C31-8E47-4D2A-9C84-1D5A3E70F9B8}';
  // Khoa ARP Inno cua chinh AppId (o tren) - HKCU cho ban per-user, HKLM (view
  // 64-bit) cho ban may. Cung AppId nen Inno KHONG tu thay ban o hive con lai.
  ArpKey = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{9C5E4A7D-092E-4D23-9F93-87B75F3FA7B3}_is1';
  RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run';

function CliPath(): String;
begin
  Result := ExpandConstant('{app}\textvn-cli.exe');
end;

var
  RegistrationOK: Boolean;
  StopCode: Integer;

// textvn-tsf.dll dang duoc TSF nap trong cac tien trinh dang chay (explorer,
// Notepad...) — DeleteFile tra code 5 (Access denied) ke ca khi elevated vi
// Windows KHONG cho xoa file co image section, nhung CHO PHÉP RENAME. Doi ten
// file cu thanh .old-<timestamp> truoc khi copy de cho cho file moi (Bao cao
// 0.2.19: "khong replace duoc profile cu textvn-tsf.dll trong Program Files").
// Cac file .old-* duoc don khi uninstall ([UninstallDelete]) va lan nang cap ke.
// Ap dung cho CA textvn-tsf-x86.dll: app 32-bit (Zalo...) nap ban x86, nen
// nang cap khi app do dang mo cung bi file-in-use nhu ban x64.
procedure RenameLockedFile(const FileName: String);
var
  AppDir, OldFile, Backup: String;
  FindRec: TFindRec;
begin
  AppDir := ExpandConstant('{app}');
  OldFile := AppDir + '\' + FileName;
  // Don backup cu truoc (best-effort — co the van bi nap thi de lai, khong fail)
  if FindFirst(OldFile + '.old-*', FindRec) then
  begin
    try
      repeat
        DeleteFile(AppDir + '\' + FindRec.Name);
      until not FindNext(FindRec);
    finally
      FindClose(FindRec);
    end;
  end;
  if FileExists(OldFile) then
  begin
    Backup := OldFile + '.old-' + GetDateTimeString('yyyymmddhhnnss', '-', '-');
    if RenameFile(OldFile, Backup) then
      Log('Renamed locked ' + FileName + ' to ' + Backup)
    else
      Log('Could not rename locked ' + FileName + '; Setup will show the file-in-use dialog if replace fails.');
  end;
end;

procedure RenameLockedTsfDll();
begin
  RenameLockedFile('textvn-tsf.dll');
  RenameLockedFile('textvn-tsf-arm64.dll');
  RenameLockedFile('textvn-tsf-x64.dll');
  RenameLockedFile('textvn-tsf-x86.dll');
end;

function IsArm64Arch(): Boolean;
begin
  Result := (ProcessorArchitecture = paARM64);
end;

var
  WaitIdx: Integer;

// R2-124: TextVN o PHAM VI CON LAI (per-user <-> may). Inno chi nhan ban cung
// hive voi lan cai hien tai, nen cai ban may 0.2.45 de nguyen ban per-user 0.2.33
// (bat that tren may chu repo 2026-10-25): 2 bo file, 2 muc Run (HKCU tro exe cu,
// HKLM tro exe moi) -> tray nao len truoc thang (mutex), tray cu con tu dang ky
// lai COM HKCU (self-heal) de len HKLM -> nguoi dung chay TIP cu, khong co tro ly.
function OtherScopeUninstaller(var UninstExe, Location: String): Boolean;
var
  UninstStr: String;
  Root: Integer;
begin
  Result := False;
  if IsAdminInstallMode then
    Root := HKEY_CURRENT_USER
  else
    Root := HKEY_LOCAL_MACHINE_64;
  if not RegQueryStringValue(Root, ArpKey, 'UninstallString', UninstStr) then
    Exit;
  if not RegQueryStringValue(Root, ArpKey, 'InstallLocation', Location) then
    Location := '';
  UninstExe := RemoveQuotes(UninstStr);
  Result := FileExists(UninstExe);
end;

// Cai MAY: go ban per-user cua chinh tai khoan dang cai (chay uninstaller cua no
// bang token goc, im lang) - uninstaller do tu dung tray cua no, go dang ky TSF
// cua thu muc no va xoa muc Run HKCU tro vao no. Cai PER-USER khi da co ban may:
// khong go duoc ban may (can quyen admin) -> dung lai va huong dan, khong de hai
// ban chay song song. Cai may bang tai khoan admin KHAC (over-the-shoulder) thi
// HKCU o day la cua admin: ban per-user cua user goc do ReplaceOldCopies (UPG-04) go.
function HandleOtherScopeInstall(): String;
var
  UninstExe, Location, RunValue: String;
  Code, I: Integer;
begin
  Result := '';
  if not OtherScopeUninstaller(UninstExe, Location) then
    Exit;
  if not IsAdminInstallMode then
  begin
    Log('R2-130: machine-wide TextVN found at ' + Location);
    // Che do tuong tac: hoi roi go ban may bang quyen quan tri (UAC) - go sach truoc
    // khi cai. Cai im lang khong hoi duoc (khong UAC) -> dung lai, khong de 2 ban.
    if not WizardSilent and
       (SuppressibleMsgBox('May nay da co TextVN cai cho MOI nguoi dung (' + Location + ').' + #13#10#13#10 +
          'Go ban do (can quyen quan tri) roi cai ban moi cho tai khoan nay?' + #13#10 +
          'Chon No de dung lai: hai ban cung luc se chay lan nhau.',
          mbConfirmation, MB_YESNO, IDNO) = IDYES) then
    begin
      if ShellExec('runas', UninstExe, '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART', '',
                   SW_HIDE, ewWaitUntilTerminated, Code) then
      begin
        for I := 0 to 119 do
        begin
          if not RegKeyExists(HKEY_LOCAL_MACHINE_64, ArpKey) then
            Break;
          Sleep(500);
        end;
      end
      else
        Log(Format('R2-130: elevated uninstall of the machine-wide TextVN not started (code %d)', [Code]));
      if not RegKeyExists(HKEY_LOCAL_MACHINE_64, ArpKey) then
      begin
        Log('R2-130: machine-wide TextVN removed before the per-user install');
        Exit;
      end;
    end;
    Log('R2-130: machine-wide TextVN still present - per-user install refused');
    Result := 'TextVN da duoc cai cho MOI nguoi dung tren may nay (' + Location + ').' + #13#10#13#10 +
      'Hai ban TextVN cung luc se chay lan nhau (bo go cu, mat tro ly ngu phap).' + #13#10 +
      'Hay chay bo cai nay voi quyen quan tri (chuot phai > Run as administrator) de nang cap ban do, ' +
      'hoac go ban do trong Settings > Apps truoc roi cai lai.';
    Exit;
  end;
  Log('R2-124: per-user TextVN found at ' + Location + ' - removing it before the machine install');
  if not ExecAsOriginalUser(UninstExe, '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART', '',
                            SW_HIDE, ewWaitUntilTerminated, Code) then
  begin
    Log('R2-124: cannot start the per-user uninstaller');
    Exit;
  end;
  // Uninstaller Inno tu chep ra %TEMP% roi tien trinh goc thoat ngay: cho khoa
  // ARP HKCU bien mat (toi da 30 s) truoc khi chep file ban may.
  for I := 0 to 59 do
  begin
    if not RegKeyExists(HKEY_CURRENT_USER, ArpKey) then
      Break;
    Sleep(500);
  end;
  if RegKeyExists(HKEY_CURRENT_USER, ArpKey) then
    Log(Format('R2-124: per-user uninstaller exit=%d but its ARP entry is still present', [Code]))
  else
    Log(Format('R2-124: per-user TextVN removed (uninstaller exit=%d)', [Code]));
  // Ban per-user cu (<= 0.2.26) chua tu xoa muc Run HKCU tro vao thu muc cua no.
  if (Location <> '') and
     RegQueryStringValue(HKEY_CURRENT_USER, RunKey, 'TextVN', RunValue) and
     (Pos(Lowercase(RemoveBackslashUnlessRoot(Location) + '\'), Lowercase(RunValue)) > 0) then
  begin
    RegDeleteValue(HKEY_CURRENT_USER, RunKey, 'TextVN');
    Log('R2-124: removed stale HKCU Run entry of the per-user install');
  end;
end;

// R2-130: ghi nhan ban CUNG pham vi (nang cap tai cho, [InstallDelete] don phan cu).
procedure LogSameScopeInstall();
var
  Root: Integer;
  Ver, Loc: String;
begin
  if IsAdminInstallMode then
    Root := HKEY_LOCAL_MACHINE_64
  else
    Root := HKEY_CURRENT_USER;
  if RegQueryStringValue(Root, ArpKey, 'DisplayVersion', Ver) then
  begin
    if not RegQueryStringValue(Root, ArpKey, 'InstallLocation', Loc) then
      Loc := '';
    Log('R2-130: previous same-scope TextVN ' + Ver + ' at ' + Loc + ' - clean in-place upgrade');
  end
  else
    Log('R2-130: no previous same-scope TextVN');
end;

// UPG-04 (E244): ban TextVN cu ma Setup khong thay qua khoa ARP cua chinh no: ban Store
// (MSIX, chay tu TextVN-Store), ban giai nen dang duoc dung lam bo go, va ban per-user cua
// tai khoan goc khi IT nhap mat khau admin KHAC (HKCU cua Setup la cua admin do).
// Chay bang token cua NGUOI DUNG GOC: khong bao gio chay elevated mot tep nam trong thu muc
// nguoi dung ghi duoc. Khong dung toi %APPDATA%\TextVN, khong xoa thu muc giai nen.
// Ma thoat = tong cac bit: 1 da go ban per-user, 2 ban per-user con, 4 da go ban Store,
// 8 ban Store con, 16 da thay ban giai nen.
// Lenh KHONG duoc chua dau nhay kep (nam trong -Command "...").
function ReplaceOldCopiesCommand(): String;
var
  App: String;
begin
  App := ExpandConstant('{app}');
  StringChangeEx(App, '''', '''''', True);
  Result :=
    '$ErrorActionPreference=''SilentlyContinue''; $ProgressPreference=''SilentlyContinue''; ' +
    '$x=0; $q=[char]34; $ic=[StringComparison]::OrdinalIgnoreCase; $app=''' + App + '''; ';
  // 1. Ban per-user cua tai khoan goc.
  if IsAdminInstallMode then
    Result := Result +
      '$k=''HKCU:\' + ArpKey + '''; $u=[string](Get-ItemProperty -LiteralPath $k).UninstallString; ' +
      '$u=$u.Trim($q); if($u -and ((Split-Path -Leaf $u) -match ''^unins\d+\.exe$'') -and (Test-Path -LiteralPath $u)){ ' +
      'Start-Process -FilePath $u -ArgumentList ''/VERYSILENT /SUPPRESSMSGBOXES /NORESTART''; ' +
      'for($i=0; ($i -lt 120) -and (Test-Path -LiteralPath $k); $i++){ Start-Sleep -Milliseconds 500 }; ' +
      'if(Test-Path -LiteralPath $k){ $x+=2 } else { $x+=1 } }; ';
  // 2. Ban Store: dung khay, go goi, roi de chinh ban do tu don dang ky (--msix-guard).
  Result := Result +
    '$r=Join-Path $env:LOCALAPPDATA ''Programs\TextVN-Store''; $s=Join-Path $r ''stage.json''; ' +
    'if(Test-Path -LiteralPath $s){ $j=Get-Content -LiteralPath $s -Raw | ConvertFrom-Json; ' +
    'if($j.pfn -and $j.dir -and ([IO.Path]::GetFullPath($j.dir)).StartsWith($r+''\'',$ic)){ ' +
    '$e=Join-Path $j.dir ''TextVN.exe''; $has=Test-Path -LiteralPath $e; ' +
    'if($has){ & $e --stop --if-image-under $r --force | Out-Null }; ' +
    'Get-AppxPackage | Where-Object { $_.PackageFamilyName -eq $j.pfn } | Remove-AppxPackage; ' +
    'if(Get-AppxPackage | Where-Object { $_.PackageFamilyName -eq $j.pfn }){ $x+=8 } else { ' +
    'if($has){ $g=Start-Process -FilePath $e -ArgumentList ''--msix-guard'' -PassThru; [void]$g.WaitForExit(60000) }; $x+=4 } } }; ';
  // 3. Ban giai nen dang la bo go: dung khay cua no, bo muc tu khoi dong tro vao no.
  // Khay chi dang chay ma khong dang ky (R2-93/R2-105) thi khong bi dung. Ban giai nen da
  // xin UAC mot lan thi dang ky tro vao ban chep Program Files\TextVN-PortableTSF, khong
  // con duong dan thu muc giai nen: tim no qua khay dang chay.
  Result := Result +
    '$rk=''HKCU:\' + RunKey + '''; $run=([string](Get-ItemProperty -LiteralPath $rk).TextVN).Trim().TrimStart($q); ' +
    '$tip=([string](Get-ItemProperty -LiteralPath ''HKCU:\Software\Classes\CLSID\{6F2B9C31-8E47-4D2A-9C84-1D5A3E70F9B8}\InprocServer32'').''(default)'').Trim($q); ' +
    '$hk=[string](Get-ItemProperty -LiteralPath ''HKLM:\SOFTWARE\Classes\CLSID\{6F2B9C31-8E47-4D2A-9C84-1D5A3E70F9B8}\InprocServer32'').''(default)''; ' +
    '$c=@($run.Split($q)[0], $tip); if(($tip+$hk) -like ''*\TextVN-PortableTSF\*''){ $c+=@(Get-Process -Name TextVN | ForEach-Object { $_.Path }) }; ' +
    '$old=0; foreach($p in ($c | Select-Object -Unique)){ if(-not $p){ continue }; $d=Split-Path -Parent $p; ' +
    'if((-not $d) -or ($d -eq $app) -or $d.StartsWith($r+''\'',$ic) -or $d.StartsWith($env:ProgramFiles+''\'',$ic)){ continue }; ' +
    '$e=Join-Path $d ''TextVN.exe''; if(Test-Path -LiteralPath $e){ & $e --stop --if-image-under $d --force | Out-Null }; ' +
    'if($run.StartsWith($d+''\'',$ic)){ Remove-ItemProperty -LiteralPath $rk -Name TextVN }; $old=16 }; ' +
    'exit ($x+$old)';
end;

// Cai per-user khong thay dau hieu nao thi khong mo PowerShell (B13: cai im lang per-user
// la chep file thuan). Cai may thi luon hoi: HKCU cua tai khoan goc co the la hive khac.
function OldCopySignFound(): Boolean;
var
  Value, AppPrefix: String;
begin
  Result := True;
  if IsAdminInstallMode then
    Exit;
  if FileExists(ExpandConstant('{localappdata}\Programs\TextVN-Store\stage.json')) then
    Exit;
  AppPrefix := Lowercase(ExpandConstant('{app}') + '\');
  if RegQueryStringValue(HKEY_CURRENT_USER, RunKey, 'TextVN', Value) and
     (Value <> '') and (Pos(AppPrefix, Lowercase(Value)) = 0) then
    Exit;
  if RegQueryStringValue(HKEY_CURRENT_USER,
       'Software\Classes\CLSID\{6F2B9C31-8E47-4D2A-9C84-1D5A3E70F9B8}\InprocServer32', '', Value) and
     (Value <> '') and (Pos(AppPrefix, Lowercase(Value)) = 0) then
    Exit;
  if RegQueryStringValue(HKEY_LOCAL_MACHINE_64,
       'Software\Classes\CLSID\{6F2B9C31-8E47-4D2A-9C84-1D5A3E70F9B8}\InprocServer32', '', Value) and
     (Pos('\textvn-portabletsf\', Lowercase(Value)) > 0) then
    Exit;
  Result := False;
end;

procedure ReplaceOldCopies();
var
  Shell, Params: String;
  Code: Integer;
  Started: Boolean;
begin
  if not OldCopySignFound() then
  begin
    Log('UPG-04: no Store/portable TextVN in use by this account');
    Exit;
  end;
  Shell := ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe');
  Params := '-NoProfile -NonInteractive -ExecutionPolicy Bypass -Command "' + ReplaceOldCopiesCommand() + '"';
  if IsAdminInstallMode then
    Started := ExecAsOriginalUser(Shell, Params, '', SW_HIDE, ewWaitUntilTerminated, Code)
  else
    Started := Exec(Shell, Params, '', SW_HIDE, ewWaitUntilTerminated, Code);
  if Started then
    Log(Format('UPG-04: old copy scan result=%d (1/2 per-user removed/left, 4/8 Store removed/left, 16 portable replaced)', [Code]))
  else
    Log(Format('UPG-04: old copy scan did not start (code %d)', [Code]));
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  // Vong 13: neu mot uninstaller Inno van dang chay (no copy minh ra %TEMP%
  // va tiep tuc xoa file {app} SAU khi tien trinh goc thoat — B16) thi cho
  // toi da 10s truoc khi cai. Cai ngay sau khi go thi delete-in-flight dua
  // nhau voi [Files] → silent cancel → exit 2 (repro 2026-10-05).
  for WaitIdx := 0 to 19 do
  begin
    if FindWindowByClassName('TUninstallProgressForm') = 0 then
      Break;
    Log('Waiting for a running Inno uninstaller to finish...');
    Sleep(500);
  end;
  LogSameScopeInstall();
  Result := HandleOtherScopeInstall();
  if Result <> '' then
    Exit;
  ReplaceOldCopies();
  // Vong 16 (audit A3): dung TRAY DANG CHAY truoc khi chep file — nang cap
  // tai cho la ca pho bien nhat (autostart). Tray van xu ly WM_ENDSESSION cho
  // RestartManager (R2-102).
  // R2-105: CHI tray chay tu {app} (R2-93: ban portable/Store/ban cai o thu muc khac
  // dang dung thi giu nguyen) va --force: tray cua {app} khong tu thoat thi dung
  // cuong buc dung tien trinh do — khong thi file con khoa, nang cap hien hop thoai
  // "file dang dung" hoac huy khi cai im lang. Ban TextVN.exe cu (<= 0.2.27) bo qua
  // co la: dung nhu truoc.
  if FileExists(ExpandConstant('{app}\{#MyAppExeName}')) then
  begin
    Log('Stopping running TextVN tray before upgrade...');
    Exec(ExpandConstant('{app}\{#MyAppExeName}'),
         '--stop --if-image-under "' + ExpandConstant('{app}') + '" --force', '',
         SW_HIDE, ewWaitUntilTerminated, StopCode);
    Log(Format('Tray stop exit code: %d', [StopCode]));
  end;
  RenameLockedTsfDll();
  Result := '';
end;

// Exec CLI elevated chi tu thu muc Program Files co ACL admin. /DIR custom hoac
// previous app dir khong duoc phep doi dich do an toan nay.
function RegisterTextServices(): Boolean;
var
  ResultCode: Integer;
begin
  // R2-111: cung cong thuc voi DefaultDirName ({autopf}\{#MyAppName}) — so voi chuoi
  // cung 'TextVN' thi build voi /DMyAppName khac (STO-03) luon bi tu choi dang ky.
  if CompareText(ExpandConstant('{app}'), ExpandConstant('{autopf}\{#MyAppName}')) <> 0 then
  begin
    Log('TextVN refused elevated TSF registration outside Program Files.');
    Result := False;
    Exit;
  end;
  // Cai PER-USER ({autopf} = %LOCALAPPDATA%\Programs, khong elevation): goi truc
  // tiep Exec (khong can ExecAsOriginalUser — tren Win10/11 Enterprise khi GPO
  // han che token handoff, ExecAsOriginalUser co the fail du installer da chay o
  // dung ngu canh user; E66).
  if not IsAdminInstallMode then
  begin
    ResultCode := -1;
    Result := Exec(CliPath(), 'register --dll "' + ExpandConstant('{app}\textvn-tsf.dll') + '"', '',
                   SW_HIDE, ewWaitUntilTerminated, ResultCode) and (ResultCode = 0);
    if not Result then
      Log(Format('TextVN per-user TSF registration failed (exit code %d).', [ResultCode]));
    Exit;
  end;
  ResultCode := -1;
  Result := Exec(CliPath(), 'register --scope machine --dll "' + ExpandConstant('{app}\textvn-tsf.dll') + '"', '',
                 SW_HIDE, ewWaitUntilTerminated, ResultCode) and (ResultCode = 0);
  if not Result then
  begin
    Log(Format('TextVN machine TSF registration failed (exit code %d).', [ResultCode]));
    Exit;
  end;
  // E66: tren Win10/11 Enterprise khi IT Admin nhap UAC cho user thuong (over-the-shoulder)
  // hoac trien khai SCCM/Intune, buoc machine HKLM da thanh cong 100%, nhung ExecAsOriginalUser
  // co the khong kich hoat duoc ngay trong token cua user. Ghi log canh bao va van cho mo
  // TextVN.exe de tray tu kich hoat user profile ngay luc khoi dong (R2-25).
  ResultCode := -1;
  if not (ExecAsOriginalUser(CliPath(), 'register --dll "' + ExpandConstant('{app}\textvn-tsf.dll') + '"', '',
                             SW_HIDE, ewWaitUntilTerminated, ResultCode) and (ResultCode = 0)) then
    Log(Format('WARN (E66): machine TSF registration succeeded, but ExecAsOriginalUser activation returned %d; TextVN tray will complete per-user activation on first launch.', [ResultCode]));
  Result := True;
end;

// E225: cai im lang ban ca may dang co quyen quan tri thi dang ky HKLM ngay. Neu chi cho
// app tu dang ky per-user o lan mo dau, Windows 11 moi tu choi kich hoat; tai khoan thuong
// khong tu nang quyen duoc va tai khoan da tung duoc hoi UAC (uac_prompt_done) khong duoc
// hoi lai. Khong kich hoat cho tai khoan nao o day (co the dang chay bang SYSTEM), va loi
// chi ghi log: ma thoat van 0 (B13).
procedure RegisterMachineSilently();
var
  ResultCode: Integer;
begin
  if CompareText(ExpandConstant('{app}'), ExpandConstant('{autopf}\{#MyAppName}')) <> 0 then
  begin
    Log('E225: skip machine TSF registration outside Program Files.');
    Exit;
  end;
  ResultCode := -1;
  if Exec(CliPath(), 'register --scope machine --dll "' + ExpandConstant('{app}\textvn-tsf.dll') + '"', '',
          SW_HIDE, ewWaitUntilTerminated, ResultCode) and (ResultCode = 0) then
    Log('E225: silent machine TSF registration OK.')
  else
    Log(Format('E225: silent machine TSF registration failed (exit code %d); app retries on first run.', [ResultCode]));
end;

function RegistrationSucceeded(): Boolean;
begin
  Result := RegistrationOK;
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
  begin
    // R2-98: tray ghi %APPDATA%\TextVN\autostart_disabled khi tai khoan bo chon "Khoi
    // dong cung Windows" ma muc Run nam o HKLM. Cai lai va chon task autostart = muon
    // bat lai -> bo marker cua tai khoan dang cai (tai khoan khac giu lua chon rieng).
    if WizardIsTaskSelected('autostart') then
      DeleteFile(ExpandConstant('{userappdata}\TextVN\autostart_disabled'));
    if WizardSilent then
    begin
      // Silent PER-USER (luong Store) = PURE FILE COPY: khong go API TSF trong
      // phien khong-interactive cua validator (co the tre -> timeout -> ca 3 check
      // cua Store do cung luc, B13). App tu dang ky o lan chay dau — 0.2.16:
      // tray tu de nghi UAC mot lan neu Windows tu choi per-user.
      if IsAdminInstallMode then
        RegisterMachineSilently()
      else
        Log('Silent install: skip TSF registration; app self-registers on first run.');
      RegistrationOK := True;
    end
    else
    begin
      RegistrationOK := RegisterTextServices();
      if not RegistrationOK then
      begin
        Log('TextVN was installed but not started because TSF registration did not complete.');
        // Cai im lang: bao loi qua exit code (GetCustomSetupExitCode ben duoi).
        // Inno Setup khong co 'SetErrorFlag' - ban truoc khong compile duoc.
        if not WizardSilent then
          SuppressibleMsgBox('TextVN da duoc chep, nhung Windows tu choi dang ky bo go cho tai khoan nay.' + #13#10#13#10 +
            'TextVN chua duoc mo tu dong. Ban co the mo TextVN -> Bang dieu khien -> Huong dan -> [Cai & bat TSF] de xem nguyen nhan, ' +
            'hoac dung bo cai cho moi nguoi dung TextVN-setup-*-windows-x64-machine.exe (Program Files, HKLM).' + #13#10 +
            'Chi tiet: %LOCALAPPDATA%\TextVN\logs\register.log.',
            mbError, MB_OK, IDOK);
      end;
    end;
  end;
end;

// Event function Inno Setup 6: chi duoc goi khi Setup chay xong va exit code se
// la 0. Tra khac 0 khi dang ky TSF that bai de script/CI cai im lang nhan ra
// "da chep file nhung khong go duoc". 10 nam ngoai dai ma Inno dung san (0..8).
function GetCustomSetupExitCode(): Integer;
begin
  if RegistrationOK then
    Result := 0
  // Silent (luồng Store): LUÔN 0 khi đã chép đủ file — validator của Store coi
  // exit != 0 là "cài thất bại", trong khi app sẽ TỰ đăng ký TSF ở lần chạy
  // đầu (kèm đề nghị UAC một lần nếu Windows từ chối per-user — 0.2.19). Đây
  // là lý do bỏ exit 10 cho silent (sự cố B13).
  else if WizardSilent then
  begin
    Log('TSF registration did not complete; app self-heals on first run.');
    Result := 0;
  end
  else
    Result := 10;
end;

// R2-99: gỡ cài đặt phải dừng tray TRƯỚC mọi bước (yêu cầu chủ repo 2026-10-10) —
// tray còn chạy thì khoá TextVN.exe và DLL TSF, Inno không xoá được và gỡ không
// sạch. [UninstallRun] chạy SAU usUninstall nên quá muộn. `--force`: tray của {app}
// không tự thoát thì dừng cưỡng bức (chỉ đúng tiến trình chạy từ {app}); `--stop`
// chờ tiến trình THOÁT HẲN rồi mới trả về.
procedure StopTrayBeforeUninstall();
var
  ResultCode: Integer;
begin
  if not FileExists(ExpandConstant('{app}\{#MyAppExeName}')) then
    Exit;
  if Exec(ExpandConstant('{app}\{#MyAppExeName}'),
          '--stop --if-image-under "' + ExpandConstant('{app}') + '" --force', '',
          SW_HIDE, ewWaitUntilTerminated, ResultCode) then
    Log('Stop tray before uninstall, exit=' + IntToStr(ResultCode))
  else
    Log('Cannot run TextVN.exe --stop before uninstall');
end;

// DLL bị TSF nạp (image-mapped) trong mọi tiến trình đang mở nên Windows từ chối
// DeleteFile — không thể "tắt TSF" của hệ điều hành (B12). Ở usUninstall (CLI còn
// trên đĩa — R2-29): đổi tên hai DLL thành .old-<ts> rồi gọi CLI (đang elevated) hẹn
// xoá các .old-* qua MoveFileEx(DELAY_UNTIL_REBOOT). KHÔNG hẹn xoá theo tên gốc
// textvn-tsf.dll: gỡ rồi cài lại trước khi khởi động lại thì lần reboot sẽ xoá mất
// DLL của bản vừa cài.
// — CLI dùng API thật với lpNewFileName=NULL, tránh cả vấn đề Pascal Script
// không có kiểu Pointer lẫn RegWriteMultiStringValue (trả String, không phải
// TArrayOfString).
procedure ScheduleCleanupViaCli();
var
  AppDir, Params: String;
  FindRec: TFindRec;
  ResultCode: Integer;
begin
  AppDir := ExpandConstant('{app}');
  if not DirExists(AppDir) then
    Exit;
  RenameLockedTsfDll();
  Params := 'schedule-delete';
  // Thứ tự: các .old-* (gồm hai DLL vừa đổi tên) → thư mục (PFO xử lý tuần tự).
  if FindFirst(AppDir + '\*.old-*', FindRec) then
  begin
    try
      repeat
        Params := Params + ' "' + AppDir + '\' + FindRec.Name + '"';
      until not FindNext(FindRec);
    finally
      FindClose(FindRec);
    end;
  end;
  Params := Params + ' "' + AppDir + '"';
  // B21: WorkingDir PHAI ngoai {app} — tien trinh co CWD nam trong thu muc dang
  // bi go se giu thu muc do khong xoa duoc (Windows chan xoa CWD cua tien trinh).
  if Exec(ExpandConstant('{app}\textvn-cli.exe'), Params, ExpandConstant('{tmp}'),
          SW_HIDE, ewWaitUntilTerminated, ResultCode) then
    Log('schedule-delete via CLI, exit=' + IntToStr(ResultCode))
  else
    Log('Cannot run schedule-delete (CLI)');
end;

// R2-40: tra lai Ctrl + Shift theo marker %APPDATA%\TextVN\ctrl_shift_default_applied
// (cung dinh dang tray/src/lib.rs + portable\uninstall.ps1): dong dau 'freed', moi
// dong sau '<ten>=<gia tri cu>' (rong = truoc do khong co); '1' = ban <= 0.2.27, chi
// Layout Hotkey. Khong co marker / 'declined' = TextVN khong doi gi -> giu nguyen lua
// chon "Not assigned" cua nguoi dung. Chi tra muc VAN la '3' (ca Language Hotkey).
procedure RestoreToggleValue(Name, Prev: String);
var
  Cur: String;
begin
  if not RegQueryStringValue(HKEY_CURRENT_USER, 'Keyboard Layout\Toggle', Name, Cur) then
    Exit;
  if Cur <> '3' then
    Exit;
  if Prev = '' then
    RegDeleteValue(HKEY_CURRENT_USER, 'Keyboard Layout\Toggle', Name)
  else
    RegWriteStringValue(HKEY_CURRENT_USER, 'Keyboard Layout\Toggle', Name, Prev);
  Log('Ctrl+Shift tra lai cho Windows: ' + Name);
end;

procedure RestoreCtrlShift();
var
  Marker, Line, Name, Prev: String;
  Lines: TArrayOfString;
  I, P: Integer;
begin
  Marker := ExpandConstant('{userappdata}\TextVN\ctrl_shift_default_applied');
  if not LoadStringsFromFile(Marker, Lines) then
    Exit;
  if GetArrayLength(Lines) > 0 then
  begin
    if Trim(Lines[0]) = '1' then
      RestoreToggleValue('Layout Hotkey', '')
    else if Trim(Lines[0]) = 'freed' then
      for I := 1 to GetArrayLength(Lines) - 1 do
      begin
        Line := Trim(Lines[I]);
        P := Pos('=', Line);
        if P > 1 then
        begin
          Name := Trim(Copy(Line, 1, P - 1));
          Prev := Trim(Copy(Line, P + 1, Length(Line)));
          if ((Name = 'Layout Hotkey') or (Name = 'Language Hotkey') or (Name = 'Hotkey'))
             and ((Prev = '') or (Prev = '1') or (Prev = '2') or (Prev = '3') or (Prev = '4')) then
            RestoreToggleValue(Name, Prev);
        end;
      end;
  end;
  DeleteFile(Marker);
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  RunValue: String;
begin
  // R2-29: hen xoa DLL bi khoa PHAI chay o usUninstall — luc usPostUninstall Inno da
  // xoa textvn-cli.exe nen Exec that bai im lang va DLL/thu muc con lai mai mai.
  if CurUninstallStep = usUninstall then
  begin
    StopTrayBeforeUninstall();
    // Vong 16 (audit A6) — RUT LAI (B21): KHONG goi `ExecAsOriginalUser` o day.
    // `[UninstallRun]` chay NGAY tu buoc dau cua qua trinh go (truoc khi Inno xoa
    // file) va da lam san `unregister --if-owned-by "{app}"` cho ca user lan
    // machine scope (xem muc [UninstallRun]). Goi them mot `ExecAsOriginalUser`
    // ngay truoc buoc xoa file lam image `textvn-cli.exe`/thu muc `{app}` bi giu ->
    // Inno khong xoa duoc `TextVN.exe` (B21, ca kich ban per-user lan machine).
    // Gioi han con lai cua A6 (admin go ho -> HKCU cua user GOC khong dang nhap
    // khong duoc don) duoc ghi nhan trong AUDIT-3PLATFORM — [UninstallRun] chay
    // theo token hien hanh nen chi don duoc HKCU cua user dang chay.
    ScheduleCleanupViaCli();
  end;
  if CurUninstallStep = usPostUninstall then
  begin
    // R2-27: tray tu ghi HKCU Run 'TextVN' (o "Khoi dong cung Windows") - [Registry]
    // chi xoa muc cua chinh bo cai. Muc tro vao thu muc dang go thi xoa; muc cua ban
    // khac (portable/Store) giu nguyen.
    if RegQueryStringValue(HKEY_CURRENT_USER, 'Software\Microsoft\Windows\CurrentVersion\Run', 'TextVN', RunValue)
       and (Pos(Lowercase(ExpandConstant('{app}') + '\'), Lowercase(RunValue)) > 0) then
      RegDeleteValue(HKEY_CURRENT_USER, 'Software\Microsoft\Windows\CurrentVersion\Run', 'TextVN');
    // BUG-07 (audit 2026-10-04): tra lai Ctrl + Shift cho Windows khi go cai dat —
    // theo marker (R2-40, RestoreCtrlShift). Xoa VALUE qua RegDeleteValue: Pascal
    // Script cua Inno KHONG co RegDeleteKeyValue (CI do 2026-10-04: "Unknown
    // identifier 'RegDeleteKeyValue'"; xem win-test-common-errors B14).
    RestoreCtrlShift();
    // E225: go roi cai lai la lan cai moi -> duoc hoi quyen quan tri lai mot lan.
    DeleteFile(ExpandConstant('{userappdata}\TextVN\uac_prompt_done'));
    // E225: state.json duoc giu lai nen tray khong con thay "lan dau" -> de lai dau de lan
    // cai sau them lai TextVN vao danh sach ban phim cua tai khoan nay.
    if DirExists(ExpandConstant('{userappdata}\TextVN')) then
      SaveStringToFile(ExpandConstant('{userappdata}\TextVN\reinstall_pending'), '1', False);
    // Bao toan du lieu cau hinh nguoi dung trong %APPDATA%\TextVN (khong dung toi).
  end;
end;
