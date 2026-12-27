/* SPDX-License-Identifier: GPL-3.0-or-later */
/* e2e-editor.c — ARM-W5: bo sua Win32 toi gian de E2E go chu TSF tren app KHA CUNG
 * KIEN TRUC (x64 gia lap / x86 tren may ARM64). Mot cua so chinh chua MOT control
 * Edit phu hon client — dung class "Edit" chuan de EditOf cua test-typing.ps1 tim
 * thay ngay. Khong menu, khong file, khong clipboard: chi nhan ban phim.
 *
 * Build (trong job CI hoac may dev, tu thu muc tools/win):
 *   x64: cl /nologo /W3 /O1 /Fe:e2e-editor-x64.exe e2e-editor.c user32.lib
 *   x86: cl /nologo /W3 /O1 /Fe:e2e-editor-x86.exe e2e-editor.c user32.lib
 *          (can bo toolset x86 — treo WARNING + bo qua neu runner khong co)
 *
 * Che do cho ma tran hook HK-01..07 (test-typing.ps1 -Hook, docs/release/HOOK-0.2.118-DFMEA-DRBFM.md):
 *   e2e-editor.exe autocomplete  o 1 dong, TU HOAN TAT kieu thanh dia chi Chrome/Excel: go
 *                                tien to cua "dropbox.com"/"viet.vn" -> phan con lai duoc chen
 *                                va BOI DEN (HK-02). Backspace khong tu hoan tat (nhu Chrome).
 *   e2e-editor.exe password      o ES_PASSWORD; tieu de cua so = "TVN[" + noi dung + "]" de test
 *                                doc duoc (WM_GETTEXT cheo tien trinh bi chan voi o mat khau).
 *   e2e-editor.exe usintl        nap layout US-International (00020409) cho thread nay (HK-06).
 *   e2e-editor.exe vkprobe       dem WM_KEYDOWN VK_PACKET; tieu de = "pkt=N" (HK-07).
 *   e2e-editor.exe chatbox       o chat gia lap Chromium (E260): RichEdit dung TSF trong cua so lop Chrome_WidgetWin_1.
 *                                Enter gui tin, roi TSF khong co o nao giu con tro trong 130 ms nhu Chrome dang cham:
 *                                phim toi luc do vao o ma Windows khong hoi bo go. Tieu de nhu chat-page.html.
 * Moi che do dat tieu de "... layout=XXXXXXXX" de chan doan HKL.
 */
#define COBJMACROS
#include <windows.h>
#include <wchar.h>
#include <richedit.h>
#include <msctf.h>

#pragma comment(lib, "ole32.lib")
#pragma comment(lib, "imm32.lib")

static WNDPROC g_orig;
static int g_mode; /* 0 mac dinh, 1 autocomplete, 2 password, 3 usintl, 4 vkprobe, 5 chatbox */
static int g_packets;

/* E260: che do chatbox. */
#define CHAT_AWAY_MS 130
static const GUID k_clsid_thread_mgr = { 0x529a9e6b, 0x6587, 0x4f23, { 0xab, 0x9e, 0x9c, 0x7d, 0x68, 0x3e, 0x3c, 0x50 } };
static const GUID k_iid_thread_mgr = { 0xaa80e801, 0x2021, 0x11d2, { 0x93, 0xe0, 0x00, 0x60, 0xb0, 0x67, 0xb8, 0x6e } };
static ITfThreadMgr *g_tsf;
static ITfDocumentMgr *g_chat_doc;
static wchar_t g_sent[600];
static int g_sent_count, g_raw, g_touched;
/* Cach TSF mat o giu con tro: khong tai lieu nao, hoac tai lieu rong (nhu Chromium); g_no_imc = cua so cung khong co IMC. */
static int g_empty_doc, g_no_imc;
static TfClientId g_client;
static HIMC g_imc;
static HWND g_main;

static const wchar_t *const k_cands[] = { L"dropbox.com", L"viet.vn", NULL };

static void update_title(HWND edit) {
    wchar_t buf[512], t[600];
    if (g_mode == 2) {
        GetWindowTextW(edit, buf, 512);
        wsprintfW(t, L"TVN[%s]", buf);
    } else if (g_mode == 4) {
        wsprintfW(t, L"pkt=%d", g_packets);
    } else if (g_mode == 5) {
        /* raw = so chu vao o luc TSF khong co o nao giu con tro. */
        wchar_t title[1200];
        GetWindowTextW(edit, buf, 512);
        swprintf(title, 1200, L"TVCHAT sent=%d [%ls] box=[%ls] raw=%d%ls", g_sent_count, g_sent, buf, g_raw,
                 g_touched ? L"" : L" ready");
        SetWindowTextW(g_main, title);
        return;
    } else {
        return;
    }
    SetWindowTextW(g_main, t);
}

static void chat_send(HWND edit) {
    wchar_t buf[256];
    int n = GetWindowTextW(edit, buf, 256);
    while (n > 0 && buf[n - 1] <= L' ') buf[--n] = 0;
    if (wcslen(g_sent) + (size_t)n + 2 < 600) {
        if (g_sent_count) wcscat_s(g_sent, 600, L"/");
        wcscat_s(g_sent, 600, buf);
    }
    g_sent_count++;
    SetWindowTextW(edit, L"");
    if (g_tsf && !g_chat_doc && SUCCEEDED(ITfThreadMgr_GetFocus(g_tsf, &g_chat_doc)) && g_chat_doc) {
        ITfDocumentMgr *none = NULL;
        if (g_empty_doc) ITfThreadMgr_CreateDocumentMgr(g_tsf, &none);
        if (g_no_imc) g_imc = ImmAssociateContext(edit, NULL);
        ITfThreadMgr_SetFocus(g_tsf, none);
        if (none) ITfDocumentMgr_Release(none);
        SetTimer(edit, 1, CHAT_AWAY_MS, NULL);
    }
}

static LRESULT CALLBACK ChatProc(HWND h, UINT m, WPARAM w, LPARAM l) {
    LRESULT r;
    if (m == WM_KEYDOWN) g_touched = 1;
    if (m == WM_KEYDOWN && w == VK_RETURN) {
        chat_send(h);
        update_title(h);
        return 0;
    }
    if (m == WM_CHAR && w == L'\r') return 0;
    if (m == WM_TIMER && w == 1) {
        KillTimer(h, 1);
        if (g_chat_doc) {
            if (g_imc) ImmAssociateContext(h, g_imc);
            g_imc = NULL;
            ITfThreadMgr_SetFocus(g_tsf, g_chat_doc);
            ITfDocumentMgr_Release(g_chat_doc);
            g_chat_doc = NULL;
        }
        return 0;
    }
    if (m == WM_CHAR && w >= 0x20 && g_chat_doc) g_raw++;
    r = CallWindowProcW(g_orig, h, m, w, l);
    if (m == WM_CHAR || m == WM_KEYDOWN || m == WM_KEYUP) update_title(h);
    return r;
}

static LRESULT CALLBACK EditProc(HWND h, UINT m, WPARAM w, LPARAM l) {
    if (m == WM_KEYDOWN && w == VK_PACKET) g_packets++;
    if (g_mode == 1 && m == WM_CHAR && w >= 0x20) {
        LRESULT r = CallWindowProcW(g_orig, h, m, w, l);
        wchar_t buf[256];
        DWORD s = 0, e = 0;
        int n = GetWindowTextW(h, buf, 256), i;
        SendMessageW(h, EM_GETSEL, (WPARAM)&s, (LPARAM)&e);
        if (n > 0 && s == e && (int)e == n) {
            for (i = 0; k_cands[i]; i++) {
                int len = (int)wcslen(k_cands[i]);
                if (n < len && wcsncmp(buf, k_cands[i], (size_t)n) == 0) {
                    SetWindowTextW(h, k_cands[i]);
                    SendMessageW(h, EM_SETSEL, (WPARAM)n, (LPARAM)len);
                    break;
                }
            }
        }
        return r;
    }
    {
        LRESULT r = CallWindowProcW(g_orig, h, m, w, l);
        if (m == WM_CHAR || m == WM_KEYDOWN || m == WM_SETTEXT) update_title(h);
        return r;
    }
}

static LRESULT CALLBACK WndProc(HWND h, UINT m, WPARAM w, LPARAM l) {
    switch (m) {
    case WM_SIZE: {
        HWND edit = GetDlgItem(h, 1);
        if (edit) MoveWindow(edit, 0, 0, LOWORD(l), HIWORD(l), TRUE);
        return 0;
    }
    case WM_SETFOCUS: {
        /* HK-12: chuyen sang cua so khac roi quay lai thi con tro ve o soan thao, nhu moi app that. */
        HWND edit = GetDlgItem(h, 1);
        if (edit) SetFocus(edit);
        return 0;
    }
    case WM_COMMAND:
        if (g_mode == 5 && HIWORD(w) == EN_CHANGE) update_title((HWND)l);
        return 0;
    case WM_DESTROY:
        PostQuitMessage(0);
        return 0;
    }
    return DefWindowProcW(h, m, w, l);
}

int WINAPI wWinMain(HINSTANCE inst, HINSTANCE prev, PWSTR cmd, int show) {
    WNDCLASSW wc;
    HWND w, edit;
    MSG msg;
    DWORD style = WS_CHILD | WS_VISIBLE | WS_VSCROLL | ES_MULTILINE | ES_AUTOVSCROLL;
    (void)prev;
    /* wcsstr: tolerant voi dau cach/ngoac kep ma trinh khoi chay (Start-Process, runas) them vao. */
    if (cmd && wcsstr(cmd, L"autocomplete")) g_mode = 1;
    else if (cmd && wcsstr(cmd, L"password")) g_mode = 2;
    else if (cmd && wcsstr(cmd, L"usintl")) g_mode = 3;
    else if (cmd && wcsstr(cmd, L"vkprobe")) g_mode = 4;
    else if (cmd && wcsstr(cmd, L"chatbox")) {
        g_mode = 5;
        g_empty_doc = wcsstr(cmd, L"empty") != NULL;
        g_no_imc = wcsstr(cmd, L"noimc") != NULL;
    }
    if (g_mode == 1) style = WS_CHILD | WS_VISIBLE | ES_AUTOHSCROLL;
    if (g_mode == 2) style = WS_CHILD | WS_VISIBLE | ES_AUTOHSCROLL | ES_PASSWORD;
    ZeroMemory(&wc, sizeof(wc));
    wc.lpfnWndProc = WndProc;
    wc.hInstance = inst;
    wc.hCursor = LoadCursorW(NULL, (LPCWSTR)IDC_ARROW);
    wc.hbrBackground = (HBRUSH)(COLOR_WINDOW + 1);
    wc.lpszClassName = g_mode == 5 ? L"Chrome_WidgetWin_1" : L"TextVNE2EEditor";
    if (!RegisterClassW(&wc)) return 1;
    w = CreateWindowExW(0, wc.lpszClassName, L"TextVN E2E Editor",
                        WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                        CW_USEDEFAULT, CW_USEDEFAULT, 640, 420,
                        NULL, NULL, inst, NULL);
    if (!w) return 1;
    if (g_mode == 5) {
        CoInitializeEx(NULL, COINIT_APARTMENTTHREADED);
        CoCreateInstance(&k_clsid_thread_mgr, NULL, CLSCTX_INPROC_SERVER, &k_iid_thread_mgr, (void **)&g_tsf);
        if (g_tsf) ITfThreadMgr_Activate(g_tsf, &g_client);
        if (!LoadLibraryW(L"Msftedit.dll")) return 1;
    }
    edit = CreateWindowExW(WS_EX_CLIENTEDGE, g_mode == 5 ? L"RICHEDIT50W" : L"EDIT", L"", style,
                           0, 0, 640, 420, w, (HMENU)1, inst, NULL);
    if (!edit) return 1;
    g_main = w;
    if (g_mode == 3) {
        /* Kich hoat SAU khi thread co cua so/hang doi input (truoc do ActivateKeyboardLayout
         * khong co tac dung - CI 0.2.118 vong 3: layout van 04090409). */
        HKL k = LoadKeyboardLayoutW(L"00020409", KLF_ACTIVATE | KLF_SETFORPROCESS);
        if (k) ActivateKeyboardLayout(k, KLF_SETFORPROCESS);
    }
    if (g_mode == 5) {
        SendMessageW(edit, EM_SETEDITSTYLE, SES_USECTF, SES_USECTF);
        /* Chu bo go chen khong di qua WM_CHAR: tieu de theo moi lan noi dung doi. */
        SendMessageW(edit, EM_SETEVENTMASK, 0, ENM_CHANGE);
        g_orig = (WNDPROC)SetWindowLongPtrW(edit, GWLP_WNDPROC, (LONG_PTR)ChatProc);
        update_title(edit);
    } else if (g_mode != 0) {
        wchar_t t[64];
        g_orig = (WNDPROC)SetWindowLongPtrW(edit, GWLP_WNDPROC, (LONG_PTR)EditProc);
        wsprintfW(t, L"mode=%d layout=%08X", g_mode,
                  (unsigned)(ULONG_PTR)GetKeyboardLayout(0));
        SetWindowTextW(w, t);
        if (g_mode == 2 || g_mode == 4) update_title(edit);
    }
    /* E201: cua so PHAI hien truoc khi kich hoat layout (an roi moi hien thi Windows dua thread ve
     * layout chung khi cua so len foreground - CI run 48995445780: tieu de F0010409 nhung phim chet
     * khong chay). Vi vay tieu de che do co the den SAU khi cua so hien: test-typing cho tieu de. */
    SetFocus(edit);
    while (GetMessageW(&msg, NULL, 0, 0) > 0) {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
    return 0;
}
