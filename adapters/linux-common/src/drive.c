/* drive.c — SF-15: bộ thực thi lệnh session dùng chung IBus/Fcitx5 (xem lc_drive.h)
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

#include "lc_drive.h"

#include "lc_compose.h"   /* lc_config_resolve_path */
#include "linux_common.h" /* lc_utf32_to_utf8 */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int env_is_1(const char *name) {
    const char *v = getenv(name);
    return (v && strcmp(v, "1") == 0) ? 1 : 0;
}

int lc_drive_enabled_from_env(void) {
    if (env_is_1("TEXTVN_SESSION_DRIVE")) return 1;
    /* SF-15c: mặc định session điều khiển; mã cũ một bản cho người dùng gặp sự cố + bóng so mã cũ (CI). */
    return (env_is_1("TEXTVN_SESSION_LEGACY") || env_is_1("TEXTVN_SESSION_SHADOW")) ? 0 : 1;
}

void lc_drive_sync_config(lc_drive *d, const lc_config_state *cfg) {
    if (!d || !d->session || !cfg || !cfg->loaded) return;
    if (d->cfg_seen && d->cfg_mtime_ns == cfg->mtime_ns && d->cfg_size == cfg->size) return;
    (void)lc_drive_reload_config_file(d);
    d->cfg_seen = 1;
    d->cfg_mtime_ns = cfg->mtime_ns;
    d->cfg_size = cfg->size;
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
    uint32_t caps = IME_SCAP_ENGINE | IME_SCAP_POLICY_LINUX | IME_SCAP_PREEDIT |
                    IME_SCAP_KEY_UP_EVENTS | IME_SCAP_FORWARD_KEY;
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

/* ---- Mô hình chữ trước caret ---- */

static size_t utf8_cut_to_boundary(const char *s, size_t len, size_t from) {
    /* Bỏ byte nối (10xxxxxx) ở đầu lát giữ lại ⇒ không cắt giữa ký tự. */
    while (from < len && ((unsigned char)s[from] & 0xC0u) == 0x80u) from++;
    return from;
}

static void doc_append(lc_drive *d, const char *s, size_t n) {
    if (!d->doc_known || !s || n == 0) return;
    if (n >= LC_DRIVE_DOC_MAX) {
        size_t from = utf8_cut_to_boundary(s, n, n - (LC_DRIVE_DOC_MAX - 1));
        s += from;
        n -= from;
        d->doc_len = 0;
    }
    if (d->doc_len + n >= LC_DRIVE_DOC_MAX) {
        size_t drop = utf8_cut_to_boundary(d->doc, d->doc_len, d->doc_len + n - (LC_DRIVE_DOC_MAX - 1));
        memmove(d->doc, d->doc + drop, d->doc_len - drop);
        d->doc_len -= drop;
    }
    memcpy(d->doc + d->doc_len, s, n);
    d->doc_len += n;
}

static void doc_delete_chars(lc_drive *d, uint32_t chars) {
    if (!d->doc_known) return;
    while (chars > 0) {
        if (d->doc_len == 0) {
            d->doc_known = 0; /* xoá quá đầu phần đã biết ⇒ không còn biết chắc */
            return;
        }
        d->doc_len--;
        while (d->doc_len > 0 && ((unsigned char)d->doc[d->doc_len] & 0xC0u) == 0x80u) d->doc_len--;
        chars--;
    }
}

void lc_drive_client_surrounding(lc_drive *d, const char *before_utf8, size_t len) {
    if (!d) return;
    if (!before_utf8) {
        d->doc_known = 0;
        d->doc_len = 0;
        return;
    }
    d->doc_known = 1;
    d->doc_len = 0;
    doc_append(d, before_utf8, len);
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
    uint32_t res = 0;
    d->autofix_started = 0;
    d->autofix_ms = 0;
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
            doc_append(d, p, n);
            if (ops->commit) ops->commit(ops->ctx, p, n);
            break;
        case IME_SCMD_DELETE_BEFORE:
            if (c->arg0 > 0) {
                doc_delete_chars(d, c->arg0);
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
        case IME_SCMD_TIMER_START:
            if (c->arg0 == LC_DRIVE_TIMER_AUTOFIX) {
                d->autofix_started = 1;
                d->autofix_ms = c->arg1;
            }
            if (ops->timer_start) ops->timer_start(ops->ctx, c->arg0, c->arg1);
            break;
        case IME_SCMD_TIMER_CANCEL:
            if (ops->timer_cancel) ops->timer_cancel(ops->ctx, c->arg0);
            break;
        case IME_SCMD_MODE_INDICATOR:
            if (ops->mode) ops->mode(ops->ctx, c->arg0 ? 1 : 0);
            break;
        case IME_SCMD_ENGINE_RESET:
            if (ops->engine_reset) ops->engine_reset(ops->ctx, c->arg0 ? 1 : 0);
            break;
        default:
            /* IME_SCMD_IPC: Linux không có khay (tray) — bỏ qua; lệnh lạ của bản mới: bỏ qua. */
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

static void send_doc(lc_drive *d) {
    if (!d || !d->session || !d->doc_known) return;
    ime_session_event_v1 ev = ev_init(IME_SEV_SURROUNDING);
    ev.text = (const uint8_t *)d->doc;
    ev.text_len = d->doc_len;
    (void)lc_drive_event(d, &ev, NULL);
}

uint32_t lc_drive_key(lc_drive *d, int down, uint32_t vk, uint32_t ch, uint32_t mods, uint64_t now_ms,
                      const lc_drive_ops *ops) {
    if (down) send_doc(d);
    ime_session_event_v1 ev = ev_init(down ? IME_SEV_KEYDOWN : IME_SEV_KEYUP);
    ev.vk = vk;
    ev.ch = down ? ch : 0;
    ev.mods = mods;
    ev.now_ms = now_ms;
    uint32_t res = lc_drive_event(d, &ev, ops);
    /* Phím in được tới app (không chord) ⇒ app tự chèn đúng ký tự đó sau phần đã commit. */
    if (down && d && (res & LC_DRIVE_FORWARDED) && !(res & LC_DRIVE_ERROR) && ch >= 0x20u &&
        ch != 0x7Fu && !(mods & (IME_MOD_CTRL | IME_MOD_ALT | IME_MOD_SUPER | IME_MOD_META))) {
        char buf[8]; /* chữ + NUL */
        size_t n = lc_utf32_to_utf8(&ch, 1, buf, sizeof(buf));
        if (n > 0 && n <= sizeof(buf)) {
            doc_append(d, buf, n);
            if (d->autofix_started && ops && ops->commit) {
                /* E118: phím forward tới app BẤT ĐỒNG BỘ (IBus/Fcitx5 trả "không xử lý", app chèn sau)
                 * còn TIMER_AUTOFIX 0 ms có thể xoá + gõ lại câu TRƯỚC khi ký tự đó vào document ⇒ xoá
                 * thiếu một ký tự rồi app chèn thêm ("Tôi đi học.."), hoàn tác lệch. Khi phím này vừa hẹn
                 * tự sửa: adapter TỰ commit ký tự trigger (đi cùng lô commit của phím — R2-165) và ăn phím,
                 * như mã cũ IBus/Fcitx5 (commit trigger trước khi sửa). */
                ops->commit(ops->ctx, buf, n);
                res = (res & ~LC_DRIVE_FORWARDED) | LC_DRIVE_EATEN;
            }
        }
    }
    /* E120: tự sửa Mode 2 hẹn 0 ms ⇒ áp NGAY trong cùng phím (cùng lô R2-165 của adapter: chốt từ + trigger
     * + xoá + gõ lại gộp thành ≤ 1 xoá + 1 commit, như mã cũ). Chạy qua timer thì vòng lặp sự kiện có thể áp
     * bản sửa ngay sau phím ⇒ hai commit cho một phím (e2e_ibus "per-key edits are atomic"). Hẹn > 0 ms
     * (Ctrl+Space khi đang soạn — R2-135) vẫn chạy ở timer. */
    if (down && d && d->autofix_started && d->autofix_ms == 0 && !(res & LC_DRIVE_ERROR)) {
        if (ops && ops->timer_cancel) ops->timer_cancel(ops->ctx, LC_DRIVE_TIMER_AUTOFIX);
        (void)lc_drive_timer(d, LC_DRIVE_TIMER_AUTOFIX, now_ms, ops);
    }
    return res;
}

uint32_t lc_drive_set_vi(lc_drive *d, int vi_on, const lc_drive_ops *ops) {
    /* = textvn_ipc::Message::ToggleViEn { app_id: "*", enabled } (đặt chế độ chung). */
    static const char on_json[] = "{\"type\":\"ToggleViEn\",\"app_id\":\"*\",\"enabled\":true}";
    static const char off_json[] = "{\"type\":\"ToggleViEn\",\"app_id\":\"*\",\"enabled\":false}";
    ime_session_event_v1 ev = ev_init(IME_SEV_IPC);
    ev.text = (const uint8_t *)(vi_on ? on_json : off_json);
    ev.text_len = vi_on ? sizeof(on_json) - 1 : sizeof(off_json) - 1;
    return lc_drive_event(d, &ev, ops);
}

uint32_t lc_drive_focus_in(lc_drive *d, const char *app_id, int secure, int terminal, uint32_t field_role,
                           uint32_t engine_caps, const lc_drive_ops *ops) {
    ime_session_event_v1 ev = ev_init(IME_SEV_FOCUS_IN);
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

uint32_t lc_drive_reset(lc_drive *d, uint32_t reset_kind, uint64_t now_ms, const lc_drive_ops *ops) {
    ime_session_event_v1 ev = ev_init(IME_SEV_RESET);
    ev.arg = reset_kind;
    ev.now_ms = now_ms;
    return lc_drive_event(d, &ev, ops);
}

uint32_t lc_drive_timer(lc_drive *d, uint32_t id, uint64_t now_ms, const lc_drive_ops *ops) {
    send_doc(d);
    ime_session_event_v1 ev = ev_init(IME_SEV_TIMER);
    ev.arg = id;
    ev.now_ms = now_ms;
    return lc_drive_event(d, &ev, ops);
}
