# SPDX-License-Identifier: GPL-3.0-or-later
# test-typing.ps1 -Dir <thu muc chua TextVN.exe, textvn-cli.exe, textvn-tsf.dll>
#
# Go tieng Viet THAT qua TSF: mo Notepad, gui phim bang SendInput (VK + scan code nhu ban
# phim that - KHONG dung KEYEVENTF_UNICODE vi TIP bo qua VK_PACKET), doc lai noi dung o
# soan thao va so voi ky vong. Dung chung cho kich ban portable va kich ban cai dat.
# Chi ghi ket qua dung/sai + ma ky tu (S2: khong ghi text nguoi dung that).
#
# -Hook (E184): go qua textvn-hook.exe (che do tuong thich cho tai khoan khong co quyen
# quan tri) - KHONG dang ky TSF; tray chay voi TEXTVN_SKIP_TSF_REGISTRATION, hook chay voi
# TEXTVN_HOOK_E2E_ACCEPT_INJECTED=1 de phim SendInput cua script duoc coi nhu phim that.

param(
    [Parameter(Mandatory = $true)][string]$Dir,
    # ARM-W5: cac app bo sung cung kien truc khac (duong dan exe, phan cach ';')
    # de E2E ma tran tien trinh. Env TEXTVN_E2E_EXTRA_EDITORS cung gia tri nay -
    # test-portable khong can doi.
    [string]$ExtraApps = $env:TEXTVN_E2E_EXTRA_EDITORS,
    [switch]$Hook,
    # NPP-01: notepad++.exe that (ban portable) - vung soan thao Scintilla qua CUAS.
    [string]$NotepadPP = $env:TEXTVN_E2E_NOTEPADPP,
    # Vong thu nhanh: chi Notepad (doi chung) va Notepad++.
    [switch]$OnlyNotepadPP
)
$ErrorActionPreference = 'Stop'

if (-not ('TvKeys' -as [type])) {
    Add-Type @'
using System;
using System.Text;
using System.Threading;
using System.Runtime.InteropServices;
public static class TvKeys {
    [StructLayout(LayoutKind.Sequential)]
    struct KEYBDINPUT { public ushort wVk; public ushort wScan; public uint dwFlags; public uint time; public IntPtr dwExtraInfo; }
    [StructLayout(LayoutKind.Sequential)]
    struct MOUSEINPUT { public int dx; public int dy; public uint mouseData; public uint dwFlags; public uint time; public IntPtr dwExtraInfo; }
    [StructLayout(LayoutKind.Explicit, Size = 40)]
    struct INPUT { [FieldOffset(0)] public uint type; [FieldOffset(8)] public KEYBDINPUT ki; [FieldOffset(8)] public MOUSEINPUT mi; }
    [StructLayout(LayoutKind.Sequential)]
    public struct RECT { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll", SetLastError = true)] static extern uint SendInput(uint n, INPUT[] p, int cb);
    [DllImport("user32.dll")] static extern uint MapVirtualKeyW(uint code, uint type);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern bool BringWindowToTop(IntPtr h);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int n);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll")] public static extern bool AttachThreadInput(uint a, uint b, bool f);
    [DllImport("kernel32.dll")] public static extern uint GetCurrentThreadId();
    [DllImport("user32.dll")] public static extern IntPtr GetKeyboardLayout(uint tid);
    [DllImport("user32.dll")] static extern int GetKeyboardLayoutList(int nBuff, [Out] IntPtr[] lpList);
    public static string KeyboardLayoutListHex() {
        int n = GetKeyboardLayoutList(0, null);
        if (n <= 0) return "(empty)";
        var arr = new IntPtr[n];
        int got = GetKeyboardLayoutList(n, arr);
        var sb = new StringBuilder();
        for (int i = 0; i < got; i++) {
            if (i > 0) sb.Append(',');
            sb.AppendFormat("0x{0:X8}", arr[i].ToInt64() & 0xFFFFFFFFL);
        }
        return sb.ToString();
    }
    [DllImport("user32.dll")] public static extern short GetKeyState(int vk);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr SendMessageW(IntPtr h, uint msg, IntPtr w, StringBuilder l);
    [DllImport("user32.dll")] static extern IntPtr SendMessageW(IntPtr h, uint msg, IntPtr w, IntPtr l);
    // E89: thang focus cho session khong co foreground window (runner windows-11-arm:
    // GetForegroundWindow() = NULL lam AttachThreadInput(0) vo nghia va SetForegroundWindow
    // tu choi theo thuat toan foreground-lock cua Win32).
    [DllImport("user32.dll")] static extern void SwitchToThisWindow(IntPtr h, bool altTab);
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] static extern int GetSystemMetrics(int i);
    // E89 vong 2: Notepad tren runner co the MO O TRANG THAI MINIMIZED - GetWindowRect
    // luc do tra (-32000,-32000) nen click absolute-normalize roi vao goc man hinh,
    // khong bao gio cham cua so (bang chung: ci-windows 9a2dbe64 fg=0x901E8 khong doi).
    [DllImport("user32.dll")] static extern bool IsIconic(IntPtr h);
    [DllImport("user32.dll")] static extern bool GetCursorPos(out POINT p);
    [DllImport("user32.dll")] static extern bool SetCursorPos(int x, int y);
    // E89 vong 3: chan doan quyet dinh - click phai tinh theo VI MAN HINH AO (goc
    // SM_XVIRTUALSCREEN/Y origin, kich thuoc CX/CYVIRTUALSCREEN); tren session DPI-scale
    // hoac multi-monitor, normalize theo man hinh chinh lam con tro roi sai cho. Neu
    // SetCursorPos + GetCursorPos khong ket xuyen thi session khong route input.
    [DllImport("user32.dll", SetLastError = true)] static extern IntPtr OpenInputDesktop(uint flags, bool inherit, uint access);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern bool GetUserObjectInformationW(IntPtr h, int idx, System.Text.StringBuilder buf, int len, out int needed);
    [DllImport("user32.dll")] static extern bool CloseDesktop(IntPtr h);
    [DllImport("user32.dll")] static extern IntPtr GetThreadDesktop(uint tid);
    [StructLayout(LayoutKind.Sequential)]
    struct POINT { public int X; public int Y; }

    // Chan doan cho PS: cua so co dang minimized khong (E89v2).
    public static bool IsWindowMinimized(IntPtr h) { return IsIconic(h); }

    // E89v3: ten desktop cua thread goi va desktop NHAP LUAU (neu khac nhau hoac
    // OpenInputDesktop that bai = session khong nhan input = khong the E2E go chu).
    public static string InputDesktopDiag() {
        var sb = new StringBuilder(256);
        int need;
        string cur = "?";
        IntPtr td = GetThreadDesktop(GetCurrentThreadId());
        if (td != IntPtr.Zero && GetUserObjectInformationW(td, 2 /*UOI_NAME*/, sb, 256, out need)) cur = sb.ToString();
        string inp = "?";
        IntPtr id = OpenInputDesktop(0, false, 0x0200 /*DESKTOP_READOBJECTS*/);
        if (id != IntPtr.Zero) {
            sb.Clear();
            if (GetUserObjectInformationW(id, 2, sb, 256, out need)) inp = sb.ToString();
            CloseDesktop(id);
            return "thread-desktop=" + cur + " input-desktop=" + inp;
        }
        return "thread-desktop=" + cur + " input-desktop=KHONG MO DUOC (session khong route input)";
    }

    // E89v3: kiem chung duong con tro - di chuyen toi (x,y) roi doc lai; sai >4px
    // nghia la session khong nhan input (khong cam click nua - vo ich).
    public static bool CursorMovesTo(int x, int y) {
        if (!SetCursorPos(x, y)) return false;
        Thread.Sleep(120);
        POINT p;
        if (!GetCursorPos(out p)) return false;
        return Math.Abs(p.X - x) <= 4 && Math.Abs(p.Y - y) <= 4;
    }

    // E89v3: dong bo chan doan con tro cho PS dump.
    public static string CursorWhere() {
        POINT p;
        if (!GetCursorPos(out p)) return "?";
        return p.X + "," + p.Y;
    }


    const uint INPUT_KEYBOARD = 1, KEYEVENTF_KEYUP = 2, KEYEVENTF_EXTENDEDKEY = 1;

    static INPUT Key(ushort vk, bool up) {
        var i = new INPUT();
        i.type = INPUT_KEYBOARD;
        i.ki.wVk = vk;
        i.ki.wScan = (ushort)MapVirtualKeyW(vk, 0);
        i.ki.dwFlags = up ? KEYEVENTF_KEYUP : 0;
        return i;
    }

    public static void Tap(ushort vk) {
        if (SendInput(2, new[] { Key(vk, false), Key(vk, true) }, Marshal.SizeOf(typeof(INPUT))) != 2)
            throw new InvalidOperationException("SendInput failed");
        Thread.Sleep(40);
    }

    public static void Down(ushort vk) { if (SendInput(1, new[] { Key(vk, false) }, Marshal.SizeOf(typeof(INPUT))) != 1) throw new InvalidOperationException("SendInput failed"); Thread.Sleep(30); }
    public static void Up(ushort vk) { if (SendInput(1, new[] { Key(vk, true) }, Marshal.SizeOf(typeof(INPUT))) != 1) throw new InvalidOperationException("SendInput failed"); Thread.Sleep(30); }

    // Go chuoi ASCII: chu hoa = Shift + phim (tru khi Caps Lock dang bat), ' ' = Space,
    // '\n' = Enter, '\t' = Tab, ',' '.' = phim dau cau (layout US), '^' = Home.
    public static void Type(string s) { Type(s, (GetKeyState(0x14) & 1) != 0); }

    // GetKeyState chi phan anh trang thai cua thread goi khi thread do da xu ly
    // input; ngay sau SendInput(CapsLock) no co the con cu -> tuong Caps tat, bam
    // Shift cho chu hoa, Shift+Caps ra chu thuong (CI: 'viet' thay vi 'VIET').
    // Test tu bat Caps Lock thi truyen trang thai tuong minh.
    public static void Type(string s, bool caps) {
        foreach (char c in s) {
            if (c == ' ') { Tap(0x20); continue; }
            if (c == '\n') { Tap(0x0D); continue; }
            if (c == '\t') { Tap(0x09); continue; }
            if (c == ',') { Tap(0xBC); continue; }
            if (c == '.') { Tap(0xBE); continue; }
            if (c == '=') { Tap(0xBB); continue; }  // VK_OEM_PLUS (=) cho E257/E262
            if (c == '-') { Tap(0xBD); continue; }  // VK_OEM_MINUS (-) cho E262
            if (c == '[') { Tap(0xDB); continue; }  // VK_OEM_4 ([) cho E262
            if (c == ']') { Tap(0xDD); continue; }  // VK_OEM_6 (]) cho E262
            if (c == '^') { Tap(0x24); continue; }  // Home
            if (c == '<') { Tap(0x08); continue; }  // Backspace (HK-10)
            if (c == '{') { Tap(0x25); continue; }  // Left (HK-10)
            if (c == '\'') { Tap(0xDE); continue; } // VK_OEM_7: dead key o US-International (HK-06)
            ushort vk = (ushort)char.ToUpperInvariant(c);
            bool shift = char.IsUpper(c) != caps && char.IsLetter(c);
            if (shift) Down(0x10);
            Tap(vk);
            if (shift) Up(0x10);
        }
    }

    // HK-09: go ca chuoi trong MOT lan SendInput (khong nghi giua cac phim) - nhanh hon
    // moi nguoi go that; hook phai giu dung thu tu khi dang tu bom phim thay chu.
    public static void TypeBurst(string s) {
        var list = new System.Collections.Generic.List<INPUT>();
        foreach (char c in s) {
            ushort vk = c == ' ' ? (ushort)0x20 : (ushort)char.ToUpperInvariant(c);
            bool shift = char.IsUpper(c);
            if (shift) list.Add(Key(0x10, false));
            list.Add(Key(vk, false));
            list.Add(Key(vk, true));
            if (shift) list.Add(Key(0x10, true));
        }
        var arr = list.ToArray();
        if (SendInput((uint)arr.Length, arr, Marshal.SizeOf(typeof(INPUT))) != arr.Length)
            throw new InvalidOperationException("SendInput burst failed");
        Thread.Sleep(100);
    }

    [DllImport("user32.dll")] static extern bool ClientToScreen(IntPtr h, ref POINT p);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowTextW(IntPtr h, StringBuilder s, int n);

    // E227: vung trang web trong cua so Edge/Chrome (khong tinh thanh tieu de).
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindowExW(IntPtr parent, IntPtr after, string cls, string title);
    public static IntPtr RenderHost(IntPtr main) { return FindWindowExW(main, IntPtr.Zero, "Chrome_RenderWidgetHostHWND", null); }

    [StructLayout(LayoutKind.Sequential)] struct GUIINFO {
        public int cb, flags; public IntPtr active, focus, capture, menu, move, caret; public int l, t, r, b;
    }
    [DllImport("user32.dll")] static extern bool GetGUIThreadInfo(uint tid, ref GUIINFO i);
    [DllImport("user32.dll", EntryPoint = "GetWindowThreadProcessId")] static extern uint ThreadOf(IntPtr h, IntPtr pid);
    static int startX = 2, startY = 4;

    // Goi khi o con TRONG: nho cho con tro dang dung de ClickTextStart bam dung do. Mep trai cua WordPad la le chon
    // dong, bam vao do la boi den ca dong.
    public static void MarkTextStart(IntPtr h) {
        var i = new GUIINFO(); i.cb = Marshal.SizeOf(typeof(GUIINFO));
        bool ok = GetGUIThreadInfo(ThreadOf(h, IntPtr.Zero), ref i) && i.caret == h && i.b > i.t;
        startX = ok ? i.l + 1 : 2;
        startY = ok ? (i.t + i.b) / 2 : 4;
    }

    // Bam vao dau van ban. Notepad++ (Scintilla): mep trai la cot so dong, nen hoi toa do cua ky tu dau
    // (SCI_POINTXFROMPOSITION / SCI_POINTYFROMPOSITION).
    public static void ClickTextStart(IntPtr h, bool scintilla) {
        int x = startX, y = startY;
        if (scintilla) {
            x = (int)SendMessageW(h, 2164, IntPtr.Zero, IntPtr.Zero);
            y = (int)SendMessageW(h, 2165, IntPtr.Zero, IntPtr.Zero) + 6;
        }
        ClickClient(h, x, y);
    }

    // Bam vao khoang trong ben phai dong dau: con tro toi cuoi dong.
    public static void ClickLineEnd(IntPtr h, bool scintilla) {
        ClickClient(h, 420, scintilla ? (int)SendMessageW(h, 2165, IntPtr.Zero, IntPtr.Zero) + 6 : startY);
    }

    // HK-01: click chuot trai THAT (SendInput) tai toa do client cua cua so h.
    public static void ClickClient(IntPtr h, int x, int y) {
        var p = new POINT { X = x, Y = y };
        if (!ClientToScreen(h, ref p)) throw new InvalidOperationException("ClientToScreen failed");
        int vx = GetSystemMetrics(76), vy = GetSystemMetrics(77);
        int vw = GetSystemMetrics(78), vh = GetSystemMetrics(79);
        if (vw <= 0 || vh <= 0) { vx = 0; vy = 0; vw = GetSystemMetrics(0); vh = GetSystemMetrics(1); }
        int ax = (int)((long)(p.X - vx) * 65535 / (vw - 1));
        int ay = (int)((long)(p.Y - vy) * 65535 / (vh - 1));
        var seq = new[] { new INPUT { type = 0 }, new INPUT { type = 0 }, new INPUT { type = 0 } };
        seq[0].mi = new MOUSEINPUT { dx = ax, dy = ay, dwFlags = 0x0001 | 0x4000 | 0x8000 /*MOVE|ABSOLUTE|VIRTUALDESK*/ };
        seq[1].mi = new MOUSEINPUT { dwFlags = 0x0002 };
        seq[2].mi = new MOUSEINPUT { dwFlags = 0x0004 };
        if (SendInput(3, seq, Marshal.SizeOf(typeof(INPUT))) != 3) throw new InvalidOperationException("SendInput click failed");
        Thread.Sleep(200);
    }

    [DllImport("kernel32.dll")] static extern IntPtr OpenProcess(uint access, bool inherit, uint pid);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
    [DllImport("advapi32.dll")] static extern bool OpenProcessToken(IntPtr p, uint access, out IntPtr t);
    [DllImport("advapi32.dll")] static extern bool GetTokenInformation(IntPtr t, int cls, IntPtr buf, int len, out int need);
    [DllImport("advapi32.dll")] static extern IntPtr GetSidSubAuthorityCount(IntPtr sid);
    [DllImport("advapi32.dll")] static extern IntPtr GetSidSubAuthority(IntPtr sid, uint i);

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    struct STARTUPINFO { public int cb; public string r, desk, title; public int x, y, w, h, cx, cy, fill, flags; public short show, r2; public IntPtr r3, i, o, e; }
    [StructLayout(LayoutKind.Sequential)]
    struct PROCINFO { public IntPtr hp, ht; public int pid, tid; }
    [StructLayout(LayoutKind.Sequential)]
    struct TML { public IntPtr sid; public uint attr; }
    [DllImport("kernel32.dll")] static extern IntPtr GetCurrentProcess();
    [DllImport("advapi32.dll", SetLastError = true)] static extern bool DuplicateTokenEx(IntPtr t, uint access, IntPtr sa, int imp, int type, out IntPtr nt);
    [DllImport("advapi32.dll", SetLastError = true, CharSet = CharSet.Unicode)] static extern bool ConvertStringSidToSidW(string s, out IntPtr sid);
    [DllImport("advapi32.dll", SetLastError = true)] static extern bool SetTokenInformation(IntPtr t, int cls, ref TML info, int len);
    [DllImport("advapi32.dll", SetLastError = true, CharSet = CharSet.Unicode)] static extern bool CreateProcessAsUserW(IntPtr t, string app, StringBuilder cmd, IntPtr pa, IntPtr ta, bool inherit, uint flags, IntPtr env, string dir, ref STARTUPINFO si, out PROCINFO pi);

    // HK-04: chay tien trinh voi integrity THAP hon (S-1-16-8192 = medium) tu tien trinh elevated:
    // nhan doi token cua chinh minh, ha nhan integrity (mau MSDN "low integrity process").
    // Moi truong (env) ke thua tien trinh test. Tra pid.
    public static int StartAtIntegrity(string exe, string args, string sidString) {
        IntPtr tok, dup, sid;
        if (!OpenProcessToken(GetCurrentProcess(), 0x0002 | 0x0008 | 0x0080 | 0x0001 /*DUPLICATE|QUERY|ADJUST_DEFAULT|ASSIGN_PRIMARY*/, out tok))
            throw new InvalidOperationException("OpenProcessToken " + Marshal.GetLastWin32Error());
        if (!DuplicateTokenEx(tok, 0x02000000 /*MAXIMUM_ALLOWED*/, IntPtr.Zero, 2, 1 /*primary*/, out dup))
            throw new InvalidOperationException("DuplicateTokenEx " + Marshal.GetLastWin32Error());
        if (!ConvertStringSidToSidW(sidString, out sid)) throw new InvalidOperationException("ConvertStringSidToSid");
        var tml = new TML { sid = sid, attr = 0x20 /*SE_GROUP_INTEGRITY*/ };
        if (!SetTokenInformation(dup, 25 /*TokenIntegrityLevel*/, ref tml, Marshal.SizeOf(typeof(TML)) + 12 /*SID*/))
            throw new InvalidOperationException("SetTokenInformation " + Marshal.GetLastWin32Error());
        var si = new STARTUPINFO(); si.cb = Marshal.SizeOf(typeof(STARTUPINFO));
        PROCINFO pi;
        var cmd = new StringBuilder("\"" + exe + "\"" + (string.IsNullOrEmpty(args) ? "" : " " + args));
        if (!CreateProcessAsUserW(dup, null, cmd, IntPtr.Zero, IntPtr.Zero, false, 0x00000400 /*CREATE_UNICODE_ENVIRONMENT*/, IntPtr.Zero, null, ref si, out pi))
            throw new InvalidOperationException("CreateProcessAsUser " + Marshal.GetLastWin32Error());
        CloseHandle(pi.ht); CloseHandle(pi.hp); CloseHandle(dup); CloseHandle(tok);
        return pi.pid;
    }

    // HK-04: RID integrity cua tien trinh (0 = khong doc duoc).
    public static int ProcessIntegrity(int pid) {
        IntPtr p = OpenProcess(0x1000 /*QUERY_LIMITED_INFORMATION*/, false, (uint)pid);
        if (p == IntPtr.Zero) return 0;
        IntPtr t;
        int il = 0;
        if (OpenProcessToken(p, 0x0008 /*TOKEN_QUERY*/, out t)) {
            IntPtr buf = Marshal.AllocHGlobal(256);
            int need;
            if (GetTokenInformation(t, 25 /*TokenIntegrityLevel*/, buf, 256, out need)) {
                IntPtr sid = Marshal.ReadIntPtr(buf);
                int n = Marshal.ReadByte(GetSidSubAuthorityCount(sid));
                if (n > 0) il = Marshal.ReadInt32(GetSidSubAuthority(sid, (uint)(n - 1)));
            }
            Marshal.FreeHGlobal(buf);
            CloseHandle(t);
        }
        CloseHandle(p);
        return il;
    }

    // HK-11: bang goi y Tro ly dang hien (chi doc trang thai cua so, khong doc noi dung - G8).
    public static bool AssistVisible() { return PopupVisible("TextVNAssistOverlay"); }
    public static bool PopupVisible(string cls) {
        IntPtr h = IntPtr.Zero;
        while ((h = FindWindowExW(IntPtr.Zero, h, cls, null)) != IntPtr.Zero)
            if (IsWindowVisible(h)) return true;
        return false;
    }
    // E213: bam nut "Sua tat ca" cua bang (vung tuong tac tren cung ben phai - WM_NCHITTEST tra HTCLIENT).
    public static bool ClickOverlayButton() {
        IntPtr h = IntPtr.Zero;
        while ((h = FindWindowExW(IntPtr.Zero, h, "TextVNAssistOverlay", null)) != IntPtr.Zero) {
            if (!IsWindowVisible(h)) continue;
            RECT r;
            if (!GetWindowRect(h, out r)) return false;
            for (int y = r.Top + 2; y < r.Bottom; y += 6)
                for (int x = r.Right - 6; x > r.Left; x -= 12) {
                    IntPtr at = (IntPtr)unchecked((int)(((uint)(ushort)y << 16) | (ushort)x));
                    if (SendMessageW(h, 0x0084 /*WM_NCHITTEST*/, IntPtr.Zero, at) == (IntPtr)1) {
                        ClickClient(h, x - r.Left - 4, y - r.Top + 4);
                        return true;
                    }
                }
        }
        return false;
    }
    public static string Title(IntPtr h) {
        var sb = new StringBuilder(600);
        GetWindowTextW(h, sb, 600);
        return sb.ToString();
    }

    [DllImport("user32.dll", SetLastError = true)] static extern IntPtr SendMessageTimeoutW(IntPtr h, uint msg, IntPtr w, IntPtr l, uint flags, uint ms, out IntPtr r);
    // E239: cho toi khi luong giao dien cua ung dung tra loi (toi da capMs). Tra ve so ms no dung; 0 = dang chay binh thuong.
    public static int WaitResponsive(IntPtr h, int capMs) {
        var sw = System.Diagnostics.Stopwatch.StartNew();
        bool hung = false;
        while (sw.ElapsedMilliseconds < capMs) {
            IntPtr r;
            // 1460 = ERROR_TIMEOUT; loi khac la cua so da dong.
            if (SendMessageTimeoutW(h, 0, IntPtr.Zero, IntPtr.Zero, 0, 250, out r) != IntPtr.Zero || Marshal.GetLastWin32Error() != 1460) break;
            hung = true;
        }
        return hung ? (int)sw.ElapsedMilliseconds : 0;
    }

    // Ctrl+Shift nhan roi nha (phim chuyen kieu UniKey).
    public static void CtrlShiftTap() { Down(0x11); Down(0x10); Up(0x10); Up(0x11); Thread.Sleep(80); }
    // E258 (#522): Ctrl+<key> (Ctrl+A, Ctrl+V) va Ctrl+Shift+F9 (bam nhanh va giu ~1s co tu lap).
    public static void CtrlKey(ushort vk) { Down(0x11); Tap(vk); Up(0x11); Thread.Sleep(120); }
    public static void TranscodeTap() { Down(0x11); Down(0x10); Tap(0x78); Up(0x10); Up(0x11); Thread.Sleep(120); }
    public static void TranscodeHold(int holdMs) {
        Down(0x11); Down(0x10);
        var sw = System.Diagnostics.Stopwatch.StartNew();
        SendInput(1, new[] { Key(0x78, false) }, Marshal.SizeOf(typeof(INPUT)));
        while (sw.ElapsedMilliseconds < holdMs) {
            Thread.Sleep(50);
            SendInput(1, new[] { Key(0x78, false) }, Marshal.SizeOf(typeof(INPUT)));
        }
        SendInput(1, new[] { Key(0x78, true) }, Marshal.SizeOf(typeof(INPUT)));
        Thread.Sleep(30);
        Up(0x10); Up(0x11); Thread.Sleep(120);
    }

    public static bool Focus(IntPtr h) {
        uint pid;
        uint fgThread = GetWindowThreadProcessId(GetForegroundWindow(), out pid);
        uint me = GetCurrentThreadId();
        AttachThreadInput(me, fgThread, true);
        ShowWindow(h, 9); /*SW_RESTORE - SW_SHOW(5) khong go bo minimized (E89 v2)*/
        BringWindowToTop(h);
        bool ok = SetForegroundWindow(h);
        AttachThreadInput(me, fgThread, false);
        Thread.Sleep(200);
        return ok && GetForegroundWindow() == h;
    }

    // E89: click chuot that vao tam cua so chinh - duong focus tin cay nhat khi session
    // khong co foreground window: click dat foreground + focus edit cung luc (edit cua
    // Notepad/WordPad phu phan lon client nen tam cua so nam trong vung go chu).
    // Vong 2: khoi phuc truoc neu minimized (rect -32000 lam click roi goc man hinh)
    // va kiem tra toa do nam tren man hinh truoc khi gui click.
    public static bool ClickFocus(IntPtr main, IntPtr edit) {
        if (IsIconic(main)) {
            ShowWindow(main, 9); /*SW_RESTORE*/
            Thread.Sleep(400);
        }
        RECT r;
        if (!GetWindowRect(main, out r)) return false;
        int vx = GetSystemMetrics(76), vy = GetSystemMetrics(77);
        int vw = GetSystemMetrics(78), vh = GetSystemMetrics(79);
        if (vw <= 0 || vh <= 0) { vx = 0; vy = 0; vw = GetSystemMetrics(0); vh = GetSystemMetrics(1); }
        int cx = (r.Left + r.Right) / 2, cy = (r.Top + r.Bottom) / 2;
        if (cx < vx || cx >= vx + vw || cy < vy || cy >= vy + vh) {
            return false; /*tam cua so ngoai man hinh ao - khong gui click muu*/
        }
        // E89v3: kiem chung duong con truoc - SetCursorPos den tam roi doc lai;
        // khong ket xuyen = session khong nhan input, click se vo ich.
        if (!CursorMovesTo(cx, cy)) return false;
        int ax = (int)((long)(cx - vx) * 65535 / (vw - 1));
        int ay = (int)((long)(cy - vy) * 65535 / (vh - 1));
        const uint MOVE = 0x0001 | 0x4000 /*ABSOLUTE*/, DOWN = 0x0002, UP = 0x0004;
        var seq = new[] {
            new INPUT { type = 0 }, new INPUT { type = 0 }, new INPUT { type = 0 } };
        seq[0].mi = new MOUSEINPUT { dx = ax, dy = ay, dwFlags = MOVE };
        seq[1].mi = new MOUSEINPUT { dwFlags = DOWN };
        seq[2].mi = new MOUSEINPUT { dwFlags = UP };
        if (SendInput(3, seq, Marshal.SizeOf(typeof(INPUT))) != 3) return false;
        Thread.Sleep(250);
        // Chan doan: con tro phai den dung diem click - neu khong thi bang chung
        // click bi an (vi du cursor bi khop) chu khong phai loi cua so.
        POINT cp;
        GetCursorPos(out cp);
        return GetForegroundWindow() == main
            && Math.Abs(cp.X - cx) <= 4 && Math.Abs(cp.Y - cy) <= 4;
    }

    // E89: thang focus 4 muc - tra ten muc thanh cong ("" neu that bai het). Mun
    // chan danh cho CI: muc (1) nhanh; (2) SwitchToThisWindow cho session "lanh";
    // (3) Alt-trick mo khoa foreground-lock; (4) click that vao edit (dat FOREGROUND
    // + focus cung luc - khong bao gio chet tren runner co desktop tuong tac).
    public static string FocusLadder(IntPtr main, IntPtr edit) {
        if (Focus(main)) return "setforeground";
        for (int k = 0; k < 3; k++) {
            SwitchToThisWindow(main, true);
            Thread.Sleep(200);
            if (GetForegroundWindow() == main) return "switchtothiswindow";
        }
        for (int k = 0; k < 3; k++) {
            SendInput(2, new[] { Key(0x12 /*VK_MENU*/, false), Key(0x12, true) },
                Marshal.SizeOf(typeof(INPUT)));
            if (Focus(main)) return "alt-trick";
        }
        for (int k = 0; k < 3; k++) {
            Focus(main);
            if (ClickFocus(main, edit)) return "click-edit";
        }
        return "";
    }

    public static IntPtr EditOf(IntPtr main) {
        foreach (var cls in new[] { "Edit", "RichEditD2DPT", "RICHEDIT50W" }) {
            IntPtr e = FindWindowExW(main, IntPtr.Zero, cls, null);
            if (e != IntPtr.Zero) return e;
        }
        // Notepad Win11 (ban Store): moi tab mot NotepadTextBox > RichEditD2DPT, tab
        // khoi phuc tu phien truoc cung nam day. Chi lay tab DANG HIEN (tab moi mo).
        IntPtr box = IntPtr.Zero;
        while ((box = FindWindowExW(main, box, "NotepadTextBox", null)) != IntPtr.Zero) {
            if (!IsWindowVisible(box)) continue;
            IntPtr e = FindWindowExW(box, IntPtr.Zero, "RichEditD2DPT", null);
            if (e != IntPtr.Zero) return e;
        }
        // Notepad++: nhieu cua so Scintilla, chi vung soan thao dang mo la hien.
        IntPtr sci = IntPtr.Zero;
        while ((sci = FindWindowExW(main, sci, "Scintilla", null)) != IntPtr.Zero)
            if (IsWindowVisible(sci)) return sci;
        return IntPtr.Zero;
    }
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassNameW(IntPtr h, StringBuilder s, int n);
    static bool IsScintilla(IntPtr h) {
        var sb = new StringBuilder(64);
        GetClassNameW(h, sb, 64);
        return sb.ToString() == "Scintilla";
    }

    public static string Text(IntPtr edit) {
        int n = (int)SendMessageW(edit, 0x000E /*WM_GETTEXTLENGTH*/, IntPtr.Zero, IntPtr.Zero);
        var sb = new StringBuilder(n + 1);
        SendMessageW(edit, 0x000D /*WM_GETTEXT*/, (IntPtr)(n + 1), sb);
        return sb.ToString();
    }

    public static void Clear(IntPtr edit) {
        if (IsScintilla(edit)) {
            SendMessageW(edit, 2004 /*SCI_CLEARALL*/, IntPtr.Zero, IntPtr.Zero);
            SendMessageW(edit, 2175 /*SCI_EMPTYUNDOBUFFER*/, IntPtr.Zero, IntPtr.Zero);
            return;
        }
        SendMessageW(edit, 0x000C /*WM_SETTEXT*/, IntPtr.Zero, new StringBuilder(""));
    }
}
'@
}

function U([string]$s) { [regex]::Unescape($s) }
function Codes([string]$s) { ($s.ToCharArray() | ForEach-Object { 'U+{0:X4}' -f [int]$_ }) -join ' ' }

# Focus must be VERIFIED before every burst: a single SetForegroundWindow call
# loses races on slow shared runners and keys land nowhere ("got []" FAILs).
# E89: session khong co foreground window (windows-11-arm) lam SetForegroundWindow
# tu choi -> thang 4 muc (setforeground/switch/alt-trick/click-edit) + dump chan doan.
function Ensure-Focus($app) {
    for ($i = 0; $i -lt 10; $i++) {
        $how = [TvKeys]::FocusLadder($app.Main, $app.Edit)
        if ($how -ne '') {
            if ($i -gt 0) { Write-Host "focus OK (lan $i, kenh: $how)" }
            return
        }
        Start-Sleep -Milliseconds 300
    }
    $fg = [TvKeys]::GetForegroundWindow()
    throw "could not focus $($app.Name) main window (E89v3: fg=0x$($fg.ToString('X')), main=0x$($app.Main.ToString('X')), iconic=$([TvKeys]::IsWindowMinimized($app.Main)), cursor=$([TvKeys]::CursorWhere()), $([TvKeys]::InputDesktopDiag()))"
}

# Clear must be VERIFIED before typing the next case: keys landing after a lost
# clear corrupt the following verdict.
function Clear-Verified($app) {
    for ($i = 0; $i -lt 10; $i++) {
        [TvKeys]::Clear($app.Edit)
        Start-Sleep -Milliseconds 150
        if ([TvKeys]::Text($app.Edit).Length -eq 0) { return }
    }
    throw "could not clear $($app.Name) edit control"
}

$cli = Join-Path $Dir 'textvn-cli.exe'
$tray = Join-Path $Dir 'TextVN.exe'
$hookExe = Join-Path $Dir 'textvn-hook.exe'
$required = @($cli, $tray)
if ($Hook) { $required += $hookExe }
foreach ($f in $required) { if (-not (Test-Path $f)) { throw "missing $f" } }

# Smoke test thay doi input source va mode; khong dung instance cua nguoi dung.
if (Get-Process -Name TextVN,textvn-hook,notepad,wordpad,notepad++ -ErrorAction SilentlyContinue) {
    throw 'Close existing TextVN/Notepad/WordPad/Notepad++ before running the destructive typing smoke test'
}

$script:ownedEditor = $null
$script:ownedHook = $null
# Cac case gia dinh dang o che do V. May dev co the dang de E (state.json
# global_enabled=false) -> bat V cho phien test, finally tra lai NGUYEN VAN file
# cua nguoi dung (Ctrl+Shift trong test cung ghi file nay).
$stateFile = Join-Path $env:APPDATA 'TextVN\state.json'
$stateBackup = $null
# R2-98: tai khoan da tat tu khoi dong (marker) thi tray '--autostart' tu thu muc ma muc
# Run HKLM tro toi se thoat ngay - cat marker sang ben trong luc test, finally tra lai.
$autoMarker = Join-Path $env:APPDATA 'TextVN\autostart_disabled'
$autoMarkerAside = "$autoMarker.test-typing"
$autoMarkerMoved = $false
try {
if (Test-Path -LiteralPath $autoMarker) {
    Move-Item -LiteralPath $autoMarker -Destination $autoMarkerAside -Force
    $autoMarkerMoved = $true
}
if (Test-Path $stateFile) {
    $stateBackup = [System.IO.File]::ReadAllText($stateFile)
    $st = $stateBackup | ConvertFrom-Json
    if ($st.global_enabled -eq $false) {
        $st.global_enabled = $true
        [System.IO.File]::WriteAllText($stateFile, ($st | ConvertTo-Json -Depth 10), (New-Object System.Text.UTF8Encoding $false))
        Write-Host 'NOTE state.json: global_enabled=false -> true cho phien test (se tra lai)'
    }
}
if ($Hook) {
    # E184: khong dang ky TSF, khong de tray tu chay hook (test tu chay hook voi co E2E).
    $env:TEXTVN_SKIP_TSF_REGISTRATION = '1'
}
# E200 audit: tray ghi quyet dinh cua bo do Ctrl+Shift (chi modifier, khong ma phim - G8).
$env:TEXTVN_TRAY_E2E_DIAG = '1'
$trayDiag = Join-Path $env:TEMP 'textvn-tray-e2e.log'
Remove-Item $trayDiag -ErrorAction SilentlyContinue
$ownedTray = Start-Process -FilePath $tray -ArgumentList '--autostart' -WorkingDirectory $Dir -WindowStyle Hidden -PassThru
$ready = $false
for ($i = 0; $i -lt 30 -and -not $ready; $i++) {
    Start-Sleep -Milliseconds 500
    $ready = ((& $tray --status 2>&1 | Out-String) -match 'RUNNING')
}
if (-not $ready) { throw 'TextVN tray did not start' }

function Write-E262LayoutDiag([string]$Stage) {
    Write-Host "--- E262 DIAG ($Stage) ---"
    Write-Host ("  GetKeyboardLayoutList: " + [TvKeys]::KeyboardLayoutListHex())
    foreach ($p in @(
        'HKCU:\Software\Microsoft\CTF\Assemblies\0x0000042a',
        'HKCU:\Software\Microsoft\CTF\SortOrder\AssemblyItem\0x0000042a',
        'HKCU:\Keyboard Layout\Preload',
        'HKCU:\Keyboard Layout\Substitutes',
        'HKCU:\Control Panel\International\User Profile\vi',
        'HKLM:\SOFTWARE\Microsoft\CTF\TIP\{6F2B9C31-8E47-4D2A-9C84-1D5A3E70F9B8}\LanguageProfile\0x0000042a\{C4A91F52-77B3-4E19-8A6D-2F8C0B6E5A13}',
        'HKCU:\Software\Microsoft\CTF\TIP\{6F2B9C31-8E47-4D2A-9C84-1D5A3E70F9B8}\LanguageProfile\0x0000042a\{C4A91F52-77B3-4E19-8A6D-2F8C0B6E5A13}'
    )) {
        if (-not (Test-Path $p)) {
            Write-Host "  $p : (missing)"
            continue
        }
        $keys = @($p) + @(Get-ChildItem $p -Recurse -ErrorAction SilentlyContinue | ForEach-Object { $_.PSPath })
        foreach ($k in $keys) {
            $item = Get-Item -LiteralPath $k -ErrorAction SilentlyContinue
            if (-not $item) { continue }
            $pairs = @()
            foreach ($vn in $item.GetValueNames()) {
                $val = $item.GetValue($vn)
                if ($val -is [int] -or $val -is [uint32]) {
                    $pairs += ("{0}=0x{1:X8}" -f $vn, ([uint32]$val))
                } else {
                    $pairs += ("{0}={1}" -f $vn, $val)
                }
            }
            $short = $k -replace '^Microsoft\.PowerShell\.Core\\Registry::', ''
            Write-Host ("  {0} :: {1}" -f $short, ($pairs -join '; '))
        }
    }
}

if ($Hook) {
    $env:TEXTVN_HOOK_E2E_ACCEPT_INJECTED = '1'
    $hookDiag = Join-Path $env:TEMP 'textvn-hook-e2e.log'
    Remove-Item $hookDiag -ErrorAction SilentlyContinue
    $script:ownedHook = Start-Process -FilePath $hookExe -WorkingDirectory $Dir -PassThru
    Start-Sleep -Seconds 2
    $script:ownedHook.Refresh()
    if ($script:ownedHook.HasExited) { throw "textvn-hook.exe exited at start (code $($script:ownedHook.ExitCode))" }
    Write-Host "E184: textvn-hook.exe dang chay (pid $($script:ownedHook.Id)), TSF khong dang ky"
} else {
Write-E262LayoutDiag 'before-register'
# Kich hoat profile TextVN cho phien (giong nguoi dung chon TextVN o thanh ngon ngu).
& $cli register | Out-Host
if ($LASTEXITCODE -ne 0) { throw "TextVN TSF registration failed ($LASTEXITCODE)" }
Write-E262LayoutDiag 'after-register'
# Windows ap ho so cho phien khong dong bo: Notepad mo ngay sau dang ky doi khi chua nap bo go (3/4 luot thu nhanh
# 2026-12-23, ung dung mo sau deu dung).
Start-Sleep -Seconds 3
}
# "Danh Ctrl + Shift cho TextVN" (installer mac dinh chon; ban portable: o trong Bang dieu
# khien): phim tat doi bo cuc cua Windows khong con nuot Ctrl+Shift.
& $tray --free-ctrl-shift | Out-Host
if ($LASTEXITCODE -ne 0) { throw "TextVN Ctrl+Shift configuration failed ($LASTEXITCODE)" }

# ARM-W5c: go chu THAT qua TIP da cai trong tien trinh tung kien truc MA KHONG can route input
# (tools/win/tsf-keystroke-drive.c: ITfKeystrokeMgr -> key sink TIP -> RichEdit, doc lai chu, bo case
# CHUNG tools/e2e/typing-cases.txt). Job dat TEXTVN_TSF_DRIVERS = "exe,dll;exe,dll" (dll '-' = khong
# kiem ten DLL). Chay o MOI kien truc: tren x64 la doi chung voi go SendInput ben duoi.
$script:drvPassed = $false
if ($env:TEXTVN_TSF_DRIVERS -and -not $Hook) {
    $casesFile = Join-Path $PSScriptRoot '..\..\..\tools\e2e\typing-cases.txt'
    if (-not (Test-Path -LiteralPath $casesFile)) { throw "ARM-W5c: thieu bo case $casesFile" }
    $drivers = @($env:TEXTVN_TSF_DRIVERS -split ';' | Where-Object { $_ })
    # Nhat ky key sink cua TIP (chi phim dieu khien/ly do, khong chu - G8) de chan doan khi do.
    $drvTrace = Join-Path $env:TEMP 'textvn-tsf-trace-drive.log'
    Remove-Item $drvTrace -ErrorAction SilentlyContinue
    $env:TEXTVN_TSF_TRACE = $drvTrace
    $drvFail = @()
    $drvLimit = $false
    foreach ($pair in $drivers) {
        $exe, $dll = $pair -split ',', 2
        Add-Content -Path $drvTrace -Value ("=== " + [System.IO.Path]::GetFileName($exe))
        & $exe $casesFile $dll | Out-Host
        $rc = $LASTEXITCODE
        # Exit 4 = gioi han moi truong do TRUOC khi go (khong TSF thread focus - E89). Chi chap nhan tren
        # ARM64 (runner windows-11-arm); tren x64 cua so test PHAI co focus nen 4 la do that.
        if ($rc -eq 4 -and $env:PROCESSOR_ARCHITECTURE -eq 'ARM64') {
            Write-Host "::warning title=ARM-W5c gioi han moi truong::$([System.IO.Path]::GetFileName($exe)): runner ARM64 khong co TSF thread focus (E89) - TSF khong dua phim cho TIP"
            $drvLimit = $true
            continue
        }
        if ($rc -ne 0) { $drvFail += "$([System.IO.Path]::GetFileName($exe)) exit $rc" }
    }
    Remove-Item Env:TEXTVN_TSF_TRACE
    if ($drvFail.Count -gt 0) {
        if (Test-Path $drvTrace) {
            Write-Host '--- TSF key trace cua driver (chi phim dieu khien/ly do)'
            Get-Content $drvTrace | Where-Object { $_ -notmatch ' chr ' } | Select-Object -Last 120 | Out-Host
        }
        throw "ARM-W5c: go TSF trong tien trinh khong dat: $($drvFail -join '; ')"
    }
    if ($drvLimit) {
        Write-Host 'GIOI HAN ARM-W5c: profile TextVN active + DLL dung kien truc, nhung TSF khong dua phim (khong thread focus) - xem canh bao.'
    } else {
        $script:drvPassed = $true
        Write-Host "PASS ARM-W5c go TSF that trong $($drivers.Count) tien trinh (ITfKeystrokeMgr -> TIP -> RichEdit)"
    }
}

# E89 (ket luan 2026-11-28, 4 vong bang chung 46113896660/46116060861/cb28db20):
# runner windows-11-arm (PROCESSOR_ARCHITECTURE=ARM64) khong route input - thang
# focus 4 muc + click virtual-screen + probe cursor deu bat kiet: foreground KHONG
# doi, con tro KHONG den dung diem. CANH BAO: OpenInputDesktop that bai KHONG phai
# dau hieu - no cung that bai tren windows-2022 noi typing van hoat dong (run
# 504960ff skip nham ca 2022/2025 - da sua). Skip theo ARCH, x64 luon go that.
if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') {
    Write-Host 'SKIP E2E go chu (E89): anh runner Windows ARM64 (windows-11-arm) hien khong route input - thang focus/click/probe cursor deu bat kiet (bang chung run 46116060861 + cb28db20).'
    Write-Host '  Cac gate khac cua job ARM64 (build/verify/PE/ACL/installer/portable structure) van chay that. Ma tran kien truc x64/x86 do o job windows-2022/2025.'
    if ($script:drvPassed) {
        Write-Host '  Go chu THAT tren ARM64 da kiem o buoc ARM-W5c ben tren (tien trinh ARM64/x64/x86, khong can route input).'
    } else {
        Write-Host '  ARM-W5c: chua go duoc chu tren ARM64 (gioi han thread focus o tren hoac khong co TEXTVN_TSF_DRIVERS).'
    }
    exit 0
}

$cases = @(
    @{ name = 'telex dduocj';      keys = 'dduocj ';       want = (U '\u0111\u01b0\u1ee3c ') },
    @{ name = 'Vieetj Nam';        keys = 'Vieetj Nam ';   want = (U 'Vi\u1ec7t Nam ') },
    @{ name = 'nguowif (uow)';     keys = 'nguowif ';      want = (U 'ng\u01b0\u1eddi ') },
    @{ name = 'cuar (tone rule)';  keys = 'cuar ';         want = (U 'c\u1ee7a ') },
    @{ name = 'english hello';     keys = 'hello ';        want = 'hello ' },
    @{ name = 'comma boundary';    keys = 'Vieetj, Nam ';  want = (U 'Vi\u1ec7t, Nam ') },
    # Enter phai toi app nhu phim that; sau Enter chu dau cau tu viet hoa (mac dinh).
    @{ name = 'Enter boundary';    keys = "chaof`nbanj ";  want = (U "ch\u00e0o`nB\u1ea1n ") },
    @{ name = 'Tab boundary';      keys = "tieengs`tx ";   want = (U "ti\u1ebfng`tx ") },
    # Phim dieu huong khi dang go: tu duoc chot tai cho, Home di dung ve dau dong.
    @{ name = 'Home mid-word';     keys = 'chaof^x ';      want = (U 'x ch\u00e0o') }
)

$script:fail = 0
$script:results = New-Object System.Collections.Generic.List[string]
# Edit tra "\r\n", RichEdit tra "\r": quy ve "\n" truoc khi so.
function Norm([string]$s) { ($s -replace "`r`n", "`n") -replace "`r", "`n" }
# E239: cho $waitFor dung, toi da $waitMs. Luc ung dung dung hinh (luong giao dien khong tra loi) khong tinh vao han: phim va
# chuot van nam trong hang doi cua no, chua ai xu ly. Tong thoi gian dung toi da 60 s. $script:appHungMs = so ms ung dung dung.
function Wait-App([IntPtr]$waitHwnd, [int]$waitMs, [scriptblock]$waitFor) {
    $script:appHungMs = 0
    $waitClock = [Diagnostics.Stopwatch]::StartNew()
    while (-not (& $waitFor)) {
        if ($script:appHungMs -lt 60000) { $script:appHungMs += [TvKeys]::WaitResponsive($waitHwnd, 60000 - $script:appHungMs) }
        if ($waitClock.ElapsedMilliseconds - $script:appHungMs -ge $waitMs) { return [bool](& $waitFor) }
        Start-Sleep -Milliseconds 100
    }
    return $true
}

# E239: viec lau nhat (ms) cua chinh bo go trong ca dang chay, theo nhat ky.
# E261: dong 'app-time' ngay sau dong 'slow' = luc viec dang o tay Windows va ung dung (cho phep sua, nhan chu): ung dung dung hinh
# thi phan nay dai ra theo, khong phai bo go giu luong. Moi viec bo go tu lam (doc o, tra tu, ve bang) van tinh du.
function Own-SlowMs([string[]]$lines) {
    $longest = 0
    for ($n = 0; $n -lt $lines.Count; $n++) {
        if ($lines[$n] -notmatch '^(\d+) .* slow (\S+) (\d+) ms$') { continue }
        $by, $what, $own = $Matches[1], $Matches[2], [int]$Matches[3]
        if ($n + 1 -lt $lines.Count -and $lines[$n + 1] -match "^$by .* app-time $([regex]::Escape($what)) (\d+) ms$") { $own -= [int]$Matches[1] }
        $longest = [Math]::Max($longest, $own)
    }
    $longest
}
foreach ($t in @(
        @{ Want = 0; Lines = @() }
        @{ Want = 600; Lines = @('1 2 3 slow key 600 ms') }
        @{ Want = 49; Lines = @('1 2 3 slow key 4749 ms', '1 2 3 app-time key 4700 ms') }
        @{ Want = 520; Lines = @('1 2 3 slow key 4749 ms', '1 2 3 app-time key 4700 ms', '1 2 4 slow timer 520 ms') }
        @{ Want = 700; Lines = @('1 2 3 slow key 700 ms', '9 2 3 app-time key 690 ms') }
        @{ Want = 700; Lines = @('1 2 3 slow key 700 ms', '1 2 3 app-time timer 690 ms') })) {
    $got = Own-SlowMs $t.Lines
    if ($got -ne $t.Want) { throw "Own-SlowMs tu kiem sai: muon $($t.Want), duoc $got" }
}

# Tien trinh do bai kiem mo voi dung ho so tam nay (dong lenh co duong dan ho so).
function Profile-Procs([string]$exeName, [string]$marker) {
    @(Get-CimInstance Win32_Process -Filter "Name='$exeName.exe'" -ErrorAction SilentlyContinue |
        Where-Object { $_.CommandLine -and $_.CommandLine.Contains($marker) })
}

function Check($app, [string]$name, [string]$want) {
    # TSF composition is asynchronous. Two equal reads are NOT proof of final
    # state: a busy editor can stay unchanged for >200ms then commit later.
    # Poll up to 4s for exact match; only the final observed value can fail.
    $got = $null
    for ($i = 0; $i -lt 20; $i++) {
        Start-Sleep -Milliseconds 200
        $cur = Norm ([TvKeys]::Text($app.Edit))
        if ($cur -ceq $want) { $got = $cur; break }
        $got = $cur
    }
    if ($got -ceq $want) {
        $line = "PASS [{0}] {1}" -f $app.Name, $name
    } else {
        $line = "FAIL [{0}] {1}: want [{2}] got [{3}]" -f $app.Name, $name, (Codes $want), (Codes $got)
        $script:fail++
    }
    Write-Host $line
    # Vi tri dat lai trang thai (khong co chu) giup biet vi sao mat ngu canh dau cau.
    if ($line -like 'FAIL*' -and $env:TEXTVN_TSF_TRACE -and (Test-Path $env:TEXTVN_TSF_TRACE)) {
        Get-Content $env:TEXTVN_TSF_TRACE | Select-Object -Last 60 | Where-Object { $_ -notmatch ' chr ' } | Out-Host
    }
    $script:results.Add($line)
    Clear-Verified $app
}

function Open-App([string]$name, [string]$exe) {
    $procName = [System.IO.Path]::GetFileNameWithoutExtension($exe)
    # B5: runner GHA dung chung doi khi mo app cham hon 30 s (2026-10-12, PR #11:
    # "wordpad window not found after 30 s", rerun cung commit xanh). Thu toi da 2 lan;
    # truoc lan 2 chi dong DUNG tien trinh do chinh lan thu truoc mo ra.
    for ($attempt = 1; $attempt -le 2; $attempt++) {
        $before = @(Get-Process -Name $procName -ErrorAction SilentlyContinue | ForEach-Object { $_.Id })
        # Notepad++: moi ca mot tien trinh rieng, khong khoi phuc tai lieu cua ca truoc.
        $p = if ($procName -eq 'notepad++') { Start-Process $exe -ArgumentList '-multiInst', '-nosession' -PassThru } else { Start-Process $exe -PassThru }
        $script:ownedEditor = $p
        $main = [IntPtr]::Zero
        # Never attach to another user's document if the newly started process
        # hands off to an existing editor instance.
        for ($i = 0; $i -lt 60 -and $main -eq [IntPtr]::Zero; $i++) {
            Start-Sleep -Milliseconds 500
            $p.Refresh()
            if (-not $p.HasExited) {
                # Tien trinh da thoat thi MainWindowHandle la $null - khong bang IntPtr.Zero.
                if ($p.MainWindowHandle) { $main = $p.MainWindowHandle }
                continue
            }
            # Notepad Win11: notepad.exe la launcher, thoat ngay; cua so nam o tien trinh
            # Notepad MOI. Dau script da tu choi chay khi co Notepad mo san nen tien trinh
            # moi la cua test, khong phai tai lieu cua nguoi dung.
            $q = Get-Process -Name $procName -ErrorAction SilentlyContinue |
                Where-Object { $before -notcontains $_.Id -and $_.MainWindowHandle -ne [IntPtr]::Zero } |
                Select-Object -First 1
            if ($q) {
                $p = $q
                $script:ownedEditor = $q
                $main = $q.MainWindowHandle
            }
        }
        # B23: tim o soan thao NGAY trong vong thu (truoc day chi cho 5 s ngoai vong lap => runner cham
        # (x86 duoi WOW64, windows-2025) do "edit control not found" du cua so da co). Doc lai
        # MainWindowHandle moi lan: cua so chinh co the doi khi app con dang khoi tao.
        $edit = [IntPtr]::Zero
        if ($main -ne [IntPtr]::Zero) {
            for ($i = 0; $i -lt 40 -and $edit -eq [IntPtr]::Zero; $i++) {
                $edit = [TvKeys]::EditOf($main)
                if ($edit -ne [IntPtr]::Zero) { break }
                Start-Sleep -Milliseconds 250
                $p.Refresh()
                if (-not $p.HasExited -and $p.MainWindowHandle) { $main = $p.MainWindowHandle }
            }
        }
        if ($edit -ne [IntPtr]::Zero) { break }
        if ($main -eq [IntPtr]::Zero) {
            Write-Host "WARN: $name window not found after 30 s (attempt $attempt/2) - slow shared runner (B5)"
        } else {
            Write-Host "WARN: $name edit control not found after 10 s (attempt $attempt/2) - slow shared runner (B23)"
        }
        Get-Process -Name $procName -ErrorAction SilentlyContinue |
            Where-Object { $before -notcontains $_.Id } |
            Stop-Process -Force -ErrorAction SilentlyContinue
    }
    if ($main -eq [IntPtr]::Zero) { throw "$name window not found after 2 x 30 s" }
    if ($edit -eq [IntPtr]::Zero) { throw "$name edit control not found after 2 x 10 s (B23)" }
    @{ Name = $name; Proc = $p; Main = $main; Edit = $edit }
}

# Notepad (Win32 Edit, IMM32 qua CUAS) va WordPad (RichEdit, TSF-aware) neu co.
$apps = @(@{ Name = 'notepad'; Exe = 'notepad.exe' })
$wordpad = Join-Path $env:ProgramFiles 'Windows NT\Accessories\wordpad.exe'
if (Test-Path $wordpad) { $apps += @{ Name = 'wordpad'; Exe = $wordpad } }

# ARM-W5: app bo sung cung kien truc khac (x64 gia lap / x86 tren may ARM64) -
# chung minh duong TIP dung kien truc (forwarder ARM64X -> DLL x64/x86) hoat dong
# trong tien trinh cua kien truc do, khong phai chi DLL ARM64.
foreach ($raw in ($ExtraApps -split ';' | Where-Object { $_ -and $_.Trim() })) {
    $exe = $raw.Trim()
    if (-not (Test-Path $exe)) { throw "extra e2e app missing: $exe" }
    $apps += @{ Name = [System.IO.Path]::GetFileNameWithoutExtension($exe); Exe = (Resolve-Path $exe).Path }
}

# NPP-01 (chu repo yeu cau 2026-12-23): Notepad++ that, cung bo ca go + bang Tro ly + Enter + Bang Emoji.
if ($NotepadPP) {
    if (-not (Test-Path $NotepadPP)) { throw "Notepad++ missing: $NotepadPP" }
    $npp = @{ Name = 'notepad++'; Exe = (Resolve-Path $NotepadPP).Path }
    if ($OnlyNotepadPP) { $apps = @($apps[0], $npp) } else { $apps += $npp }
} elseif ($OnlyNotepadPP) { throw '-OnlyNotepadPP can -NotepadPP <notepad++.exe>' }

# Nhat ky chan doan cua key sink (khong chua noi dung go) - app ke thua bien moi truong.
$trace = Join-Path $env:TEMP 'textvn-tsf-trace.log'
Remove-Item $trace -ErrorAction SilentlyContinue
$env:TEXTVN_TSF_TRACE = $trace

foreach ($a in $apps) {
    Add-Content -Path $trace -Value ("=== " + $a.Name)
    $app = Open-App $a.Name $a.Exe
    Ensure-Focus $app
    Clear-Verified $app

    foreach ($c in $cases) {
        Ensure-Focus $app
        [TvKeys]::Type($c.keys)
        Check $app $c.name $c.want
    }

    # E219: Enter ngay sau chu cuoi xuong dong dung MOT lan, khong mat chu dong tren - ca khi go don dap.
    Ensure-Focus $app
    $twoLines = U 'ch\u00e0o b\u1ea1n\nH\u1ecdc b\u00e0i\n'
    [TvKeys]::Type("chaof banj`nhocj baif`n")
    Check $app 'E219 Enter ngay sau chu cuoi, hai dong' $twoLines
    # Go cung mot luc hai dong: 'h' co the duoc xet truoc khi ung dung kip xuong dong nen tu viet hoa hoac khong; go
    # san chu hoa de chi so chu va thu tu.
    [TvKeys]::TypeBurst("Chaof banj`rHocj baif`r")
    Check $app 'E219 Enter ngay sau chu cuoi, go don dap' (U 'Ch\u00e0o b\u1ea1n\nH\u1ecdc b\u00e0i\n')
    # E222: dung tay sau loat phim nhanh roi go tiep. Tu hoc luu tu moi lam cau hinh nap lai giua cau, chu dau dong moi
    # van phai tu viet hoa.
    [TvKeys]::TypeBurst("Chaof banj`rHocj baif`r")
    Start-Sleep -Milliseconds 400
    [TvKeys]::Type('hocj ')
    Check $app 'E222 go tiep sau loat phim nhanh' (U 'Ch\u00e0o b\u1ea1n\nH\u1ecdc b\u00e0i\nH\u1ecdc ')
    # E227: bam chuot ve dau dong sau dau cham: chu go o do khong phai dau cau moi, va Tab khong duoc sua chu cho khac.
    [TvKeys]::MarkTextStart($app.Edit)
    [TvKeys]::Type('Xong. ')
    Start-Sleep -Milliseconds 600
    [TvKeys]::ClickTextStart($app.Edit, $app.Name -eq 'notepad++')
    Start-Sleep -Milliseconds 600
    [TvKeys]::Type('an ')
    Check $app 'E227 click ve dau dong roi go, khong viet hoa theo cau cu' 'an Xong. '
    # Go lai tu da co: danh sach tu goi y cua Notepad++ bat len giua tu, khong duoc lam mat dau.
    [TvKeys]::Type("Xong. hocj hocj hocj tieengs tieengs vieetj vieetj ")
    Check $app 'NPP-01 go lai tu da co trong bai' (U 'Xong. H\u1ecdc h\u1ecdc h\u1ecdc ti\u1ebfng ti\u1ebfng vi\u1ec7t vi\u1ec7t ')

    # E262 (#533): ho so vi-VN phai dung bo cuc thay the US (0x0409) de hang so 0-9 va = - [ ] khong ra ky tu 042A.
    [TvKeys]::Type('0123456789=-[]')
    Check $app 'E262 hang so va dau = - [ ]' '0123456789=-[]'
    if (-not $Hook -and $app.Name -eq 'notepad') {
        $hklPid = [uint32]0
        $hklTid = [TvKeys]::GetWindowThreadProcessId($app.Main, [ref]$hklPid)
        $hklVal = [TvKeys]::GetKeyboardLayout($hklTid).ToInt64()
        $hklLayout = ($hklVal -shr 16) -band 0xFFFF
        Write-Host ('E262 notepad HKL = 0x{0:X} (layout=0x{1:X4})' -f $hklVal, $hklLayout)
        if ($hklLayout -eq 0x042A) {
            $hklLine = ('FAIL [notepad] E262 HKL khong dung bo cuc 042A: got 0x{0:X}' -f $hklVal)
            $script:fail++
            Write-Host $hklLine
            $script:results.Add($hklLine)
        } else {
            $hklLine = ('PASS [notepad] E262 HKL khong dung bo cuc 042A (0x{0:X})' -f $hklVal)
            Write-Host $hklLine
            $script:results.Add($hklLine)
        }
    }

    # E257 (#520): =15000000bc + Tab -> Muoi lam trieu dong chan (ca Notepad lan Notepad++ CUAS).
    [TvKeys]::Type("=15000000bc`t")
    Check $app 'E257 =15000000bc + Tab' (U 'M\u01b0\u1eddi l\u0103m tri\u1ec7u \u0111\u1ed3ng ch\u1eb5n')

    # E258 (#522): boi den chu loi font mojibake -> Ctrl+Shift+F9 (va giu F9 ~1s) -> 'Tieng Viet' trong Notepad (TSF).
    # Kiem tra ngay sau MOI lan F9 (tap rieng, hold rieng) rang che do tieng Viet KHONG bi tat thanh EN.
    if (-not $Hook -and $app.Name -eq 'notepad') {
        $e258Moji = U 'Ti\u00e1\u00ba\u00bfng Vi\u00e1\u00bb\u2021t'
        $e258Want = U 'Ti\u1ebfng Vi\u1ec7t'
        Set-Clipboard -Value $e258Moji
        [TvKeys]::CtrlKey(0x56)
        Start-Sleep -Milliseconds 200
        [TvKeys]::CtrlKey(0x41)
        Start-Sleep -Milliseconds 150
        [TvKeys]::TranscodeTap()
        Check $app 'E258 Ctrl+Shift+F9 sua loi font' $e258Want
        [TvKeys]::Type('as ')
        Check $app 'E258 sau tap F9 van o che do VN' (U '\u00e1 ')

        Set-Clipboard -Value $e258Moji
        [TvKeys]::CtrlKey(0x56)
        Start-Sleep -Milliseconds 200
        [TvKeys]::CtrlKey(0x41)
        Start-Sleep -Milliseconds 150
        [TvKeys]::TranscodeHold(1000)
        Check $app 'E258 giu Ctrl+Shift+F9 1s' $e258Want
        [TvKeys]::Type('as ')
        Check $app 'E258 sau giu F9 1s van o che do VN' (U '\u00e1 ')
    }

    # Ctrl+Shift: tat tieng Viet roi bat lai. E200: lan bam thu hai ngay sau mot lan doi che do
    # khong duoc bi nuot (bo do tap cua khay tung lo su kien nha Ctrl khi luong UI ban).
    [TvKeys]::CtrlShiftTap()
    [TvKeys]::Type('as ')
    Check $app 'Ctrl+Shift -> EN' 'as '
    [TvKeys]::CtrlShiftTap()
    [TvKeys]::Type('as ')
    Check $app 'Ctrl+Shift -> VN' (U '\u00e1 ')

    # Caps Lock: phim dau viet hoa van la phim dau.
    [TvKeys]::Tap(0x14)
    [TvKeys]::Type('VIEETJ ', $true)
    [TvKeys]::Tap(0x14)
    Check $app 'Caps Lock VIEETJ' (U 'VI\u1ec6T ')

    if ($script:fail -gt 0) {
        $npPid = [uint32]0
        $npTid = [TvKeys]::GetWindowThreadProcessId($app.Main, [ref]$npPid)
        Write-Host ('{0} HKL = 0x{1:X}' -f $app.Name, [TvKeys]::GetKeyboardLayout($npTid).ToInt64())
    }
    Stop-Process -Id $app.Proc.Id -Force -ErrorAction SilentlyContinue
    $script:ownedEditor = $null
}

# ---------------------------------------------------------------------------
# AS-TSF (E212..E218, E217 = Notepad co dien): bang Tro ly o duong go thuong (TSF, khong hook). Moi ca mot cua so moi de cau cua ca
# truoc khong lan sang. Khong go dau cach cuoi: nguoi dung that dung ngay sau chu cuoi (E212).
if (-not $Hook) {
    function Assist-Within([bool]$want, [int]$ms) {
        $ok = Wait-App $app.Main $ms { [TvKeys]::AssistVisible() -eq $want }
        if ($script:appHungMs -gt 0) {
            # Ung dung dung hinh: khong tinh vao han, nhung bo go giu luong giao dien thi van la loi.
            $lines = @(Get-Content $trace)
            $own = Own-SlowMs $lines[[Array]::LastIndexOf($lines, ($lines -like '=== *')[-1])..($lines.Count - 1)]
            Write-Host "AS-TSF [$($app.Name)]: ung dung dung $($script:appHungMs) ms, viec lau nhat cua bo go $own ms"
            if ($own -ge 500) { Assist-Record $app $false "AS-TSF bo go khong giu luong giao dien" "$own ms" }
        }
        return $ok
    }
    function Assist-Record($app, [bool]$ok, [string]$name, [string]$detail) {
        $line = if ($ok) { "PASS [$($app.Name)] $name" } else { "FAIL [$($app.Name)] $name`: $detail" }
        if (-not $ok) { $script:fail++ }
        Write-Host $line
        $script:results.Add($line)
    }
    # Nhu Check nhung khong xoa o soan sau khi so.
    function Assist-Text($app, [string]$name, [string]$want) {
        for ($i = 0; $i -lt 20; $i++) {
            $got = Norm ([TvKeys]::Text($app.Edit))
            if ($got -ceq $want) { break }
            Start-Sleep -Milliseconds 100
        }
        Assist-Record $app ($got -ceq $want) $name "want [$(Codes $want)] got [$(Codes $got)]"
    }
    $asBad = U 't\u00f4i \u0111i \u0111i h\u1ecdc'
    $asGood = U 't\u00f4i \u0111i h\u1ecdc'
    foreach ($a in $apps) {
        foreach ($case in 'alt', 'click', 'space', 'inert', 'esc', 'recall', 'undo', 'away', 'am') {
            Add-Content -Path $trace -Value "=== $($a.Name) AS-TSF $case"
            $failBefore = $script:fail
            $app = Open-App $a.Name $a.Exe
            Ensure-Focus $app
            Clear-Verified $app
            $name = "AS-TSF $case"
            if ($case -eq 'am') {
                [TvKeys]::Type('tooi ddi hocj')
                Assist-Record $app (-not (Assist-Within $true 2500)) "$name cau dung khong hien bang" 'bang hien o cau dung'
            } else {
                $tail = if ($case -eq 'space') { ' ' } else { '' }
                [TvKeys]::MarkTextStart($app.Edit)
                [TvKeys]::Type("tooi ddi ddi hocj$tail")
                $shown = Assist-Within $true 4000
                Assist-Record $app $shown "$name dung go -> bang hien" 'khong thay TextVNAssistOverlay sau 4 s'
                $want = $asGood + $tail
                switch ($case) {
                    # E213
                    'click' { [void][TvKeys]::ClickOverlayButton() }
                    'inert' {
                        # E214: phim khong doi chu (F15, 0xE8) va thoi gian: bang phai con sau 2 s.
                        [TvKeys]::Tap(0x7E); [TvKeys]::Tap(0xE8)
                        Assist-Record $app (-not (Assist-Within $false 2000)) "$name bang van con sau 2 s" 'bang tu tat'
                    }
                    'esc' { [TvKeys]::Tap(0x1B) }
                    # E229: bam chuot (ngan hon nhip do 200 ms cua bang) ve dau dong: bang dong, chu giu nguyen.
                    'away' { [TvKeys]::ClickTextStart($app.Edit, $app.Name -eq 'notepad++') }
                    # E216: Ctrl+Shift+G -> bang chon-sua, Enter ap loi dang chon (khong xuong dong).
                    'recall' {
                        [TvKeys]::Down(0x11); [TvKeys]::Down(0x10); [TvKeys]::Tap(0x47); [TvKeys]::Up(0x10); [TvKeys]::Up(0x11)
                        Start-Sleep -Milliseconds 400
                        [TvKeys]::Tap(0x0D)
                    }
                    default { [TvKeys]::Down(0x12); [TvKeys]::Tap(0x31); [TvKeys]::Up(0x12) }
                }
                if ($case -ne 'inert') {
                    Assist-Record $app (Assist-Within $false 1500) "$name bang dong" 'bang van hien'
                }
                if ($case -eq 'undo') {
                    # E218: Ctrl+Z ngay sau ban sua -> chu cu tro lai.
                    Start-Sleep -Milliseconds 700
                    [TvKeys]::Down(0x11); [TvKeys]::Tap(0x5A); [TvKeys]::Up(0x11)
                    $want = $asBad
                }
                if ($case -eq 'away') {
                    # E231: chu cuoi ("hoc") con dang soan luc bam chuot phai o lai cho cu, chu go tiep la chu moi; ca khi
                    # bam ve truoc lan khi bam ra sau cho dang soan.
                    Assist-Text $app "$name -> chu dang soan o lai cho cu" $asBad
                    [TvKeys]::Type('an bo')
                    [TvKeys]::ClickLineEnd($app.Edit, $app.Name -eq 'notepad++')
                    Assist-Text $app "$name -> bam ra cuoi dong, chu dang soan o lai" "an bo$asBad"
                    [TvKeys]::Type(' xong ')
                    $want = "an bo$asBad xong "
                }
                if ($case -in 'esc', 'inert') {
                    # O EDIT co dien WM_GETTEXT khong tra tu dang soan: go dau cach de chot roi moi so chu.
                    [TvKeys]::Tap(0x20)
                    $want = "$asBad "
                }
                Check $app "$name -> chu dung" $want
            }
            if ($script:fail -gt $failBefore) {
                $lines = @(Get-Content $trace)
                $from = 0
                for ($k = 0; $k -lt $lines.Count; $k++) { if ($lines[$k].StartsWith('=== ')) { $from = $k } }
                $lines[$from..($lines.Count - 1)] | Where-Object { $_ -notmatch ' chr |reset_engine' } |
                    Select-Object -Last 45 | Out-Host
            }
            Stop-Process -Id $app.Proc.Id -Force -ErrorAction SilentlyContinue
            $script:ownedEditor = $null
        }
    }
}

# ---------------------------------------------------------------------------
# EMO-TSF (E221, E223 = lan mo dau o ung dung 32-bit): Bang Emoji trong ung dung (Ctrl+Alt+E) - mui ten + Enter chon emoji, khong xuong dong, chu truoc con du.
if (-not $Hook) {
    foreach ($a in $apps) {
        Add-Content -Path $trace -Value "=== $($a.Name) EMO-TSF"
        $app = Open-App $a.Name $a.Exe
        Ensure-Focus $app
        Clear-Verified $app
        foreach ($k in 1, 2) {
            [TvKeys]::Type('chaof ')
            $traceFrom = @(Get-Content $trace).Count
            $sw = [Diagnostics.Stopwatch]::StartNew()
            $hungMs = 0
            [TvKeys]::Down(0x11); [TvKeys]::Down(0x12); [TvKeys]::Tap(0x45); [TvKeys]::Up(0x12); [TvKeys]::Up(0x11)
            while (-not [TvKeys]::PopupVisible('TextVNEmojiPickerWnd') -and $sw.ElapsedMilliseconds - $hungMs -lt 4000 -and $hungMs -lt 60000) {
                $hungMs += [TvKeys]::WaitResponsive($app.Main, 60000)
                Start-Sleep -Milliseconds 10
            }
            $ms = $sw.ElapsedMilliseconds
            if ($hungMs) {
                # E261: may CI dung hinh thi khong tinh vao han; bo go tu giu luong (nap thu vien ve, E223) thi nhat ky co va van tinh du.
                $own = Own-SlowMs @(Get-Content $trace | Select-Object -Skip $traceFrom)
                Write-Host "EMO-TSF [$($a.Name)] lan ${k}: $ms ms, trong do ung dung dung $hungMs ms, viec lau nhat cua bo go $own ms"
                $ms = [Math]::Max($ms - $hungMs, $own)
            }
            Assist-Record $app ($ms -lt 1500) "EMO-TSF lan $k mo bang" "$ms ms"
            Write-Host "EMO-TSF [$($a.Name)] lan ${k}: bang hien sau $ms ms (gom ~130 ms bam phim)"
            [TvKeys]::Tap(0x27); [TvKeys]::Tap(0x25); [TvKeys]::Tap(0x0D)
            Check $app "EMO-TSF lan $k mui ten + Enter -> chen emoji" (U 'ch\u00e0o \uD83D\uDE02')
            if ($ms -ge 1500) { Get-Content $trace | Select-Object -Last 40 | Out-Host }
            Assist-Record $app (-not [TvKeys]::PopupVisible('TextVNEmojiPickerWnd')) "EMO-TSF lan $k chon xong bang dong" 'bang van mo'
        }
        Stop-Process -Id $app.Proc.Id -Force -ErrorAction SilentlyContinue
        $script:ownedEditor = $null
    }
}

# ---------------------------------------------------------------------------
# CH-TSF (E219, E170, E175, E234): o chat trong Chromium THAT (Edge/Chrome co san tren runner; WebView2 cua Teams cung
# nhan). Go xong chu cuoi, KHONG dau cach, bam Enter MOT lan -> tin phai di. Trang chat-page.html dua ket qua va
# khoang cach compositionend -> Enter ra tieu de cua so.
if (-not $Hook -and -not $OnlyNotepadPP) {
    $pages = @{
        plain = ([uri](Resolve-Path (Join-Path $PSScriptRoot 'chat-page.html')).Path).AbsoluteUri
        diag  = ([uri](Resolve-Path (Join-Path $PSScriptRoot 'chat-editors-diag.html')).Path).AbsoluteUri
    }
    # ck = CKEditor 5, pm = ProseMirror: trinh soan thao that, tai tu CDN. 'multi' = hai dong (Shift+Enter ngay
    # sau chu dang soan) roi Enter: tin phai con du ca dong tren (chu repo bao 2026-12-23).
    # E260: 'refocusbusy' ban 100 ms roi moi tra con tro cho o; phim toi luc nay vao o ma khong qua bo go.
    # E257 (#520): plain/money (contenteditable) va textarea/money (<textarea>) cho Edge & Chrome.
    # E258 (#522): transcode/f9 (contenteditable), transcode-ta/f9 (<textarea>), transcode/f9hold (giu F9 ~1s), transcode-ro/f9ro (ca am chi doc).
    $chatCases = @('plain/enter', 'plain/burst', 'plain/space', 'plain/panel', 'plain/shift', 'refocus/next', 'refocus/next200', 'refocusbusy/next', 'plain/click', 'plain/money', 'textarea/money', 'transcode/f9', 'transcode-ta/f9', 'transcode/f9hold', 'transcode-ro/f9ro') +
        @(foreach ($k in 'plain2', 'ck', 'pm') { foreach ($c in 'enter', 'burst', 'multi', 'multiburst', 'next', 'nextburst') { "$k/$c" } })
    # Firefox co lop TSF rieng, ung dung Qt (Telegram Desktop...) nhan bo go qua IMM32: hai duong khac han Chromium.
    # O chat Qt toi gian, cung giao uoc tieu de voi chat-page.html; can PySide6 (chi may CI cai).
    $qtChat = Join-Path $env:TEMP 'tv-qt-chat.py'
    Set-Content -Path $qtChat -Encoding UTF8 -Value @'
import sys
from PySide6.QtCore import Qt
from PySide6.QtWidgets import QApplication, QPlainTextEdit


class Box(QPlainTextEdit):
    def __init__(self):
        super().__init__()
        self.sent, self.log = [], []
        self.textChanged.connect(self.show_state)
        self.show_state()

    def show_state(self):
        box = self.toPlainText().strip().replace("\n", "|")
        log = " ".join(self.log[-8:]) or "ready"
        self.setWindowTitle(f"TVCHAT sent={len(self.sent)} [{'/'.join(self.sent)}] box=[{box}] {log}")

    def keyPressEvent(self, e):
        if e.key() in (Qt.Key_Return, Qt.Key_Enter):
            self.log.append("D13")
            if not e.modifiers() & Qt.ShiftModifier:
                self.sent.append(self.toPlainText().strip().replace("\n", "|"))
                self.clear()
                self.show_state()
                return
        super().keyPressEvent(e)


app = QApplication(sys.argv)
box = Box()
box.resize(500, 300)
box.show()
box.setFocus()
app.exec()
'@
    $python = (Get-Command python.exe -ErrorAction SilentlyContinue).Source
    if ($python) {
        & $python -c "import importlib.util, sys; sys.exit(importlib.util.find_spec('PySide6') is None)"
        if ($LASTEXITCODE -ne 0) { $python = $null }
    }
    if (-not $python) { Write-Host 'CH-TSF: SKIP Qt - may khong co PySide6' }
    $browsers = @(
        @{ Name = 'msedge'; Exe = "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe" }
        @{ Name = 'chrome'; Exe = "$env:ProgramFiles\Google\Chrome\Application\chrome.exe" }
        @{ Name = 'firefox'; Exe = "$env:ProgramFiles\Mozilla Firefox\firefox.exe"
            Cases = @('plain/enter', 'plain/burst', 'plain/space', 'plain/panel', 'plain/shift', 'refocus/next200', 'ck/next', 'pm/next', 'pm/multi') }
        @{ Name = 'python'; Exe = $python
            Cases = @('plain/enter', 'plain/burst', 'plain/space', 'plain/panel', 'plain/shift', 'plain/multi', 'plain/multiburst', 'plain/next', 'plain/nextburst', 'plain/next3') }
        # E260/E265: Chromium gia lap (tools/win/e2e-editor.c chatbox), tai hien dung luc TSF khong co o nao giu con tro sau Enter.
        @{ Name = 'e2e-editor-x64'; Exe = ($ExtraApps -split ';' | Where-Object { $_ -match 'e2e-editor-x64' } | Select-Object -First 1)
            Cases = @('refocusempty/next', 'refocusnull-noimc/next', 'refocusempty-noimc/next') }
    ) | Where-Object { $_.Exe -and (Test-Path $_.Exe) }
    if (-not $browsers) { Write-Host 'CH-TSF: SKIP - may khong co Edge/Chrome' }
    $cdnDown = $false
    foreach ($b in $browsers) {
        # Mot ho so tam cho moi trinh duyet: chi lan mo dau phai khoi tao (cham, de roi phim dau).
        $profileBase = Join-Path $env:TEMP ('tv-chat-' + [guid]::NewGuid().ToString('N'))
        $userData = $profileBase
        $settleMs = 4000
        $queue = New-Object System.Collections.Generic.List[string]
        $(if ($b.Cases) { $b.Cases } else { $chatCases }) | ForEach-Object { $queue.Add($_) }
        $reopened = @{}
        $late = 0
        for ($q = 0; $q -lt $queue.Count; $q++) {
            $full = $queue[$q]
            $kind, $case = $full -split '/'
            if ($cdnDown -and $kind -in 'ck', 'pm') { continue }
            $page = if ($kind -eq 'plain') { $pages.plain } elseif ($kind -like 'refocus*' -or $kind -eq 'textarea' -or $kind -like 'transcode*') { "$($pages.plain)#$kind" } else { "$($pages.diag)#$($kind -replace '2$', '')" }
            Add-Content -Path $trace -Value "=== $($b.Name) CH-TSF $full"
            $proc = $null
            # Trinh duyet doi khi thoat ngay khi vua mo (tien trinh cu cua ho so chua dong han): mo lai voi ho so moi.
            for ($try = 0; $try -lt 3 -and -not $proc; $try++) {
                if ($try -gt 0) {
                    Write-Host "CH-TSF ${full}: mo lai trinh duyet (lan $($try + 1))"
                    # E240: cua so cua lan truoc mo muon se gianh ban phim voi cua so moi -> dong han truoc khi mo lai.
                    Profile-Procs $b.Name $marker | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
                    $userData = $profileBase + '-' + ($full -replace '/', '-') + "-$try"
                    $settleMs = 4000
                }
                $marker = if ($b.Name -eq 'python') { $qtChat } elseif ($b.Name -eq 'e2e-editor-x64') { 'chatbox' } else { $userData }
                $launch = if ($b.Name -eq 'python') { @("`"$qtChat`"") } elseif ($b.Name -eq 'e2e-editor-x64') { @("chatbox-$kind") } elseif ($b.Name -eq 'firefox') {
                    # Ho so moi, khong trang chao, khong hoi trinh duyet mac dinh.
                    New-Item -ItemType Directory -Force $userData | Out-Null
                    Set-Content -Path (Join-Path $userData 'user.js') -Encoding ASCII -Value @(
                        'user_pref("browser.aboutwelcome.enabled", false);'
                        'user_pref("browser.shell.checkDefaultBrowser", false);'
                        'user_pref("browser.startup.homepage_override.mstone", "ignore");'
                        'user_pref("browser.sessionstore.resume_from_crash", false);'
                        'user_pref("datareporting.policy.dataSubmissionEnabled", false);'
                        'user_pref("termsofuse.bypassNotification", true);'
                        'user_pref("toolkit.startup.max_resumed_crashes", -1);'
                        'user_pref("toolkit.telemetry.reportingpolicy.firstRun", false);')
                    @('-no-remote', '-profile', "`"$userData`"", '-new-window', $page)
                } else { @("--user-data-dir=`"$userData`"", '--no-first-run', '--no-default-browser-check', '--disable-session-crashed-bubble', '--do-not-de-elevate', "--app=$page") }
                # E261: trinh duyet dang tu cap nhat thi khoa tep cua no vai giay; cho xong roi mo, khong tinh la loi bo go.
                $unlock = [Diagnostics.Stopwatch]::StartNew()
                while ($true) {
                    try { Start-Process $b.Exe -ArgumentList $launch -ErrorAction Stop | Out-Null; break } catch {
                        if ($unlock.ElapsedMilliseconds -gt 60000) { throw }
                        Write-Host "CH-TSF ${full}: $($b.Name) dang bi khoa, thu lai :: $($_.Exception.Message)"
                        Start-Sleep -Seconds 2
                    }
                }
                # Trinh duyet con chay thi cho toi 60 s (may CI ban o dia); da thoat thi mo lai ngay.
                $opening = [Diagnostics.Stopwatch]::StartNew()
                for ($i = 1; $opening.ElapsedMilliseconds -lt 60000 -and -not $proc; $i++) {
                    if ($i % 10 -eq 0 -and -not (Profile-Procs $b.Name $marker)) { break }
                    Start-Sleep -Milliseconds 500
                    $proc = Get-Process -Name $b.Name -ErrorAction SilentlyContinue |
                        Where-Object { $_.MainWindowTitle -like 'TVCHAT sent=*' } | Select-Object -First 1
                }
                $loading = Get-Process -Name $b.Name -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowTitle -like 'TVCHAT loading*' }
                if ($loading) { break }
            }
            if (-not $proc -and $loading) {
                # Trang mo duoc nhung khong tai duoc trinh soan thao tu CDN: mang, khong phai loi go. plain/* van chan loi.
                Write-Host "SKIP [$($b.Name)] CH-TSF $full :: khong tai duoc trinh soan thao"
                $loading | Stop-Process -Force -ErrorAction SilentlyContinue
                $cdnDown = $true
                continue
            }
            if (-not $proc) {
                $seen = Get-Process -Name $b.Name -ErrorAction SilentlyContinue | ForEach-Object { "[$($_.MainWindowTitle)]" } | Select-Object -Unique
                $script:fail++
                $line = "FAIL [$($b.Name)] CH-TSF $full :: khong mo duoc trang chat, tieu de thay: $($seen -join ' ')"
                Write-Host $line; $script:results.Add($line)
                break
            }
            $win = $proc.MainWindowHandle
            $app = @{ Name = $b.Name; Proc = $proc; Main = $win; Edit = $win }
            Ensure-Focus $app
            Start-Sleep -Milliseconds $settleMs
            $settleMs = 1000
            # E239: Firefox vua mo co luc dung hinh toi 20 s (doc, ghi ho so tren o dia cham); go khi no da chay lai.
            $hungAt = [TvKeys]::WaitResponsive($win, 60000)
            if ($hungAt) { Write-Host "CH-TSF ${full}: ung dung dung $hungAt ms truoc khi go" }
            $text = U 'ch\u00e0o b\u1ea1n'
            switch ($case) {
                'burst' { [TvKeys]::TypeBurst("chaof banj`r") }
                'space' { [TvKeys]::Type('chaof banj '); [TvKeys]::Tap(0x0D) }
                'panel' {
                    # Bang Tro ly dang hien: Enter van gui tin nguyen van, khong sua ho.
                    [TvKeys]::Type('tooi ddi ddi hocj')
                    [void](Wait-App $win 4000 { [TvKeys]::AssistVisible() })
                    Write-Host "CH-TSF panel: bang hien = $([TvKeys]::AssistVisible())"
                    [TvKeys]::Tap(0x0D)
                    $text = U 't\u00f4i \u0111i \u0111i h\u1ecdc'
                }
                'shift' { [TvKeys]::Type('chaof banj'); [TvKeys]::Down(0x10); [TvKeys]::Tap(0x0D); [TvKeys]::Up(0x10) }
                'click' {
                    # E227: con tro nhay ve dau dong sau 'Xong. ' -> chu moi khong duoc viet hoa theo cau cu.
                    [TvKeys]::Type('Xong. '); Start-Sleep -Milliseconds 600
                    [TvKeys]::ClickClient([TvKeys]::RenderHost($win), 10, 20); Start-Sleep -Milliseconds 600
                    [TvKeys]::Type('an '); [TvKeys]::Tap(0x0D)
                    $text = 'an Xong.'
                }
                'money' {
                    # E257 (#520): =15000000bc + Tab -> Muoi lam trieu dong chan (Edge/Chrome contenteditable & textarea).
                    [TvKeys]::Type("=15000000bc`t")
                    $text = U 'M\u01b0\u1eddi l\u0103m tri\u1ec7u \u0111\u1ed3ng ch\u1eb5n'
                }
                'f9' {
                    # E258 (#522): boi den chu loi font (Ctrl+A) -> Ctrl+Shift+F9 -> 'Tieng Viet', roi go ' as ' -> 'Tieng Viet a-sac' (khong doi VI->EN).
                    [TvKeys]::CtrlKey(0x41)
                    Start-Sleep -Milliseconds 150
                    [TvKeys]::TranscodeTap()
                    $f9Mid = U 'Ti\u1ebfng Vi\u1ec7t'
                    [void](Wait-App $win 4000 { [TvKeys]::Title($win).Normalize([Text.NormalizationForm]::FormC).StartsWith("TVCHAT sent=0 [] box=[$f9Mid] ", [StringComparison]::Ordinal) })
                    [TvKeys]::Type(' as ')
                    $text = U 'Ti\u1ebfng Vi\u1ec7t \u00e1'
                }
                'f9hold' {
                    # E258 (#522): giu Ctrl+Shift+F9 ~1s (tu lap phim) van chuyen ma dung va go tiep ' as ' van o che do VN.
                    [TvKeys]::CtrlKey(0x41)
                    Start-Sleep -Milliseconds 150
                    [TvKeys]::TranscodeHold(1000)
                    $f9Mid = U 'Ti\u1ebfng Vi\u1ec7t'
                    [void](Wait-App $win 4000 { [TvKeys]::Title($win).Normalize([Text.NormalizationForm]::FormC).StartsWith("TVCHAT sent=0 [] box=[$f9Mid] ", [StringComparison]::Ordinal) })
                    [TvKeys]::Type(' as ')
                    $text = U 'Ti\u1ebfng Vi\u1ec7t \u00e1'
                }
                'f9ro' {
                    # E258 (#522) ca am: o chi doc (<textarea readonly>) khong bi sua va khong nhan ky tu ghi de.
                    # E263 (#534): phim Ctrl+Shift+F9 tren o chi doc (khong ngu canh TSF) khong duoc doi VI->EN;
                    # ca tiep theo (plain2/enter) go 'chaof banj' se bat ngay neu bi tat tieng Viet.
                    [TvKeys]::CtrlKey(0x41)
                    Start-Sleep -Milliseconds 150
                    [TvKeys]::TranscodeTap()
                    $text = U 'Ti\u00e1\u00ba\u00bfng Vi\u00e1\u00bb\u2021t'
                }
                'next3' {
                    # E241: ba tin don mot loat vao ung dung Qt - chu sau moi Enter phai cho Enter do toi o nhap.
                    [TvKeys]::TypeBurst("chaof banj`rddi hocj`rveef nhaf`r")
                    $text = U 'ch\u00e0o b\u1ea1n/\u0111i h\u1ecdc/v\u1ec1 nh\u00e0'
                    break
                }
                { $_ -like 'next*' } {
                    # Go tiep ngay sau Enter: tin truoc di du, chu cua tin sau khong lan vao va khong mat.
                    # E232: 'next' go chu dau 40 ms sau Enter, dung luc o chat bo roi tra con tro; 'next<ms>' nghi them.
                    if ($case -match '^next(\d*)$') {
                        [TvKeys]::Type("chaof banj`n")
                        if ($Matches[1]) {
                            # Tinh tu luc trang gui xong tin dau: Firefox moi mo co luc dung hinh roi xu ly don ca loat phim,
                            # khi do phim toi dung luc o chat bo con tro va khong o nao nhan, ban phim nao cung vay.
                            $pause = [int]$Matches[1]
                            # E239: voi trang 'refocus', cho ca luc con tro da ve lai o chat (B roi F).
                            $back = if ($kind -like 'refocus*') { '^TVCHAT sent=1 .* B .*F( |$)' } else { '^TVCHAT sent=1 ' }
                            [void](Wait-App $win 10000 { [TvKeys]::Title($win) -match $back })
                            Start-Sleep -Milliseconds $pause
                        }
                        [TvKeys]::Type("ddi hocj`n")
                    } else { [TvKeys]::TypeBurst("chaof banj`rddi hocj`r") }
                    $text = U 'ch\u00e0o b\u1ea1n/\u0111i h\u1ecdc'
                }
                { $_ -like 'multi*' } {
                    [TvKeys]::Type('chaof banj'); [TvKeys]::Down(0x10); [TvKeys]::Tap(0x0D); [TvKeys]::Up(0x10)
                    if ($case -eq 'multi') { [TvKeys]::Type('hocj baif'); [TvKeys]::Tap(0x0D) } else { [TvKeys]::TypeBurst("hocj baif`r") }
                    $text = U 'ch\u00e0o b\u1ea1n|h\u1ecdc b\u00e0i'
                }
                default { [TvKeys]::Type('chaof banj'); [TvKeys]::Tap(0x0D) }
            }
            $count = if ($case -eq 'next3') { 3 } elseif ($case -like 'next*') { 2 } else { 1 }
            # Trinh duyet moi mo co luc dung hinh vai giay roi moi xu ly loat phim (E236: Chrome dung 3,7 s; do rieng
            # Chrome khong co TextVN cung khung). Ca 'shift' khong gui tin nen chi cho 2 s nhu cu.
            $wait = [Diagnostics.Stopwatch]::StartNew()
            $limit = if ($case -eq 'shift' -and $b.Name -ne 'firefox') { 2000 } else { 10000 }
            if ($case -in 'money', 'f9', 'f9hold') {
                [void](Wait-App $win $limit { [TvKeys]::Title($win).Normalize([Text.NormalizationForm]::FormC).StartsWith("TVCHAT sent=0 [] box=[$text] ", [StringComparison]::Ordinal) })
            } elseif ($case -eq 'f9ro') {
                Start-Sleep -Milliseconds 1500
            } else {
                [void](Wait-App $win $limit { [TvKeys]::Title($win) -like "TVCHAT sent=$count *" })
            }
            if ($script:appHungMs) { Write-Host "CH-TSF ${full}: ung dung dung $($script:appHungMs) ms trong luc cho" }
            $hungMs = $script:appHungMs
            $waitMs = $wait.ElapsedMilliseconds - $hungMs
            Start-Sleep -Milliseconds 300
            $title = [TvKeys]::Title($win).Normalize([Text.NormalizationForm]::FormC)
            $ok = if ($case -eq 'shift') { $title.StartsWith('TVCHAT sent=0 ') -and $title -notmatch ' ready( |$)' } elseif ($case -eq 'money') {
                $title.StartsWith("TVCHAT sent=0 [] box=[$text] ", [StringComparison]::Ordinal)
            } elseif ($case -in 'f9', 'f9hold') {
                $title.StartsWith("TVCHAT sent=0 [] box=[$text] ", [StringComparison]::Ordinal) -and ($title -cmatch ' touched( |$)')
            } elseif ($case -eq 'f9ro') {
                $title.StartsWith("TVCHAT sent=0 [] box=[$text] romut=0 ", [StringComparison]::Ordinal) -and ($title -cmatch ' touched( |$)')
            } elseif ($kind -like 'refocus*') {
                # E227: gui xong go tiep, chu dau tin sau tu viet hoa nhu sau moi lan Enter.
                # E227: moc dau dong chi giu 1 giay sau Enter. Trinh duyet dung hinh lau hon moi nhan Enter (D13+ms trong nhat ky
                # trang) thi chu thuong la dung luat; chu va thu tu van phai dung.
                $sentLate = $title -cmatch ' D13\+(\d+) B F ' -and [int]$Matches[1] -ge 900
                if ($sentLate) { Write-Host "CH-TSF ${full}: trinh duyet nhan Enter sau $($Matches[1]) ms, khong xet chu hoa dau tin" }
                $wantTitle = "TVCHAT sent=$count [" + (U 'ch\u00e0o b\u1ea1n/\u0110i h\u1ecdc') + '] '
                if ($sentLate) { $title.StartsWith($wantTitle, [StringComparison]::OrdinalIgnoreCase) } else { $title.StartsWith($wantTitle) }
            } elseif ($case -eq 'click') { $title.StartsWith("TVCHAT sent=$count [$text] ")
            } else { $title.ToLowerInvariant().StartsWith("tvchat sent=$count [$text] ") }
            $caseTrace = @(Get-Content $trace)
            $from = [Array]::LastIndexOf($caseTrace, "=== $($b.Name) CH-TSF $full")
            if ($from -ge 0) { $caseTrace = $caseTrace[$from..($caseTrace.Count - 1)] }
            if ($b.Name -eq 'e2e-editor-x64') {
                # E260: ca nay chi co nghia khi chu tho da vao o roi duoc go lai.
                $took = @($caseTrace -match 'raw keys taken back: true').Count
                Write-Host "CH-TSF ${full}: so lan go chu tho = $took, $($title -replace '^.* raw=', 'raw=')"
                if (-not $took -or $title -notmatch ' raw=[1-9]') { $ok = $false }
            }
            if ($ok -and $case -notin 'shift', 'f9ro' -and $b.Name -ne 'firefox' -and ($waitMs -gt 2000 -or $hungMs -ge 1000)) {
                # E236: cho lau hon khong duoc che loi cham cua bo go. Chinh bo go giu luong phim, hoac trinh duyet nay
                # cham tu lan thu hai tro di, thi van la loi.
                if ($waitMs -gt 2000) { $late++ }
                $own = Own-SlowMs $caseTrace
                Write-Host "CH-TSF ${full}: tin di cham $waitMs ms (chua ke $hungMs ms trinh duyet dung hinh), viec lau nhat cua bo go $own ms, lan cham thu $late"
                if ($own -ge 500 -or $late -gt 1) { $ok = $false }
            }
            $line = if ($ok) { "PASS [$($b.Name)] CH-TSF $full" } else { "FAIL [$($b.Name)] CH-TSF $full" }
            if (-not $ok -and -not $reopened[$full] -and $title -match '^TVCHAT sent=0 .* ready( \S+ Mozilla Firefox)?$') {
                # Trang chua nhan MOT su kien phim nao (ke ca chu): cua so chua co ban phim, chua thu duoc gi. Mo lai dung
                # mot lan; lan hai van the thi la loi that (bo go nuot phim). Firefox them ten minh vao cuoi tieu de.
                Write-Host "CH-TSF ${full}: trang khong nhan phim nao, mo lai mot lan :: $title"
                $reopened[$full] = $true
                $queue.Insert($q + 1, $full)
                Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
                Start-Sleep -Milliseconds 500
                continue
            }
            if (-not $ok) { $script:fail++ }
            Write-Host "$line :: $title"
            $script:results.Add($line)
            if (-not $ok -and $case -notin 'shift', 'money', 'f9', 'f9hold', 'f9ro') {
                # Nguoi dung se bam Enter lan nua: ghi lai o chat con gi (mat dong tren?).
                [TvKeys]::Tap(0x0D); Start-Sleep -Milliseconds 800
                Write-Host "CH-TSF $full Enter lan 2 :: $([TvKeys]::Title($win))"
            }
            # Khi do hoac cham: in ca nhat ky cua ca nay (chi thoi diem va loai phim, khong co chu) de biet dung o dau.
            if (-not $ok -or ($waitMs -gt 2000 -and $case -notin 'shift', 'f9ro')) { $caseTrace | Select-Object -Last 150 | Out-Host }
            elseif ($b.Name -eq 'e2e-editor-x64') { $caseTrace | Out-Host }
            elseif ($case -in 'click', 'money', 'f9', 'f9hold', 'f9ro' -or $kind -like 'refocus*') { Get-Content $trace | Select-Object -Last 45 | Where-Object { $_ -notmatch ' chr ' } | Out-Host }
            else { Get-Content $trace | Select-Object -Last 12 | Where-Object { $_ -match 'vk0D' } | Out-Host }
            Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
            Start-Sleep -Milliseconds 500
        }
        Remove-Item -Path "$profileBase*" -Recurse -Force -ErrorAction SilentlyContinue
    }
    # Viec chay lau tren luong go (nap cau hinh, xu ly phim): in ca khi PASS de biet o nhap dung o dau.
    # Kem 12 dong truoc moi lan de biet do la phim nao, chang nao, va dong 'app-time' (E261) ngay sau.
    $all = @(Get-Content $trace)
    for ($k = 0; $k -lt $all.Count; $k++) {
        if ($all[$k] -match ' slow ') { "--- slow @ $k"; $all[[Math]::Max(0, $k - 12)..[Math]::Min($all.Count - 1, $k + 1)] | Where-Object { $_ -notmatch ' ctx ' } }
    }
}

# ---------------------------------------------------------------------------
# HK-01..HK-10 (E186..E192): ma tran loi kinh dien cua bo go dung hook (UniKey/EVKey/OpenKey) - chi
# che do -Hook. Phan tich + DFMEA/DRBFM: docs/release/HOOK-0.2.118-DFMEA-DRBFM.md.
# Moi ca co doi chung duong (positive) va ca bien; ca am (negative) chung minh hook KHONG can thiep.
if ($Hook -and $NotepadPP) {
    # NPP-01 o che do tuong thich (E220: danh sach goi y tu cua Notepad++ khong duoc lam mat cau dang giu): bang Tro ly va Bang Emoji cua khay trong Notepad++.
    $nppBad = U 't\u00f4i \u0111i \u0111i h\u1ecdc '
    foreach ($case in 'alt', 'esc', 'am', 'emoji') {
        $app = Open-App $npp.Name $npp.Exe
        Ensure-Focus $app
        Clear-Verified $app
        Start-Sleep -Milliseconds 300
        $ok = $true; $want = $nppBad
        if ($case -eq 'emoji') {
            [TvKeys]::Down(0x11); [TvKeys]::Down(0x12); [TvKeys]::Tap(0x45); [TvKeys]::Up(0x12); [TvKeys]::Up(0x11)
            for ($i = 0; $i -lt 40 -and -not [TvKeys]::PopupVisible('TextVNTrayEmojiPopup'); $i++) { Start-Sleep -Milliseconds 100 }
            $ok = [TvKeys]::PopupVisible('TextVNTrayEmojiPopup')
            [TvKeys]::Tap(0x27); [TvKeys]::Tap(0x25); [TvKeys]::Tap(0x0D)
            $want = U '\uD83D\uDE02'
        } else {
            [TvKeys]::Type($(if ($case -eq 'am') { 'tooi ddi hocj ' } else { 'tooi ddi ddi hocj ' }))
            for ($i = 0; $i -lt 30 -and -not [TvKeys]::AssistVisible(); $i++) { Start-Sleep -Milliseconds 100 }
            $ok = [TvKeys]::AssistVisible() -eq ($case -ne 'am')
            if ($case -eq 'alt') { [TvKeys]::Down(0x12); [TvKeys]::Tap(0x31); [TvKeys]::Up(0x12) }
            if ($case -eq 'esc') { [TvKeys]::Tap(0x1B) }
            if ($case -in 'alt', 'am') { $want = U 't\u00f4i \u0111i h\u1ecdc ' }
        }
        $line = if ($ok) { "PASS [notepad++] HK-NPP $case bang" } else { "FAIL [notepad++] HK-NPP $case bang hien/an sai" }
        if (-not $ok) { $script:fail++ }
        Write-Host $line; $script:results.Add($line)
        Check $app "HK-NPP $case -> chu dung" $want
        Stop-Process -Id $app.Proc.Id -Force -ErrorAction SilentlyContinue
        $script:ownedEditor = $null
    }
}
if ($Hook -and -not $OnlyNotepadPP) {
    $editorExe = @($ExtraApps -split ';' | Where-Object { $_ -and $_.Trim() -match 'e2e-editor-x64' } | Select-Object -First 1)
    if (-not $editorExe) { throw 'HK: -Hook can e2e-editor-x64.exe (TEXTVN_E2E_EXTRA_EDITORS) cho ma tran hook' }
    $editorExe = (Resolve-Path $editorExe[0].Trim()).Path

    function Open-Editor([string]$mode, [string]$launcher) {
        $before = @(Get-Process -Name 'e2e-editor-x64' -ErrorAction SilentlyContinue | ForEach-Object { $_.Id })
        if ($launcher -eq 'medium') {
            # HK-04: tien trinh integrity THAP hon (medium, S-1-16-8192). runas /trustlevel KHONG ha
            # integrity tren runner (CI vong 3: van 0x3000) - dung token nhan doi + ha nhan.
            [void][TvKeys]::StartAtIntegrity($editorExe, $mode, 'S-1-16-8192')
        } elseif ($mode) {
            Start-Process -FilePath $editorExe -ArgumentList $mode | Out-Null
        } else {
            Start-Process -FilePath $editorExe | Out-Null
        }
        for ($i = 0; $i -lt 60; $i++) {
            Start-Sleep -Milliseconds 250
            $q = Get-Process -Name 'e2e-editor-x64' -ErrorAction SilentlyContinue |
                Where-Object { $before -notcontains $_.Id -and $_.MainWindowHandle -ne [IntPtr]::Zero } |
                Select-Object -First 1
            if ($q) {
                $edit = [TvKeys]::EditOf($q.MainWindowHandle)
                if ($edit -ne [IntPtr]::Zero) {
                    $script:ownedEditor = $q
                    $app = @{ Name = "hk-$mode$launcher"; Proc = $q; Main = $q.MainWindowHandle; Edit = $edit }
                    $title = [TvKeys]::Title($q.MainWindowHandle)
                    # E201: editor dat tieu de che do SAU khi nap layout (US-Intl co the mat vai giay lan dau);
                    # cho toi 5 s truoc khi ket luan editor khong nhan che do.
                    for ($t = 0; $mode -and $title -eq 'TextVN E2E Editor' -and $t -lt 50; $t++) {
                        Start-Sleep -Milliseconds 100
                        $title = [TvKeys]::Title($q.MainWindowHandle)
                    }
                    Write-Host "HK editor '$mode' ($launcher): pid $($q.Id) IL=0x$('{0:X}' -f [TvKeys]::ProcessIntegrity($q.Id)) title [$title]"
                    if ($mode -and $title -eq 'TextVN E2E Editor') { throw "HK: e2e-editor khong nhan che do '$mode' (title [$title])" }
                    Ensure-Focus $app
                    Clear-Verified $app
                    # Nguoi dung that khong go trong 0,3 s dau sau khi cua so hien: cho probe o nhap.
                    Start-Sleep -Milliseconds 300
                    return $app
                }
            }
        }
        throw "HK: khong mo duoc e2e-editor che do '$mode' ($launcher)"
    }
    function Close-Editor($app) {
        Stop-Process -Id $app.Proc.Id -Force -ErrorAction SilentlyContinue
        $script:ownedEditor = $null
        Start-Sleep -Milliseconds 300
    }
    function Record([bool]$ok, [string]$name, [string]$detail) {
        $line = if ($ok) { "PASS [hook] $name" } else { "FAIL [hook] $name`: $detail" }
        if (-not $ok) { $script:fail++ }
        Write-Host $line
        $script:results.Add($line)
    }
    function Poll-Text($app, [scriptblock]$ok) {
        $got = ''
        for ($i = 0; $i -lt 20; $i++) {
            Start-Sleep -Milliseconds 200
            $got = Norm ([TvKeys]::Text($app.Edit))
            if (& $ok $got) { return $got }
        }
        return $got
    }

    # --- [E186] HK-01 click chuot giua tu (ca am cua loi cu: Backspace xoa nham cho moi) ---
    $app = Open-Editor '' ''
    # (vieet + Space ra lai 'vieet': engine tra nguyen van tu khong phai tieng Viet - dung chuan.)
    [TvKeys]::Type('vieetj ')
    Check $app 'HK-01 doi chung: vieetj -> Viet nang (khong click)' (U 'vi\u1ec7t ')
    [TvKeys]::Type('ab vie')
    [TvKeys]::ClickClient($app.Edit, 2, 4)   # dau dong: con tro nhay ve dau
    [TvKeys]::Type('e')
    $base = 'ab vie'
    $got = Poll-Text $app { param($t) $t.Length -eq 7 }
    $okClick = $false
    for ($k = 0; $k -lt $got.Length; $k++) { if ($got[$k] -eq 'e' -and $got.Remove($k, 1) -ceq $base) { $okClick = $true } }
    Record $okClick 'HK-01 click chuot giua tu -> chu sau click la chu moi, khong xoa nham' "got [$(Codes $got)]"
    Clear-Verified $app
    # Bien: click roi go tiep mot tu day du o cho moi van co dau.
    [TvKeys]::Type('ab')
    [TvKeys]::ClickClient($app.Edit, 2, 4)
    [TvKeys]::Type('dduocj ')
    $got = Poll-Text $app { param($t) $t -ceq ((U '\u0111\u01b0\u1ee3c ') + 'ab') }
    Record ($got -ceq ((U '\u0111\u01b0\u1ee3c ') + 'ab')) 'HK-01 bien: click ve dau dong roi go tu moi' "got [$(Codes $got)]"
    Clear-Verified $app

    # --- HK-10 Backspace / mui ten giua tu (engine) ---
    [TvKeys]::Type('vieet<j ')
    Check $app 'HK-10 Backspace giua tu: vieet BS j -> vie nang' (U 'vi\u1ec7 ')
    [TvKeys]::Type('vie{e ')
    Check $app 'HK-10 mui ten trai giua tu: khong bien doi o vi tri moi' 'vie e'

    # --- HK-09 go don dap (mot lan SendInput) ---
    [TvKeys]::TypeBurst('dduocj Vieetj Nam ')
    Check $app 'HK-09 go nhanh lien mot lan SendInput giu dung thu tu' (U '\u0111\u01b0\u1ee3c Vi\u1ec7t Nam ')

    # --- [E188] HK-03 Windows go hook am tham -> tu cai lai ---
    $drop = [System.Threading.EventWaitHandle]::OpenExisting('Local\TextVNHookE2EDropHooks')
    [void]$drop.Set()
    Start-Sleep -Milliseconds 1200          # watchdog 500 ms go hook ban phim (gia lap Windows)
    Ensure-Focus $app
    [TvKeys]::Type('dd')
    Check $app 'HK-03 doi chung: hook bi go -> phim di nguyen (gia lap co tac dung)' 'dd'
    Start-Sleep -Milliseconds 3000          # >= 1 s yen + 500 ms nhip watchdog
    Ensure-Focus $app
    [TvKeys]::Type('dduocj ')
    Check $app 'HK-03 tu cai lai hook sau khi Windows go' (U '\u0111\u01b0\u1ee3c ')
    $drop.Dispose()
    Close-Editor $app

    # --- [E192] HK-07 chu khong bien doi giu VK that (game, phim tat mot chu) ---
    $app = Open-Editor 'vkprobe' ''
    [TvKeys]::Type('hello ')
    Check $app 'HK-07 hello van ra hello' 'hello '
    $t = [TvKeys]::Title($app.Main)
    Record ($t -ceq 'pkt=0') 'HK-07 chu khong bien doi den app bang VK that (0 VK_PACKET)' "title [$t]"
    [TvKeys]::Type('as ')
    Check $app 'HK-07 doi chung: chu bien doi van ra dau' (U '\u00e1 ')
    Close-Editor $app

    # --- [E187] HK-02 o tu hoan tat (thanh dia chi Chrome/Edge, Excel, Run) ---
    $app = Open-Editor 'autocomplete' ''
    [TvKeys]::Type('d')
    $g = Poll-Text $app { param($t) $t -ceq 'dropbox.com' }
    Record ($g -ceq 'dropbox.com') 'HK-02 doi chung: o tu hoan tat that su goi y' "got [$(Codes $g)]"
    [TvKeys]::Type('duowngf ')
    Check $app 'HK-02 dd khi dang co goi y boi den -> d gach (khong ra dd/d+d gach)' (U '\u0111\u01b0\u1eddng ')
    # Moi ca ket thuc bang dau cach: Check xoa o bang WM_SETTEXT (hook khong thay), tu chua chot
    # se bi engine noi tiep sang ca sau.
    [TvKeys]::Type('vieetj ')
    Check $app 'HK-02 goi y giua tu (vie -> viet.vn) van ra viet nang' (U 'vi\u1ec7t ')
    [TvKeys]::Type('hello ')
    Check $app 'HK-02 am: chu khong bien doi khong bi chen ky tu dem' 'hello '
    Close-Editor $app

    # --- HK-08 o mat khau: hook khong bao gio bien doi ---
    $app = Open-Editor 'password' ''
    [TvKeys]::Type('dduocj ')
    $t = ''
    for ($i = 0; $i -lt 20 -and $t -cne 'TVN[dduocj ]'; $i++) { Start-Sleep -Milliseconds 200; $t = [TvKeys]::Title($app.Main) }
    Record ($t -ceq 'TVN[dduocj ]') 'HK-08 o mat khau: phim di nguyen, khong dau' "title [$t]"
    Close-Editor $app

    # --- [E235] HK-12 vua chuyen cua so da go NGAY: tu dau van co dau, o mat khau van di nguyen ---
    $pw = Open-Editor 'password' ''
    $app = Open-Editor '' ''
    $raw = 0; $last = ''
    for ($k = 1; $k -le 5; $k++) {
        [TvKeys]::Clear($app.Edit)
        Ensure-Focus $pw
        [TvKeys]::Type('dduocj ')
        Start-Sleep -Milliseconds 300
        Ensure-Focus $app
        [TvKeys]::Type('dduocj ')
        $last = Poll-Text $app { param($t) $t -ceq (U '\u0111\u01b0\u1ee3c ') }
        if ($last -cne (U '\u0111\u01b0\u1ee3c ')) { $raw++ }
    }
    Record ($raw -eq 0) 'HK-12 chuyen cua so roi go ngay: tu dau co dau (5 luot)' "$raw/5 luot sai, luot cuoi [$last]"
    $t = [TvKeys]::Title($pw.Main)
    Record ($t -ceq "TVN[$('dduocj ' * 5)]") 'HK-12 am: o mat khau go ngay van di nguyen (5 luot)' "title [$t]"
    $native = @(Get-Content $hookDiag | Where-Object { $_ -match 'native gen=' })
    Record (@($native -match 'sec=NonSecure').Count -ge 5 -and @($native -match 'sec=Secure').Count -ge 5) 'HK-12 doi chung: o Edit biet ngay, khong cho UI Automation' "$($native.Count) dong native"
    Close-Editor $app
    Close-Editor $pw

    # --- [E209] HK-11 Tro ly o che do hook: dung go thi hien bang goi y ---
    function Wait-Assist([bool]$want, [int]$ms) {
        for ($i = 0; $i -lt $ms / 100; $i++) {
            if ([TvKeys]::AssistVisible() -eq $want) { return $true }
            Start-Sleep -Milliseconds 100
        }
        return $false
    }
    # Xoa o bang WM_SETTEXT hook khong thay; click de engine bat dau cau moi (HK-01).
    function Clear-Sentence($app) { Clear-Verified $app; [TvKeys]::ClickClient($app.Edit, 2, 4) }
    $app = Open-Editor '' ''
    $bad = U 't\u00f4i \u0111i \u0111i h\u1ecdc '
    $good = U 't\u00f4i \u0111i h\u1ecdc '
    [TvKeys]::Type('tooi ddi ddi hocj ')
    Record (Wait-Assist $true 4000) 'HK-11 cau lap tu, dung go -> bang goi y hien' 'khong thay TextVNAssistOverlay sau 4 s'
    [TvKeys]::Down(0x12); [TvKeys]::Tap(0x31); [TvKeys]::Up(0x12)
    $got = Poll-Text $app { param($t) $t -ceq $good }
    Record ($got -ceq $good) 'HK-11 Alt+1 -> sua dung cau, khong mat chu' "got [$(Codes $got)]"
    Record (Wait-Assist $false 1500) 'HK-11 sua xong bang dong' 'bang van hien'
    Clear-Sentence $app
    # Bien: Esc dong bang, chu giu nguyen; go tiep cung dong bang.
    [TvKeys]::Type('tooi ddi ddi hocj ')
    $shown = Wait-Assist $true 4000
    [TvKeys]::Tap(0x1B)
    $closed = Wait-Assist $false 1500
    $got = Poll-Text $app { param($t) $t -ceq $bad }
    Record ($shown -and $closed -and $got -ceq $bad) 'HK-11 Esc dong bang, chu giu nguyen' "shown=$shown closed=$closed got [$(Codes $got)]"
    Clear-Sentence $app
    [TvKeys]::Type('tooi ddi ddi hocj ')
    $shown = Wait-Assist $true 4000
    [TvKeys]::Type('a')
    Record ($shown -and (Wait-Assist $false 600)) 'HK-11 go tiep -> bang an ngay' "shown=$shown"
    Clear-Sentence $app
    # Am: cau dung khong co bang; click cho khac truoc khi het gio -> khong hien (con tro da nhay).
    [TvKeys]::Type('tooi ddi hocj ')
    Record (-not (Wait-Assist $true 2500)) 'HK-11 am: cau dung khong hien bang' 'bang hien o cau dung'
    Clear-Sentence $app
    [TvKeys]::Type('tooi ddi ddi hocj ')
    [TvKeys]::ClickClient($app.Edit, 2, 4)
    Record (-not (Wait-Assist $true 2500)) 'HK-11 am: click cho khac -> khong hien bang' 'bang hien sai cho'
    Close-Editor $app
    $app = Open-Editor 'password' ''
    [TvKeys]::Type('tooi ddi ddi hocj ')
    Record (-not (Wait-Assist $true 2500)) 'HK-11 am: o mat khau khong bao gio hien bang' 'bang hien o o mat khau'
    Close-Editor $app

    # --- EMO-03 Bang Emoji cua khay (Ctrl+Alt+E): mui ten + Enter la chon, khong can chuot ---
    function Wait-Emoji([bool]$want) {
        for ($i = 0; $i -lt 40; $i++) {
            if ([TvKeys]::PopupVisible('TextVNTrayEmojiPopup') -eq $want) { return $true }
            Start-Sleep -Milliseconds 100
        }
        return $false
    }
    function Press-EmojiKey { [TvKeys]::Down(0x11); [TvKeys]::Down(0x12); [TvKeys]::Tap(0x45); [TvKeys]::Up(0x12); [TvKeys]::Up(0x11) }
    $app = Open-Editor '' ''
    Press-EmojiKey
    $open = Wait-Emoji $true
    [TvKeys]::Tap(0x27); [TvKeys]::Tap(0x25); [TvKeys]::Tap(0x0D)
    $joy = U '\uD83D\uDE02'
    $got = Poll-Text $app { param($t) $t -ceq $joy }
    Record ($open -and $got -ceq $joy) 'EMO-03 mui ten + Enter -> chen dung emoji, khong xuong dong' "open=$open got [$(Codes $got)]"
    Record (Wait-Emoji $false) 'EMO-03 chon xong bang dong' 'bang van mo'
    Clear-Verified $app
    # Am: mo bang roi go chu tiep -> phim la cua ung dung, Enter khong chen emoji. So khong ke hoa/thuong:
    # Enter xuong dong that nen 'c' dau dong duoc tu viet hoa (mac dinh bat).
    Press-EmojiKey
    $open = Wait-Emoji $true
    [TvKeys]::Type('b')
    [TvKeys]::Tap(0x27); [TvKeys]::Tap(0x0D); [TvKeys]::Type('c')
    Start-Sleep -Milliseconds 400
    $got = [TvKeys]::Text($app.Edit)
    Record ($open -and ($got -replace '\s', '') -ieq 'bc') 'EMO-03 am: dang go chu thi Enter khong chen emoji' "open=$open got [$(Codes $got)]"
    Press-EmojiKey
    [void](Wait-Emoji $false)
    Close-Editor $app

    # --- [E191] HK-06 dead key US-International ---
    $app = Open-Editor 'usintl' ''
    Write-Host "HK-06 editor: $([TvKeys]::Title($app.Main))"
    [TvKeys]::Type("'e vieetj ")
    Check $app 'HK-06 dead key: apostrophe + e -> e sac (layout), roi go Viet binh thuong' ((U '\u00e9 vi\u1ec7t '))
    Close-Editor $app

    # --- [E189] HK-04 integrity: dich THAP hon hook -> van go duoc (khong chan nham) ---
    $app = Open-Editor '' 'medium'
    $medIl = [TvKeys]::ProcessIntegrity($app.Proc.Id)
    Record ($medIl -eq 0x2000) 'HK-04 doi chung: editor chay o integrity medium' "IL 0x$('{0:X}' -f $medIl)"
    [TvKeys]::Type('dduocj ')
    Check $app 'HK-04 app integrity thap hon hook van go tieng Viet' (U '\u0111\u01b0\u1ee3c ')
    Close-Editor $app

    # --- HK-04 integrity: hook quyen thuong, app quyen cao -> phim di nguyen, khong mat chu ---
    $hiIl = (whoami /groups) -match 'S-1-16-12288'
    if ($hiIl) {
        # Dau script da tu choi chay khi co textvn-hook san => moi hook o day la cua phien test.
        Get-Process -Name 'textvn-hook' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
        Start-Sleep -Milliseconds 500
        [void][TvKeys]::StartAtIntegrity($hookExe, '', 'S-1-16-8192')
        $medHook = $null
        for ($i = 0; $i -lt 20 -and -not $medHook; $i++) {
            # (hook medium khoi chay o tren)
            Start-Sleep -Milliseconds 250
            $medHook = Get-Process -Name 'textvn-hook' -ErrorAction SilentlyContinue | Select-Object -First 1
        }
        if (-not $medHook) { throw 'HK-04: khong chay duoc textvn-hook o integrity thuong' }
        $script:ownedHook = $medHook
        Start-Sleep -Seconds 2
        $hookIl = [TvKeys]::ProcessIntegrity($medHook.Id)
        Write-Host "HK-04: textvn-hook pid $($medHook.Id) IL=0x$('{0:X}' -f $hookIl)"
        # Doi chung: hook thuong + app thuong -> co dau (chung minh hook thuong nhan phim test).
        $app = Open-Editor '' 'medium'
        [TvKeys]::Type('dduocj ')
        Check $app 'HK-04 doi chung: hook thuong + app thuong go co dau' (U '\u0111\u01b0\u1ee3c ')
        Close-Editor $app
        # Ca chinh: app quyen cao (khoi chay tu tien trinh test elevated).
        $app = Open-Editor '' ''
        $appIl = [TvKeys]::ProcessIntegrity($app.Proc.Id)
        if ($hookIl -gt 0 -and $appIl -gt $hookIl) {
            [TvKeys]::Type('dduocj Vieetj ')
            Check $app 'HK-04 app quyen quan tri: phim di nguyen du, khong mat/khong rac' 'dduocj Vieetj '
        } else {
            Write-Host "::warning title=HK-04::runner khong tao duoc cap integrity hook < app (hook 0x$('{0:X}' -f $hookIl), app 0x$('{0:X}' -f $appIl)) - ca app-quyen-cao chi kiem bang unit hk04_injection_allowed_matrix"
        }
        Close-Editor $app
    } else {
        Write-Host '::warning title=HK-04::tien trinh test khong elevated - bo ca hook-thuong/app-quyen-cao'
    }
}

if ($script:fail -gt 0) {
    if ($Hook -and (Test-Path $hookDiag)) {
        Write-Host '--- textvn-hook E2E diag (chi trang thai/ly do, khong ma phim - G8)'
        Get-Content $hookDiag | Where-Object { $_ -match 'ipc|start|assist' } | Out-Host
        Write-Host '--- textvn-hook E2E diag (duoi)'
        Get-Content $hookDiag | Select-Object -Last 80 | Out-Host
    }
    Write-Host '--- diagnostics'
    & $cli doctor 2>&1 | Out-Host
    if (Test-Path $trace) {
        Write-Host '--- TSF key trace (TEXTVN_TSF_TRACE, chi phim dieu khien)'
        Get-Content $trace | Where-Object { $_ -notmatch ' chr ' } | Select-Object -Last 150 | Out-Host
    }
    Write-Host '--- summary'
    $script:results | Out-Host
    throw "$($script:fail) typing case(s) failed"
}
Write-Host 'typing: OK'
$script:typingOk = $true

} finally {
    if (-not $script:typingOk -and $trayDiag -and (Test-Path $trayDiag)) {
        Write-Host '--- tray Ctrl+Shift E2E diag (E200: chi Ctrl/Shift va "other" khi dang giu modifier - G8)'
        # E200 audit: in TOAN BO dong Ctrl/toggle (khong chi duoi) de doi chieu tung lan Ctrl+Shift.
        Get-Content $trayDiag | Where-Object { $_ -match ' ctrl |toggle|persist |fire=true' } | Out-Host
    }
    Remove-Item Env:TEXTVN_TRAY_E2E_DIAG -ErrorAction SilentlyContinue
    if ($script:ownedHook) {
        Stop-Process -Id $script:ownedHook.Id -Force -ErrorAction SilentlyContinue
    }
    Remove-Item Env:TEXTVN_HOOK_E2E_ACCEPT_INJECTED -ErrorAction SilentlyContinue
    Remove-Item Env:TEXTVN_SKIP_TSF_REGISTRATION -ErrorAction SilentlyContinue
    if ($script:ownedEditor) {
        Stop-Process -Id $script:ownedEditor.Id -Force -ErrorAction SilentlyContinue
    }
    $stopOut = & $tray --stop 2>&1 | Out-String
    if ($LASTEXITCODE -ne 0) { Write-Host "WARNING: TextVN --stop that bai:"; Write-Host $stopOut }
    if ($null -ne $stateBackup) {
        # Tray ghi state.json khi doi V/E: chi tra lai sau khi no da thoat.
        for ($i = 0; $i -lt 20 -and (Get-Process -Name TextVN -ErrorAction SilentlyContinue); $i++) {
            Start-Sleep -Milliseconds 500
        }
        [System.IO.File]::WriteAllText($stateFile, $stateBackup, (New-Object System.Text.UTF8Encoding $false))
    }
    if ($autoMarkerMoved) {
        Move-Item -LiteralPath $autoMarkerAside -Destination $autoMarker -Force -ErrorAction SilentlyContinue
    }
}
