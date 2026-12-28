/* drive.c — SF-15: bộ thực thi lệnh session dùng chung IBus/Fcitx5 (xem lc_drive.h)
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

#if !defined(_WIN32)
#define _POSIX_C_SOURCE 200809L
#endif

#include "lc_drive.h"

#include "lc_compose.h"   /* lc_config_resolve_path */
#include "linux_common.h" /* lc_utf32_to_utf8 */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#if !defined(_WIN32)
#include <errno.h>
#include <fcntl.h>
#include <poll.h>
#include <signal.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>
#endif

void lc_drive_sync_config(lc_drive *d, const lc_config_state *cfg) {
    if (!d || !d->session || !cfg || !cfg->loaded) return;
    if (d->cfg_seen && d->cfg_mtime_ns == cfg->mtime_ns && d->cfg_size == cfg->size &&
        d->cfg_ino == cfg->ino && d->cfg_ctime_ns == cfg->ctime_ns)
        return;
    (void)lc_drive_reload_config_file(d);
    d->cfg_seen = 1;
    d->cfg_mtime_ns = cfg->mtime_ns;
    d->cfg_size = cfg->size;
    d->cfg_ino = cfg->ino;
    d->cfg_ctime_ns = cfg->ctime_ns;
}

void lc_drive_style_persist(lc_drive *d) {
    char path[1024];
    if (!d || !d->session || lc_config_resolve_path(path, sizeof(path)) != 0) return;
    (void)ime_session_style_persist(d->session, (const uint8_t *)path, strlen(path));
}

void lc_drive_set_client_caps(lc_drive *d, int surrounding, int delete_surrounding) {
    if (!d || !d->session) return;
    uint32_t caps = (surrounding ? IME_SCAP_SURROUNDING_TEXT : 0u) |
                    (delete_surrounding ? IME_SCAP_DELETE_SURROUNDING : 0u);
    (void)ime_session_set_client_caps(d->session, caps);
}

uint32_t lc_drive_caps(int surrounding, int delete_surrounding) {
    /* SF-22: surrounding IBus/Fcitx5 là cache client gửi TRƯỚC phím (E115) ⇒ session giữ mô hình chữ trước caret. */
    uint32_t caps = IME_SCAP_ENGINE | IME_SCAP_POLICY_LINUX | IME_SCAP_PREEDIT |
                    IME_SCAP_KEY_UP_EVENTS | IME_SCAP_FORWARD_KEY | IME_SCAP_DOC_MODEL;
    if (surrounding) caps |= IME_SCAP_SURROUNDING_TEXT;
    if (delete_surrounding) caps |= IME_SCAP_DELETE_SURROUNDING;
    return caps;
}

int lc_drive_init(lc_drive *d, uint32_t caps, const char *config_json, size_t len) {
    if (!d) return -1;
    memset(d, 0, sizeof(*d));
    ime_session_config_v1 cfg;
    memset(&cfg, 0, sizeof(cfg));
    cfg.abi_version = IME_SESSION_ABI_VERSION;
    cfg.caps = caps | IME_SCAP_ENGINE;
    cfg.config_json = (const uint8_t *)config_json;
    cfg.config_len = config_json ? len : 0;
    ime_session *s = NULL;
    int32_t rc = ime_session_new(&cfg, &s);
    /* Config hỏng: session vẫn được tạo với mặc định (F0-015, non-fatal). */
    if ((rc != IME_OK && rc != IME_ERR_CONFIG) || !s) return -1;
    d->session = s;
    return 0;
}

void lc_drive_free(lc_drive *d) {
    if (!d || !d->session) return;
    ime_session_free(d->session);
    d->session = NULL;
}

int lc_drive_reload_config(lc_drive *d, const char *config_json, size_t len) {
    if (!d || !d->session || !config_json || len == 0) return -1;
    return ime_session_reload_config(d->session, (const uint8_t *)config_json, len) == IME_OK ? 0 : -1;
}

/* Đọc config.json (≤ 1 MiB); NULL nếu thiếu/lỗi. Người gọi free(). */
static char *read_config_file(size_t *len) {
    char path[1024];
    *len = 0;
    if (lc_config_resolve_path(path, sizeof(path)) != 0) return NULL;
    FILE *f = fopen(path, "rb");
    if (!f) return NULL;
    enum { MAX = 1024 * 1024 };
    char *buf = (char *)malloc(MAX);
    if (buf) *len = fread(buf, 1, MAX, f);
    fclose(f);
    if (buf && *len == 0) {
        free(buf);
        buf = NULL;
    }
    return buf;
}

int lc_drive_init_from_config_file(lc_drive *d, uint32_t caps) {
    size_t len = 0;
    char *json = read_config_file(&len);
    int rc = lc_drive_init(d, caps, json, len);
    free(json);
    return rc;
}

int lc_drive_reload_config_file(lc_drive *d) {
    size_t len = 0;
    char *json = read_config_file(&len);
    int rc = json ? lc_drive_reload_config(d, json, len) : -1;
    free(json);
    return rc;
}

/* Chữ của lệnh trong arena; kiểm biên (session luôn ghi đúng, nhưng adapter không tin mù — fail-safe). */
static int cmd_text(const ime_session_out_v1 *out, const ime_session_cmd_v1 *c, const char **p,
                    size_t *len) {
    if ((size_t)c->text_off > sizeof(out->arena) ||
        (size_t)c->text_len > sizeof(out->arena) - (size_t)c->text_off) {
        return 0;
    }
    *p = (const char *)out->arena + c->text_off;
    *len = c->text_len;
    return 1;
}

uint32_t lc_drive_event(lc_drive *d, const ime_session_event_v1 *ev, const lc_drive_ops *ops) {
    if (!d || !d->session || !ev) return LC_DRIVE_ERROR;
    ime_session_out_v1 out;
    memset(&out, 0, sizeof(out));
    out.abi_version = IME_SESSION_ABI_VERSION;
    d->events++;
    if (ime_session_event(d->session, ev, &out) != IME_OK || out.count > IME_SESSION_MAX_CMDS) {
        /* Tràn/lỗi: session KHÔNG đổi trạng thái (P0-6 §4) ⇒ không áp gì, phím đi tiếp. */
        d->errors++;
        return LC_DRIVE_ERROR;
    }
    /* Kiểm toàn bộ chữ TRƯỚC khi áp lệnh đầu tiên: một lệnh hỏng ⇒ không áp nửa chừng. */
    for (uint32_t i = 0; i < out.count; i++) {
        const char *p = NULL;
        size_t n = 0;
        if (!cmd_text(&out, &out.cmds[i], &p, &n)) {
            d->errors++;
            return LC_DRIVE_ERROR;
        }
    }
    /* E238: session không reset engine ⇒ nó đã giữ từ đang soạn. */
    uint32_t res = ev->kind == IME_SEV_RESET ? LC_DRIVE_KEPT : 0u;
    static const lc_drive_ops none = {0};
    if (!ops) ops = &none;
    for (uint32_t i = 0; i < out.count; i++) {
        const ime_session_cmd_v1 *c = &out.cmds[i];
        const char *p = NULL;
        size_t n = 0;
        (void)cmd_text(&out, c, &p, &n);
        switch (c->kind) {
        case IME_SCMD_SET_PREEDIT:
            if (ops->set_preedit) ops->set_preedit(ops->ctx, p, n, c->arg0);
            break;
        case IME_SCMD_RETRACT_PREEDIT:
            if (ops->retract_preedit) ops->retract_preedit(ops->ctx);
            break;
        case IME_SCMD_COMMIT:
            if (ops->commit) ops->commit(ops->ctx, p, n);
            break;
        case IME_SCMD_DELETE_BEFORE:
            if (c->arg0 > 0) {
                if (ops->delete_before) ops->delete_before(ops->ctx, c->arg0);
            }
            break;
        case IME_SCMD_FORWARD_KEY:
            res |= LC_DRIVE_FORWARDED;
            break;
        case IME_SCMD_EAT_KEY:
            res |= LC_DRIVE_EATEN;
            break;
        case IME_SCMD_GHOST:
            if (ops->ghost) ops->ghost(ops->ctx, p, n, 0);
            break;
        case IME_SCMD_GHOST_AFTER_KEYUP:
            if (ops->ghost) ops->ghost(ops->ctx, p, n, 1);
            break;
        case IME_SCMD_ASSIST_SHOW:
            if (ops->assist_show) ops->assist_show(ops->ctx, p, n, c->arg0);
            break;
        case IME_SCMD_ASSIST_HIDE:
            if (ops->assist_hide) ops->assist_hide(ops->ctx);
            break;
        case IME_SCMD_EMOJI_INLINE_SHOW:
            if (ops->emoji_inline_show) ops->emoji_inline_show(ops->ctx, p, n, c->arg0);
            break;
        case IME_SCMD_EMOJI_INLINE_HIDE:
            if (ops->emoji_inline_hide) ops->emoji_inline_hide(ops->ctx);
            break;
        case IME_SCMD_EMOJI_OPEN_BROWSER: /* EMOJI-6f */
            if (ops->emoji_open_browser) ops->emoji_open_browser(ops->ctx);
            break;
        case IME_SCMD_TIMER_START:
            if (ops->timer_start) ops->timer_start(ops->ctx, c->arg0, c->arg1);
            break;
        case IME_SCMD_TIMER_CANCEL:
            if (ops->timer_cancel) ops->timer_cancel(ops->ctx, c->arg0);
            break;
        case IME_SCMD_MODE_INDICATOR:
            if (ops->mode) ops->mode(ops->ctx, c->arg0 ? 1 : 0);
            break;
        case IME_SCMD_ENGINE_RESET:
            res &= ~LC_DRIVE_KEPT;
            if (ops->engine_reset) ops->engine_reset(ops->ctx, c->arg0 ? 1 : 0);
            break;
        case IME_SCMD_CARET_LEFT:
            if (ops->caret_left && c->arg0 > 0) ops->caret_left(ops->ctx, c->arg0);
            break;
        case IME_SCMD_IPC: {
            /* MATH-2: lưu ToggleMath / CycleMathMode xuống config.json để bền qua khởi động lại
             * và tự đồng bộ sang mọi cửa sổ khác qua lc_drive_sync_config (IBus/Fcitx5 không chạy khay). */
            char path[1024];
            if (p && n > 0 && lc_config_resolve_path(path, sizeof(path)) == 0) {
                (void)ime_session_ipc_persist(
                    d->session,
                    (const uint8_t *)p,
                    n,
                    (const uint8_t *)path,
                    strlen(path));
            }
            break;
        }
        case IME_SCMD_MATH_SMART_PASTE: /* MATH-4 */
            if (ops->math_smart_paste) ops->math_smart_paste(ops->ctx);
            break;
        default:
            /* Lệnh lạ của bản mới: bỏ qua. */
            break;
        }
    }
    return res;
}

static ime_session_event_v1 ev_init(uint32_t kind) {
    ime_session_event_v1 ev;
    memset(&ev, 0, sizeof(ev));
    ev.abi_version = IME_SESSION_ABI_VERSION;
    ev.kind = kind;
    return ev;
}

uint32_t lc_drive_key(lc_drive *d, int down, uint32_t vk, uint32_t ch, uint32_t mods, uint64_t now_ms,
                      const lc_drive_ops *ops) {
    if (down && d && d->ctx_fresh) {
        /* E227: chỉ tin chữ client gửi SAU phím trước; dùng một lần, vì phím này sẽ đổi chữ quanh caret. */
        d->ctx_fresh = 0;
        if (ime_session_wants_context_check(d->session, vk, now_ms) == 1) {
            ime_session_event_v1 chk = ev_init(IME_SEV_CONTEXT_CHECK);
            chk.text = (const uint8_t *)d->ctx_before;
            chk.text_len = d->ctx_len;
            chk.arg = d->ctx_after ? 1u : 0u;
            (void)lc_drive_event(d, &chk, ops);
        }
    }
    ime_session_event_v1 ev = ev_init(down ? IME_SEV_KEYDOWN : IME_SEV_KEYUP);
    ev.vk = vk;
    ev.ch = down ? ch : 0;
    ev.mods = mods;
    ev.now_ms = now_ms;
    uint32_t res = lc_drive_event(d, &ev, ops);
    /* SF-22: phím forward (app tự chèn) được SESSION cộng vào mô hình chữ trước caret — lc_drive không giữ bản riêng. */
    /* E118/E120 (SF-20): tự sửa Mode 2 ở phím trigger do SESSION gộp vào lệnh của chính phím đó
     * (`ComposePolicy::LINUX.inline_auto_fix` — forward bất đồng bộ): ≤ 1 xoá + 1 commit, ăn phím. lc_drive chỉ
     * thực thi (G22) — không còn nhánh riêng. */
    return res;
}

/* = textvn_ipc::Message::ToggleViEn { app_id: key, enabled } — MỘT đường cho mọi công tắc của khay/state.json. */
static uint32_t send_toggle(lc_drive *d, const char *key, int on, const lc_drive_ops *ops) {
    char json[96];
    int n = snprintf(json, sizeof(json), "{\"type\":\"ToggleViEn\",\"app_id\":\"%s\",\"enabled\":%s}", key,
                     on ? "true" : "false");
    if (n <= 0 || (size_t)n >= sizeof(json)) return LC_DRIVE_ERROR;
    ime_session_event_v1 ev = ev_init(IME_SEV_IPC);
    ev.text = (const uint8_t *)json;
    ev.text_len = (size_t)n;
    return lc_drive_event(d, &ev, ops);
}

uint32_t lc_drive_set_vi(lc_drive *d, int vi_on, const lc_drive_ops *ops) {
    return send_toggle(d, "*", vi_on, ops); /* chế độ Việt/Anh chung */
}

uint32_t lc_drive_set_assist(lc_drive *d, int assist_on, const lc_drive_ops *ops) {
    /* E125: công tắc Trợ lý của khay (state.json `assist_enabled` / IPC) — khoá `"assist"` như TSF/IMK
     * (`ASSIST_STATE_KEY` của session). Trước E125 chỉ mã cũ đọc công tắc này ⇒ tắt ở khay mà session vẫn sửa. */
    return send_toggle(d, "assist", assist_on, ops);
}

uint32_t lc_drive_focus_in(lc_drive *d, const char *app_id, int secure, int terminal, uint32_t field_role,
                           uint32_t engine_caps, uint64_t now_ms, const lc_drive_ops *ops) {
    ime_session_event_v1 ev = ev_init(IME_SEV_FOCUS_IN);
    ev.now_ms = now_ms;
    ev.text = (const uint8_t *)(app_id ? app_id : "");
    ev.text_len = app_id ? strlen(app_id) : 0;
    ev.arg = field_role;
    ev.mods = (secure ? IME_SFOCUS_SECURE : 0u) | (terminal ? IME_SFOCUS_TERMINAL : 0u);
    ev.ch = engine_caps;
    return lc_drive_event(d, &ev, ops);
}

uint32_t lc_drive_focus_out(lc_drive *d, const lc_drive_ops *ops) {
    ime_session_event_v1 ev = ev_init(IME_SEV_FOCUS_OUT);
    return lc_drive_event(d, &ev, ops);
}

uint32_t lc_drive_surrounding(lc_drive *d, const char *before_utf8, size_t len, const lc_drive_ops *ops) {
    ime_session_event_v1 ev = ev_init(IME_SEV_SURROUNDING);
    ev.text = (const uint8_t *)before_utf8;
    ev.text_len = before_utf8 ? len : 0;
    return lc_drive_event(d, &ev, ops);
}

void lc_drive_client_surrounding(lc_drive *d, const char *before_utf8, size_t len, int text_after) {
    /* SF-22: cache client = NỀN của mô hình chữ trước caret do session giữ (`IME_SCAP_DOC_MODEL`). Không có
     * surrounding ⇒ không gửi gì: session đã coi là "không biết" từ lúc FOCUS_IN (fail-safe D12). */
    if (!d) return;
    d->ctx_fresh = 0;
    if (!before_utf8) return;
    (void)lc_drive_surrounding(d, before_utf8, len, NULL);
    size_t from = len > sizeof(d->ctx_before) ? len - sizeof(d->ctx_before) : 0;
    while (from < len && ((unsigned char)before_utf8[from] & 0xC0u) == 0x80u) from++; /* không cắt giữa ký tự */
    d->ctx_len = len - from;
    memcpy(d->ctx_before, before_utf8 + from, d->ctx_len);
    d->ctx_after = text_after;
    d->ctx_fresh = 1;
}

uint32_t lc_drive_reset(lc_drive *d, uint32_t reset_kind, uint64_t now_ms, const lc_drive_ops *ops) {
    ime_session_event_v1 ev = ev_init(IME_SEV_RESET);
    ev.arg = reset_kind;
    ev.now_ms = now_ms;
    return lc_drive_event(d, &ev, ops);
}

uint32_t lc_toolkit_reset_kind(void) {
    const char *display = getenv("WAYLAND_DISPLAY");
    const char *type = getenv("XDG_SESSION_TYPE");
    const int wayland = (display && display[0]) || (type && strcmp(type, "wayland") == 0);
    return wayland ? IME_SRESET_TOOLKIT : IME_SRESET_TOOLKIT_UNSEEN;
}

uint32_t lc_drive_timer(lc_drive *d, uint32_t id, uint64_t now_ms, const lc_drive_ops *ops) {
    ime_session_event_v1 ev = ev_init(IME_SEV_TIMER);
    ev.arg = id;
    ev.now_ms = now_ms;
    return lc_drive_event(d, &ev, ops);
}

/* MATH-4 (G8): kiểm tra cờ riêng tư trên danh sách MIME clipboard Linux (KDE/Klipper/KeePassXC). */
int lc_clipboard_types_are_private(const char *types, size_t len) {
    static const char hint[] = "x-kde-passwordManagerHint";
    const size_t hlen = sizeof(hint) - 1u;
    if (!types || len < hlen) return 0;
    for (size_t i = 0; i + hlen <= len; i++) {
        if (memcmp(types + i, hint, hlen) == 0) return 1;
    }
    return 0;
}

#if !defined(_WIN32)
#define LC_CLIP_TIMEOUT_MS 250u /* hygiene-session: os — poll() timeout đọc clipboard Linux (chống deadlock) */

static uint64_t clip_monotonic_ms(void) {
    struct timespec ts;
    if (clock_gettime(CLOCK_MONOTONIC, &ts) != 0) return 0;
    return (uint64_t)ts.tv_sec * 1000u + (uint64_t)(ts.tv_nsec / 1000000L);
}

static void kill_and_reap(pid_t pid) {
    (void)kill(pid, SIGKILL);
    int status = 0;
    while (waitpid(pid, &status, 0) < 0 && errno == EINTR) {}
}

/* Chạy lệnh đọc clipboard với hạn cứng LC_CLIP_TIMEOUT_MS (poll non-blocking + SIGKILL nếu treo)
 * để tránh treo/deadlock khi chính cửa sổ đang focus giữ clipboard (review PR #516 BLOCKER 1). */
static int run_clip_cmd(char *const argv[], char *buf, size_t cap, size_t *out_len) {
    if (!buf || cap < 2u || !out_len) return -1;
    *out_len = 0;
    buf[0] = '\0';
    int pfd[2];
    if (pipe(pfd) != 0) return -1;
    pid_t pid = fork();
    if (pid < 0) {
        close(pfd[0]);
        close(pfd[1]);
        return -1;
    }
    if (pid == 0) {
        close(pfd[0]);
        (void)dup2(pfd[1], STDOUT_FILENO);
        close(pfd[1]);
        int devnull = open("/dev/null", O_RDWR);
        if (devnull >= 0) {
            (void)dup2(devnull, STDIN_FILENO);
            (void)dup2(devnull, STDERR_FILENO);
            if (devnull > 2) close(devnull);
        }
        execvp(argv[0], argv);
        _exit(127);
    }
    close(pfd[1]);
    int fl = fcntl(pfd[0], F_GETFL, 0);
    if (fl >= 0) (void)fcntl(pfd[0], F_SETFL, fl | O_NONBLOCK);

    const uint64_t deadline = clip_monotonic_ms() + LC_CLIP_TIMEOUT_MS;
    size_t total = 0;
    int timed_out = 0;
    int oversized = 0;
    for (;;) {
        uint64_t now = clip_monotonic_ms();
        if (now >= deadline) {
            timed_out = 1;
            break;
        }
        int rem = (int)(deadline - now);
        struct pollfd fds;
        fds.fd = pfd[0];
        fds.events = POLLIN;
        fds.revents = 0;
        int pr = poll(&fds, 1, rem);
        if (pr < 0) {
            if (errno == EINTR) continue;
            timed_out = 1;
            break;
        }
        if (pr == 0) {
            timed_out = 1;
            break;
        }
        for (;;) {
            if (total + 1u >= cap) {
                /* Dữ liệu vượt trần cap — từ chối để không bao giờ đọc danh sách MIME/clipboard bị cắt cụt. */
                oversized = 1;
                break;
            }
            ssize_t n = read(pfd[0], buf + total, cap - 1u - total);
            if (n > 0) {
                total += (size_t)n;
                continue;
            }
            if (n == 0) {
                goto done_read;
            }
            if (errno == EAGAIN || errno == EWOULDBLOCK) break;
            if (errno == EINTR) continue;
            timed_out = 1;
            goto done_read;
        }
        if (oversized) break;
    }
done_read:
    close(pfd[0]);
    if (timed_out || oversized) {
        kill_and_reap(pid);
        buf[0] = '\0';
        *out_len = 0;
        return -1;
    }
    int status = 0;
    for (;;) {
        pid_t r = waitpid(pid, &status, WNOHANG);
        if (r == pid) break;
        if (r < 0) {
            if (errno == EINTR) continue;
            buf[0] = '\0';
            *out_len = 0;
            return -1;
        }
        if (clip_monotonic_ms() >= deadline) {
            kill_and_reap(pid);
            buf[0] = '\0';
            *out_len = 0;
            return -1;
        }
        struct timespec nap = {0, 5000000L}; /* 5 ms */
        (void)nanosleep(&nap, NULL);
    }
    buf[total] = '\0';
    *out_len = total;
    return (WIFEXITED(status) && WEXITSTATUS(status) == 0) ? 0 : -1;
}

/* Đọc clipboard Linux kiểu FAIL-CLOSED (G8, review PR #516 BLOCKER 2):
 * CHỈ đọc văn bản sau khi bước kiểm tra MIME (--list-types / -t TARGETS) thành công (exit 0)
 * VÀ xác nhận không chứa `x-kde-passwordManagerHint`. Không dùng `xsel` vì không đọc được MIME. */
static int read_linux_clipboard_safe(char *buf, size_t cap, size_t *out_len) {
    char types[4096];
    size_t tlen = 0;
    const char *wl = getenv("WAYLAND_DISPLAY");
    if (wl && wl[0] != '\0') {
        char *const argv_types[] = {(char *)"wl-paste", (char *)"--list-types", NULL};
        if (run_clip_cmd(argv_types, types, sizeof(types), &tlen) == 0) {
            if (lc_clipboard_types_are_private(types, tlen)) return -1;
            char *const argv_utf8[] = {
                (char *)"wl-paste", (char *)"--no-newline", (char *)"--type",
                (char *)"text/plain;charset=utf-8", NULL};
            if (run_clip_cmd(argv_utf8, buf, cap, out_len) == 0 && *out_len > 0) return 0;
            char *const argv_plain[] = {(char *)"wl-paste", (char *)"--no-newline", NULL};
            if (run_clip_cmd(argv_plain, buf, cap, out_len) == 0 && *out_len > 0) return 0;
            return -1;
        }
        /* wl-paste không sẵn hoặc lỗi/quá hạn: không đọc qua wl-paste; nếu có DISPLAY XWayland,
         * nhánh X11 bên dưới vẫn phải tự vượt qua cổng xclip -t TARGETS exit 0 (fail-closed). */
    }
    const char *disp = getenv("DISPLAY");
    if (disp && disp[0] != '\0') {
        char *const argv_targets[] = {
            (char *)"xclip", (char *)"-o", (char *)"-selection", (char *)"clipboard",
            (char *)"-t", (char *)"TARGETS", NULL};
        if (run_clip_cmd(argv_targets, types, sizeof(types), &tlen) != 0) return -1;
        if (lc_clipboard_types_are_private(types, tlen)) return -1;
        char *const argv_xclip[] = {
            (char *)"xclip", (char *)"-o", (char *)"-selection", (char *)"clipboard", NULL};
        if (run_clip_cmd(argv_xclip, buf, cap, out_len) == 0 && *out_len > 0) return 0;
    }
    return -1;
}
#endif

int lc_drive_smart_paste(lc_drive *d, char *out_utf8, size_t cap, size_t *out_len) {
    if (!d || !d->session || !out_utf8 || cap < 2u || !out_len) return 0;
    *out_len = 0;
    out_utf8[0] = '\0';
#if defined(_WIN32)
    return 0;
#else
    char clip[65536];
    size_t clip_len = 0;
    if (read_linux_clipboard_safe(clip, sizeof(clip), &clip_len) != 0 || clip_len == 0) {
        return 0;
    }
    size_t written = 0;
    int32_t rc = ime_session_smart_paste(
        d->session, (const uint8_t *)clip, clip_len, (uint8_t *)out_utf8, cap, &written, NULL, 0,
        NULL, NULL, 0, NULL);
    if (rc == IME_OK && written > 0) {
        *out_len = written;
        return 1;
    }
    return 0;
#endif
}
