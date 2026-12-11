// SPDX-License-Identifier: GPL-3.0-or-later
// mutter-rd-keys.c - GNOME-WL: dua phim THAT vao phien mutter (GNOME Wayland) qua API
// org.gnome.Mutter.RemoteDesktop - cung duong gnome-remote-desktop dung.
//
// Vi sao: mutter KHONG cai dat zwp_virtual_keyboard_manager_v1 (giao thuc cua wtype), nen ca
// gnome-wayland truoc day dung o "wtype 'abc' -> 0 byte" ngay ca khi chua co IM. Phim tao o day
// di qua thiet bi ao cua chinh mutter (ClutterVirtualInputDevice) -> focus Wayland -> app, y nhu
// ban phim that, nen IBus/TextVN nhan dung luong phim nhu nguoi dung go.
//
// Phien RemoteDesktop song cung ket noi D-Bus cua tien trinh tao no, vi vay day la tien trinh
// SONG suot ca chay (gdbus call mot lan se dong phien ngay). Giao thuc dong lenh tren stdin,
// moi lenh tra mot dong "ok" hoac "err <ly do>" tren stdout (de script dong bo):
//   k <keysym> <1|0>     nhan/nha mot keysym (vd k 0xffe3 1 = nhan Ctrl trai)
//   t <delay_ms> <chu>   go tung ky tu ASCII in duoc (nhan+nha), cach nhau delay_ms
//   s <ms>               ngu
//   q                    dung phien va thoat
// Dong dau tien sau khi khoi dong: "ready <duong-dan-phien>" hoac "error <ly do>" (exit 2).
// Khong log noi dung phim (G8): chi in so lenh va loi.
// Build: cc -O2 -Wall -Wextra -Werror -o mutter-rd-keys mutter-rd-keys.c $(pkg-config --cflags --libs gio-2.0)
#include <gio/gio.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

#define RD_BUS "org.gnome.Mutter.RemoteDesktop"
#define RD_PATH "/org/gnome/Mutter/RemoteDesktop"
#define RD_IFACE "org.gnome.Mutter.RemoteDesktop"
#define RD_SESSION_IFACE "org.gnome.Mutter.RemoteDesktop.Session"

static GDBusConnection *bus;
static char *session_path;

static gboolean call_session(const char *method, GVariant *args, GError **err) {
    GVariant *r = g_dbus_connection_call_sync(bus, RD_BUS, session_path, RD_SESSION_IFACE, method, args, NULL,
                                              G_DBUS_CALL_FLAGS_NONE, 5000, NULL, err);
    if (r == NULL) {
        return FALSE;
    }
    g_variant_unref(r);
    return TRUE;
}

static gboolean keysym(guint32 sym, gboolean down, GError **err) {
    return call_session("NotifyKeyboardKeysym", g_variant_new("(ub)", sym, down), err);
}

static void reply(gboolean ok, GError *err) {
    if (ok) {
        puts("ok");
    } else {
        printf("err %s\n", err != NULL ? err->message : "lenh khong hop le");
    }
    fflush(stdout);
    g_clear_error(&err);
}

int main(void) {
    GError *err = NULL;
    bus = g_bus_get_sync(G_BUS_TYPE_SESSION, NULL, &err);
    if (bus == NULL) {
        printf("error session bus: %s\n", err->message);
        fflush(stdout);
        return 2;
    }
    GVariant *r = g_dbus_connection_call_sync(bus, RD_BUS, RD_PATH, RD_IFACE, "CreateSession", NULL,
                                              G_VARIANT_TYPE("(o)"), G_DBUS_CALL_FLAGS_NONE, 10000, NULL, &err);
    if (r == NULL) {
        printf("error CreateSession: %s\n", err->message);
        fflush(stdout);
        return 2;
    }
    g_variant_get(r, "(o)", &session_path);
    g_variant_unref(r);
    if (!call_session("Start", NULL, &err)) {
        printf("error Start: %s\n", err->message);
        fflush(stdout);
        return 2;
    }
    printf("ready %s\n", session_path);
    fflush(stdout);

    char line[4096];
    unsigned long n = 0;
    while (fgets(line, sizeof line, stdin) != NULL) {
        line[strcspn(line, "\r\n")] = '\0';
        n++;
        if (line[0] == 'q') {
            break;
        }
        if (line[0] == 'k' && line[1] == ' ') {
            char *end = NULL;
            unsigned long sym = strtoul(line + 2, &end, 0);
            gboolean ok = end != NULL && end != line + 2 && (end[0] == ' ') && (end[1] == '0' || end[1] == '1');
            reply(ok && keysym((guint32)sym, end[1] == '1', &err), err);
            err = NULL;
        } else if (line[0] == 't' && line[1] == ' ') {
            char *end = NULL;
            unsigned long delay = strtoul(line + 2, &end, 10);
            gboolean ok = end != NULL && end != line + 2 && end[0] == ' ';
            for (const char *p = ok ? end + 1 : ""; ok && *p != '\0'; p++) {
                unsigned char c = (unsigned char)*p;
                if (c < 0x20 || c > 0x7e) {
                    ok = FALSE; // chi ASCII in duoc: keysym Latin-1 = ma ky tu
                    break;
                }
                ok = keysym(c, TRUE, &err) && keysym(c, FALSE, &err);
                if (delay > 0) {
                    g_usleep((gulong)delay * 1000);
                }
            }
            reply(ok, err);
            err = NULL;
        } else if (line[0] == 's' && line[1] == ' ') {
            g_usleep((gulong)strtoul(line + 2, NULL, 10) * 1000);
            reply(TRUE, NULL);
        } else {
            reply(FALSE, NULL);
        }
    }
    call_session("Stop", NULL, NULL);
    fprintf(stderr, "mutter-rd-keys: %lu lenh\n", n);
    return 0;
}
