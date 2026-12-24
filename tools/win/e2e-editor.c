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
 * Moi che do dat tieu de "... layout=XXXXXXXX" de chan doan HKL.
 */
#include <windows.h>
#include <wchar.h>

static WNDPROC g_orig;
static int g_mode; /* 0 mac dinh, 1 autocomplete, 2 password, 3 usintl, 4 vkprobe */
static int g_packets;
static HWND g_main;

static const wchar_t *const k_cands[] = { L"dropbox.com", L"viet.vn", NULL };

static void update_title(HWND edit) {
    wchar_t buf[512], t[600];
    if (g_mode == 2) {
        GetWindowTextW(edit, buf, 512);
        wsprintfW(t, L"TVN[%s]", buf);
    } else if (g_mode == 4) {
        wsprintfW(t, L"pkt=%d", g_packets);
    } else {
        return;
    }
    SetWindowTextW(g_main, t);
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
    if (g_mode == 1) style = WS_CHILD | WS_VISIBLE | ES_AUTOHSCROLL;
    if (g_mode == 2) style = WS_CHILD | WS_VISIBLE | ES_AUTOHSCROLL | ES_PASSWORD;
    ZeroMemory(&wc, sizeof(wc));
    wc.lpfnWndProc = WndProc;
    wc.hInstance = inst;
    wc.hCursor = LoadCursorW(NULL, (LPCWSTR)IDC_ARROW);
    wc.hbrBackground = (HBRUSH)(COLOR_WINDOW + 1);
    wc.lpszClassName = L"TextVNE2EEditor";
    if (!RegisterClassW(&wc)) return 1;
    w = CreateWindowExW(0, wc.lpszClassName, L"TextVN E2E Editor",
                        WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                        CW_USEDEFAULT, CW_USEDEFAULT, 640, 420,
                        NULL, NULL, inst, NULL);
    if (!w) return 1;
    edit = CreateWindowExW(WS_EX_CLIENTEDGE, L"EDIT", L"", style,
                           0, 0, 640, 420, w, (HMENU)1, inst, NULL);
    if (!edit) return 1;
    g_main = w;
    if (g_mode == 3) {
        /* Kich hoat SAU khi thread co cua so/hang doi input (truoc do ActivateKeyboardLayout
         * khong co tac dung - CI 0.2.118 vong 3: layout van 04090409). */
        HKL k = LoadKeyboardLayoutW(L"00020409", KLF_ACTIVATE | KLF_SETFORPROCESS);
        if (k) ActivateKeyboardLayout(k, KLF_SETFORPROCESS);
    }
    if (g_mode != 0) {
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
