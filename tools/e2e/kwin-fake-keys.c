// SPDX-License-Identifier: GPL-3.0-or-later
// kwin-fake-keys.c - KDE-WL: dua phim THAT vao phien KWin Wayland qua giao thuc rieng cua KWin
// org_kde_kwin_fake_input (keyboard_key, ban 4+) - kenh KWin danh cho cong cu dieu khien tu xa.
//
// Vi sao: tren kwin_wayland 5.27 khong man hinh (--virtual), wtype (virtual-keyboard-v1) ket noi
// khong loi nhung khong chu nao toi app (KDE-WL, PR #380). fake_input di qua seat cua chinh KWin
// nhu ban phim that -> focus Wayland -> app -> Fcitx5/TextVN nhan dung luong phim.
//
// Cung giao thuc dong lenh voi tools/e2e/mutter-rd-keys.c (script dung chung ham `rd`):
//   k <keysym> <1|0>     nhan/nha (chi cac keysym script dung: chu thuong, so, cach, Ctrl, Delete)
//   t <delay_ms> <chu>   go tung ky tu ASCII (chu thuong/hoa, so, cach)
//   s <ms>               ngu
//   q                    thoat
// Dong dau: "ready" hoac "error <ly do>" (exit 2). Khong log noi dung phim (G8).
// Build (can wayland-scanner + plasma-wayland-protocols):
//   wayland-scanner client-header fake-input.xml fake-input-client.h
//   wayland-scanner private-code  fake-input.xml fake-input.c
//   cc -O2 -Wall -Wextra -Werror -I. -o kwin-fake-keys kwin-fake-keys.c fake-input.c $(pkg-config --cflags --libs wayland-client)
#include <linux/input-event-codes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <wayland-client.h>

#include "fake-input-client.h"

static struct org_kde_kwin_fake_input *fake;
static uint32_t fake_version;

static void reg_global(void *data, struct wl_registry *reg, uint32_t name, const char *iface, uint32_t version) {
    (void)data;
    if (strcmp(iface, org_kde_kwin_fake_input_interface.name) == 0) {
        fake_version = version < 4 ? version : 4;
        fake = wl_registry_bind(reg, name, &org_kde_kwin_fake_input_interface, fake_version);
    }
}

static void reg_remove(void *data, struct wl_registry *reg, uint32_t name) {
    (void)data;
    (void)reg;
    (void)name;
}

static const struct wl_registry_listener reg_listener = {reg_global, reg_remove};

// Ma evdev cho mot ky tu ASCII; *shift = can Shift. 0 = khong ho tro.
static int key_for_char(char c, int *shift) {
    static const int letters[26] = {KEY_A, KEY_B, KEY_C, KEY_D, KEY_E, KEY_F, KEY_G, KEY_H, KEY_I,
                                    KEY_J, KEY_K, KEY_L, KEY_M, KEY_N, KEY_O, KEY_P, KEY_Q, KEY_R,
                                    KEY_S, KEY_T, KEY_U, KEY_V, KEY_W, KEY_X, KEY_Y, KEY_Z};
    static const int digits[10] = {KEY_0, KEY_1, KEY_2, KEY_3, KEY_4, KEY_5, KEY_6, KEY_7, KEY_8, KEY_9};
    *shift = 0;
    if (c >= 'a' && c <= 'z') {
        return letters[c - 'a'];
    }
    if (c >= 'A' && c <= 'Z') {
        *shift = 1;
        return letters[c - 'A'];
    }
    if (c >= '0' && c <= '9') {
        return digits[c - '0'];
    }
    if (c == ' ') {
        return KEY_SPACE;
    }
    return 0;
}

static int key_for_keysym(unsigned long sym) {
    int shift = 0;
    switch (sym) {
    case 0xffe3:
        return KEY_LEFTCTRL;
    case 0xffe1:
        return KEY_LEFTSHIFT;
    case 0xffff:
        return KEY_DELETE;
    case 0xff0d:
        return KEY_ENTER;
    default:
        return sym >= 0x20 && sym <= 0x7e ? key_for_char((char)sym, &shift) : 0;
    }
}

static int send_key(struct wl_display *d, int code, int down) {
    org_kde_kwin_fake_input_keyboard_key(fake, (uint32_t)code, down ? 1u : 0u);
    return wl_display_roundtrip(d) >= 0;
}

int main(void) {
    struct wl_display *d = wl_display_connect(NULL);
    if (d == NULL) {
        puts("error khong ket noi duoc WAYLAND_DISPLAY");
        fflush(stdout);
        return 2;
    }
    struct wl_registry *reg = wl_display_get_registry(d);
    wl_registry_add_listener(reg, &reg_listener, NULL);
    wl_display_roundtrip(d);
    if (fake == NULL) {
        puts("error compositor khong co org_kde_kwin_fake_input");
        fflush(stdout);
        return 2;
    }
    if (fake_version < 4) {
        printf("error org_kde_kwin_fake_input ban %u < 4 (chua co keyboard_key)\n", fake_version);
        fflush(stdout);
        return 2;
    }
    org_kde_kwin_fake_input_authenticate(fake, "TextVN e2e", "go phim kiem thu e2e");
    wl_display_roundtrip(d);
    puts("ready");
    fflush(stdout);

    char line[4096];
    unsigned long n = 0;
    while (fgets(line, sizeof line, stdin) != NULL) {
        line[strcspn(line, "\r\n")] = '\0';
        n++;
        int ok = 0;
        if (line[0] == 'q') {
            break;
        } else if (line[0] == 'k' && line[1] == ' ') {
            char *end = NULL;
            unsigned long sym = strtoul(line + 2, &end, 0);
            int code = key_for_keysym(sym);
            ok = code != 0 && end != NULL && end[0] == ' ' && (end[1] == '0' || end[1] == '1') &&
                 send_key(d, code, end[1] == '1');
        } else if (line[0] == 't' && line[1] == ' ') {
            char *end = NULL;
            unsigned long delay = strtoul(line + 2, &end, 10);
            ok = end != NULL && end != line + 2 && end[0] == ' ';
            for (const char *p = ok ? end + 1 : ""; ok && *p != '\0'; p++) {
                int shift = 0;
                int code = key_for_char(*p, &shift);
                ok = code != 0 && (!shift || send_key(d, KEY_LEFTSHIFT, 1)) && send_key(d, code, 1) &&
                     send_key(d, code, 0) && (!shift || send_key(d, KEY_LEFTSHIFT, 0));
                if (delay > 0) {
                    usleep((useconds_t)delay * 1000);
                }
            }
        } else if (line[0] == 's' && line[1] == ' ') {
            usleep((useconds_t)strtoul(line + 2, NULL, 10) * 1000);
            ok = 1;
        }
        puts(ok ? "ok" : "err lenh khong hop le hoac mat ket noi Wayland");
        fflush(stdout);
    }
    fprintf(stderr, "kwin-fake-keys: %lu lenh\n", n);
    wl_display_disconnect(d);
    return 0;
}
