// SPDX-License-Identifier: GPL-3.0-or-later
// tsf-keystroke-drive.c - ARM-W5c: go chu THAT qua TIP TextVN da cai trong mot tien trinh cua
// kien truc bat ky (ARM64 / x64 gia lap / x86) MA KHONG can route input cua he dieu hanh.
//
// Vi sao: runner windows-11-arm khong dua focus/phim SendInput toi cua so nao (E89) nen
// test-typing.ps1 phai SKIP phan go chu tren ARM64. O day phim di thang vao TSF cua chinh
// thread nay qua ITfKeystrokeMgr (TestKeyDown/KeyDown/TestKeyUp/KeyUp) - cung cac ham TSF goi
// khi co phim that, toi key sink cua TIP TextVN dang hoat dong - roi TIP soan chu vao o RichEdit
// (text store TSF that, nhu WordPad) bang edit session that. Phim TIP KHONG an thi gui cho
// control nhu message phim binh thuong. Doc lai chu bang WM_GETTEXT va so voi bo case CHUNG
// tools/e2e/typing-cases.txt (G22 - cung bo case macOS/Linux, da duoc oracle engine xac nhan).
//
// Chung minh: TIP (qua forwarder ARM64X o 64-bit view) nap dung DLL kien truc va go dung chu
// trong tien trinh ARM64, x64 gia lap, x86. KHONG chung minh: duong phim tu ban phim/SendInput
// toi thread (do Windows lo; x64 do o windows-2022/2025 bang test-typing.ps1).
//
// Dung: tsf-keystroke-drive.exe <typing-cases.txt> [<ten-dll-mong-doi>|-]
// Chi RichEdit: o EDIT (Notepad) di qua CUAS/IMM32 - phim CUAS xu ly o duong IMM cua message
// phim that, KHONG qua ITfKeystrokeMgr (do that 2026-12-11: EDIT -> chu tho), nen EDIT van chi
// kiem duoc bang test-typing.ps1 tren x64.
//   exit 0 = moi case dung; 1 = loi moi truong (COM/TSF/profile); 2 = sai DLL; 3 = co case sai;
//   4 = GIOI HAN moi truong do truoc khi go: thread khong co TSF thread focus (phien khong co cua so
//       foreground - E89), TSF khong goi key sink cua TIP nao.
// Chi in chu cua bo case kiem thu (khong phai chu nguoi dung - G8). Khong ghi registry.
// Build: cl /nologo /W4 /WX tsf-keystroke-drive.c ole32.lib user32.lib uuid.lib
#define COBJMACROS
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <objbase.h>
#pragma warning(push)
#pragma warning(disable : 4201) // msctf.h (SDK) dung struct/union khong ten - khong phai ma cua ta
#include <msctf.h>
#pragma warning(pop)
#include <stdio.h>
#include <string.h>
#include <wchar.h>

// adapters/windows-tsf/src/guids.rs
static const CLSID kClsidTip = {0x6F2B9C31, 0x8E47, 0x4D2A, {0x9C, 0x84, 0x1D, 0x5A, 0x3E, 0x70, 0xF9, 0xB8}};
static const GUID kProfile = {0xC4A91F52, 0x77B3, 0x4E19, {0x8A, 0x6D, 0x2F, 0x8C, 0x0B, 0x6E, 0x5A, 0x13}};
static const LANGID kLangVi = 0x042A;

static const wchar_t *kTargets[] = {L"textvn-tsf-arm64.dll", L"textvn-tsf-x64.dll", L"textvn-tsf-x86.dll"};

#define EM_SETEDITSTYLE_ (WM_USER + 204)
#define SES_USECTF_ 0x00010000

static const char *arch(void) {
#if defined(_M_ARM64)
    return "arm64";
#elif defined(_M_X64)
    return "x64";
#elif defined(_M_IX86)
    return "x86";
#else
    return "other";
#endif
}

static void pump(DWORD ms) {
    DWORD end = GetTickCount() + ms;
    MSG msg;
    do {
        while (PeekMessageW(&msg, NULL, 0, 0, PM_REMOVE)) {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        Sleep(5);
    } while ((LONG)(end - GetTickCount()) > 0);
}

static ITfKeystrokeMgr *g_keys;
static HWND g_edit;
static unsigned g_tested, g_eaten, g_failed_calls; // chan doan: so phim TIP an / loi goi TSF

static void set_shift(BOOL down) {
    BYTE st[256];
    if (GetKeyboardState(st)) {
        st[VK_SHIFT] = down ? 0x80 : 0;
        st[VK_LSHIFT] = down ? 0x80 : 0;
        SetKeyboardState(st);
    }
}

// Mot lan nhan-nha phim: TSF truoc (Test* roi *), phim TIP khong an thi control nhan nhu phim thuong.
static void press(WORD vk, wchar_t ch, BOOL shift) {
    UINT scan = MapVirtualKeyW(vk, MAPVK_VK_TO_VSC);
    LPARAM down = (LPARAM)(1 | (scan << 16));
    LPARAM up = (LPARAM)(1 | (scan << 16) | 0xC0000000u);
    BOOL eaten = FALSE;
    if (shift) {
        set_shift(TRUE);
    }
    g_tested++;
    HRESULT th = ITfKeystrokeMgr_TestKeyDown(g_keys, vk, down, &eaten);
    if (FAILED(th)) {
        g_failed_calls++;
    }
    if (SUCCEEDED(th) && eaten) {
        g_eaten++;
        if (FAILED(ITfKeystrokeMgr_KeyDown(g_keys, vk, down, &eaten))) {
            g_failed_calls++;
        }
    }
    if (!eaten) {
        SendMessageW(g_edit, WM_KEYDOWN, vk, down);
        if (ch != 0) {
            SendMessageW(g_edit, WM_CHAR, ch, down);
        }
    }
    pump(15);
    eaten = FALSE;
    if (SUCCEEDED(ITfKeystrokeMgr_TestKeyUp(g_keys, vk, up, &eaten)) && eaten) {
        ITfKeystrokeMgr_KeyUp(g_keys, vk, up, &eaten);
    }
    if (!eaten) {
        SendMessageW(g_edit, WM_KEYUP, vk, up);
    }
    if (shift) {
        set_shift(FALSE);
    }
    pump(25);
}

static BOOL type_ascii(const char *keys) {
    for (const char *p = keys; *p != '\0'; p++) {
        char c = *p;
        if (c >= 'a' && c <= 'z') {
            press((WORD)(c - 'a' + 'A'), (wchar_t)c, FALSE);
        } else if (c >= 'A' && c <= 'Z') {
            press((WORD)c, (wchar_t)c, TRUE);
        } else if (c >= '0' && c <= '9') {
            press((WORD)c, (wchar_t)c, FALSE);
        } else if (c == ' ') {
            press(VK_SPACE, L' ', FALSE);
        } else {
            SHORT vks = VkKeyScanW((wchar_t)(unsigned char)c);
            if (vks == -1) {
                return FALSE;
            }
            press((WORD)(vks & 0xFF), (wchar_t)(unsigned char)c, (vks & 0x100) != 0);
        }
    }
    return TRUE;
}

static void read_text(wchar_t *buf, int cap) {
    buf[0] = L'\0';
    SendMessageW(g_edit, WM_GETTEXT, (WPARAM)cap, (LPARAM)buf);
    size_t n = wcslen(buf);
    while (n > 0 && (buf[n - 1] == L' ' || buf[n - 1] == L'\r' || buf[n - 1] == L'\n')) {
        buf[--n] = L'\0';
    }
}

static void print_utf8(const wchar_t *w) {
    char out[1024];
    int n = WideCharToMultiByte(CP_UTF8, 0, w, -1, out, (int)sizeof out, NULL, NULL);
    fputs(n > 0 ? out : "?", stdout);
}

static LRESULT CALLBACK wnd_proc(HWND h, UINT m, WPARAM w, LPARAM l) {
    return DefWindowProcW(h, m, w, l);
}

int wmain(int argc, wchar_t **argv) {
    if (argc < 2) {
        fwprintf(stderr, L"dung: tsf-keystroke-drive.exe <typing-cases.txt> [<ten-dll-mong-doi>|-]\n");
        return 64;
    }
    // "-" = khong kiem DLL (may x64 thuong: textvn-tsf.dll nap truc tiep, khong qua forwarder).
    const wchar_t *want_dll = argc >= 3 && argv[2][0] != L'\0' && wcscmp(argv[2], L"-") != 0 ? argv[2] : NULL;
    SetConsoleOutputCP(CP_UTF8);
    if (FAILED(CoInitializeEx(NULL, COINIT_APARTMENTTHREADED))) {
        printf("tsf-drive arch=%s CoInitializeEx => FAIL\n", arch());
        return 1;
    }

    // Cua so + o soan RichEdit (TSF-aware, text store TSF that - nhu WordPad).
    WNDCLASSW wc = {0};
    wc.lpfnWndProc = wnd_proc;
    wc.hInstance = GetModuleHandleW(NULL);
    wc.lpszClassName = L"TextVNTsfDrive";
    RegisterClassW(&wc);
    HWND top = CreateWindowExW(0, wc.lpszClassName, L"TextVN TSF drive", WS_OVERLAPPEDWINDOW, 0, 0, 640, 240, NULL,
                               NULL, wc.hInstance, NULL);
    LoadLibraryW(L"Msftedit.dll");
    g_edit = CreateWindowExW(0, L"RICHEDIT50W", L"",
                             WS_CHILD | WS_VISIBLE | ES_MULTILINE | ES_AUTOVSCROLL, 0, 0, 620, 200, top, NULL,
                             wc.hInstance, NULL);
    if (top == NULL || g_edit == NULL) {
        printf("tsf-drive arch=%s tao cua so/RichEdit => FAIL (err=%lu)\n", arch(), GetLastError());
        return 1;
    }
    SendMessageW(g_edit, EM_SETEDITSTYLE_, SES_USECTF_, SES_USECTF_);
    ShowWindow(top, SW_SHOWNOACTIVATE);
    pump(100);

    // Profile TextVN cho RIENG tien trinh nay (khong doi lua chon ban phim cua phien).
    ITfInputProcessorProfileMgr *pm = NULL;
    HRESULT hr = CoCreateInstance(&CLSID_TF_InputProcessorProfiles, NULL, CLSCTX_INPROC_SERVER,
                                  &IID_ITfInputProcessorProfileMgr, (void **)&pm);
    if (FAILED(hr)) {
        printf("tsf-drive arch=%s ITfInputProcessorProfileMgr hr=0x%08lX => FAIL\n", arch(), (unsigned long)hr);
        return 1;
    }
    hr = ITfInputProcessorProfileMgr_ActivateProfile(pm, TF_PROFILETYPE_INPUTPROCESSOR, kLangVi, &kClsidTip, &kProfile,
                                                     NULL,
                                                     TF_IPPMF_FORPROCESS | TF_IPPMF_DONTCARECURRENTINPUTLANGUAGE);
    if (FAILED(hr)) {
        printf("tsf-drive arch=%s ActivateProfile(TextVN) hr=0x%08lX => FAIL\n", arch(), (unsigned long)hr);
        return 1;
    }
    SetFocus(g_edit);
    pump(300);

    ITfThreadMgr *tim = NULL;
    hr = CoCreateInstance(&CLSID_TF_ThreadMgr, NULL, CLSCTX_INPROC_SERVER, &IID_ITfThreadMgr, (void **)&tim);
    if (FAILED(hr) || FAILED(ITfThreadMgr_QueryInterface(tim, &IID_ITfKeystrokeMgr, (void **)&g_keys))) {
        printf("tsf-drive arch=%s ITfThreadMgr/ITfKeystrokeMgr hr=0x%08lX => FAIL\n", arch(), (unsigned long)hr);
        return 1;
    }
    TF_INPUTPROCESSORPROFILE active;
    memset(&active, 0, sizeof active);
    hr = ITfInputProcessorProfileMgr_GetActiveProfile(pm, &GUID_TFCAT_TIP_KEYBOARD, &active);
    BOOL profile_ok = SUCCEEDED(hr) && IsEqualGUID(&active.clsid, &kClsidTip) && IsEqualGUID(&active.guidProfile, &kProfile);
    ITfDocumentMgr *focus = NULL;
    ITfThreadMgr_GetFocus(tim, &focus);
    // TSF chi dua phim cho key sink cua TIP khi thread nay giu "thread focus" (cua so foreground
    // thuoc thread nay). Thu dua cua so len foreground; ghi lai trang thai de phan biet gioi han
    // moi truong (E89: phien runner khong co cua so foreground) voi loi cua TIP.
    SetForegroundWindow(top);
    SetActiveWindow(top);
    SetFocus(g_edit);
    pump(200);
    BOOL thread_focus = FALSE;
    ITfThreadMgr_IsThreadFocus(tim, &thread_focus);
    HWND fg = GetForegroundWindow();
    printf("tsf-drive arch=%s control=richedit profile=%s tsf-focus=%s thread-focus=%s foreground=%s\n", arch(),
           profile_ok ? "textvn" : "KHAC", focus != NULL ? "co" : "KHONG", thread_focus ? "co" : "KHONG",
           fg == top ? "cua-so-test" : (fg == NULL ? "KHONG-CO" : "cua-so-khac"));
    if (focus != NULL) {
        ITfDocumentMgr_Release(focus);
    }
    if (!profile_ok) {
        printf("tsf-drive arch=%s profile TextVN khong active sau ActivateProfile => FAIL\n", arch());
        return 1;
    }
    if (!thread_focus) {
        // Gioi han moi truong do TRUOC khi go: TSF se khong goi key sink cua BAT KY TIP nao.
        printf("tsf-drive arch=%s LIMIT: thread khong co TSF thread focus (khong cua so foreground) - "
               "TSF khong dua phim cho TIP => gioi han moi truong, khong phai loi TextVN\n",
               arch());
        return 4;
    }

    FILE *f = _wfopen(argv[1], L"rb");
    if (f == NULL) {
        printf("tsf-drive: khong mo duoc tep case => FAIL\n");
        return 1;
    }
    char line[512];
    int pass = 0, fail = 0;
    wchar_t got[1024], want[512];
    while (fgets(line, sizeof line, f) != NULL) {
        line[strcspn(line, "\r\n")] = '\0';
        char *s = line;
        if (strncmp(s, "\xEF\xBB\xBF", 3) == 0) {
            s += 3;
        }
        if (s[0] == '\0' || s[0] == '#') {
            continue;
        }
        char *eq = strchr(s, '=');
        if (eq == NULL) {
            continue;
        }
        *eq = '\0';
        if (MultiByteToWideChar(CP_UTF8, 0, eq + 1, -1, want, 512) == 0) {
            continue;
        }
        SetWindowTextW(g_edit, L"");
        pump(50);
        BOOL typed = type_ascii(s) && type_ascii(" ");
        // TSF soan bat dong bo (edit session): cho toi 3 s cho chu khop, chi gia tri cuoi moi duoc danh truot.
        for (int i = 0; i < 30; i++) {
            pump(100);
            read_text(got, 1024);
            if (wcscmp(got, want) == 0) {
                break;
            }
        }
        if (typed && wcscmp(got, want) == 0) {
            pass++;
            printf("PASS [%s] %s -> ", arch(), s);
            print_utf8(got);
            puts("");
        } else {
            fail++;
            printf("FAIL [%s] %s -> '", arch(), s);
            print_utf8(got);
            printf("' (mong doi '");
            print_utf8(want);
            puts("')");
        }
    }
    fclose(f);

    int dll_ok = 1;
    if (want_dll != NULL) {
        int wanted = 0, other = 0;
        printf("tsf-drive arch=%s loaded:", arch());
        for (size_t i = 0; i < sizeof(kTargets) / sizeof(kTargets[0]); i++) {
            if (GetModuleHandleW(kTargets[i]) != NULL) {
                printf(" %ls", kTargets[i]);
                if (_wcsicmp(kTargets[i], want_dll) == 0) {
                    wanted = 1;
                } else {
                    other = 1;
                }
            }
        }
        dll_ok = wanted && !other;
        printf(" (mong doi %ls) => %s\n", want_dll, dll_ok ? "PASS" : "FAIL");
    }
    printf("--- tsf-drive arch=%s: %d pass, %d fail (phim: %u thu, TIP an %u, loi goi TSF %u) ---\n", arch(), pass,
           fail, g_tested, g_eaten, g_failed_calls);
    ITfKeystrokeMgr_Release(g_keys);
    ITfThreadMgr_Release(tim);
    ITfInputProcessorProfileMgr_Release(pm);
    DestroyWindow(top);
    CoUninitialize();
    if (!dll_ok) {
        return 2;
    }
    return (pass > 0 && fail == 0) ? 0 : 3;
}
