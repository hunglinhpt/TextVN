/* drive.c — SF-15: bộ thực thi lệnh session dùng chung IBus/Fcitx5 (xem lc_drive.h)
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

#include "lc_drive.h"

#include <stdlib.h>
#include <string.h>

int lc_drive_enabled_from_env(void) {
    const char *v = getenv("TEXTVN_SESSION_DRIVE");
    return (v && strcmp(v, "1") == 0) ? 1 : 0;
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
            if (ops->delete_before && c->arg0 > 0) ops->delete_before(ops->ctx, c->arg0);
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

uint32_t lc_drive_key(lc_drive *d, int down, uint32_t vk, uint32_t ch, uint32_t mods, uint64_t now_ms,
                      const lc_drive_ops *ops) {
    ime_session_event_v1 ev = ev_init(down ? IME_SEV_KEYDOWN : IME_SEV_KEYUP);
    ev.vk = vk;
    ev.ch = down ? ch : 0;
    ev.mods = mods;
    ev.now_ms = now_ms;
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
    ime_session_event_v1 ev = ev_init(IME_SEV_TIMER);
    ev.arg = id;
    ev.now_ms = now_ms;
    return lc_drive_event(d, &ev, ops);
}
