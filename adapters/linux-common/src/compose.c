/* compose.c — Mô hình preedit dùng chung (port của windows-tsf/src/compose.rs)
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

#define _POSIX_C_SOURCE 200809L

#include "lc_compose.h"
#include "linux_common.h"
#include "textvn_settings.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>

/* ---- Phân loại phím ---- */

lc_key lc_key_classify(uint32_t vk, uint32_t ch) {
    lc_key k = { LC_KEY_OTHER, 0 };
    switch (vk) {
    case LC_VK_BACK:   k.kind = LC_KEY_BACKSPACE; return k;
    case LC_VK_TAB:    k.kind = LC_KEY_TAB;       return k;
    case LC_VK_RETURN: k.kind = LC_KEY_ENTER;     return k;
    case LC_VK_ESCAPE: k.kind = LC_KEY_ESCAPE;    return k;
    default: break;
    }
    switch (ch) {
    case '\n': case '\r': k.kind = LC_KEY_ENTER;     return k;
    case '\t':            k.kind = LC_KEY_TAB;       return k;
    case 0x08:            k.kind = LC_KEY_BACKSPACE; return k;
    case 0x1B:            k.kind = LC_KEY_ESCAPE;    return k;
    default: break;
    }
    /* Ký tự in được: không phải C0/DEL/C1, không phải surrogate. */
    if (ch >= 0x20 && ch != 0x7F && !(ch >= 0x80 && ch < 0xA0) &&
        !(ch >= 0xD800 && ch <= 0xDFFF) && ch <= 0x10FFFF) {
        k.kind = LC_KEY_CHAR;
        k.ch = ch;
    }
    return k;
}

lc_key lc_key_classify_with_mods(uint32_t vk, uint32_t ch, uint32_t mods) {
    if ((vk == LC_VK_SPACE || ch == ' ') && ((mods & ~IME_MOD_CAPS) == IME_MOD_CTRL)) {
        return (lc_key){ LC_KEY_CTRL_SPACE, 0 };
    }
    return lc_key_classify(vk, ch);
}

uint32_t lc_key_engine_ch(lc_key key) {
    return key.kind == LC_KEY_CHAR ? key.ch : 0;
}

void lc_key_to_ime(lc_key key, uint32_t vk, uint32_t mods, ime_key_v1 *out) {
    memset(out, 0, sizeof(*out));
    out->abi_version = IME_ABI_VERSION;
    switch (key.kind) {
    case LC_KEY_BACKSPACE:  out->vk = LC_VK_BACK;   break;
    case LC_KEY_TAB:        out->vk = LC_VK_TAB;    break;
    case LC_KEY_ENTER:      out->vk = LC_VK_RETURN; break;
    case LC_KEY_ESCAPE:     out->vk = LC_VK_ESCAPE; break;
    case LC_KEY_CTRL_SPACE: out->vk = LC_VK_SPACE;  break;
    case LC_KEY_CHAR:       out->vk = key.ch == ' ' ? LC_VK_SPACE : vk; break;
    case LC_KEY_OTHER:      out->vk = vk; break;
    }
    out->ch = lc_key_engine_ch(key);
    out->mods = mods;
    out->key_down = 1;
}

/* ---- Kế hoạch ---- */

static void plan_zero(lc_plan *p) {
    memset(p, 0, sizeof(*p));
}

void lc_plan_pass_through(const lc_comp *cur, lc_plan *out) {
    plan_zero(out);
    out->end = cur->len > 0;
    out->eaten = 0;
}

/* SF-3 (P0-6 §5 compose, G22): kế hoạch do planner DÙNG CHUNG `textvn_session::compose` tính
 * (C ABI `ime_compose_plan`, chính sách IME_COMPOSE_POLICY_LINUX: ranh giới in được commit từ
 * rồi forward phím, tối đa LC_COMP_MAX, Ctrl+Space reset). Bản C cũ chỉ còn làm oracle trong
 * tests/test_compose.c (parity tạm, xoá khi session thành mặc định). Lỗi ABI ⇒ fail-open:
 * commit nguyên văn, phím đi thẳng. */
void lc_plan_key(const lc_comp *cur, lc_key key, const ime_result_v1 *r, lc_plan *out) {
    ime_compose_plan_v1 p;
    p.abi_version = IME_COMPOSE_ABI_VERSION;
    plan_zero(out);
    if (ime_compose_plan(IME_COMPOSE_POLICY_LINUX, cur->text, cur->len, (uint32_t)key.kind,
                         key.ch, r, &p) != IME_OK ||
        p.text_len > LC_COMP_MAX) {
        lc_plan_pass_through(cur, out);
        return;
    }
    out->delete_before = (uint16_t)p.delete_before;
    out->cursor_left = (uint16_t)p.cursor_left;
    out->has_text = p.has_text != 0;
    out->end = p.end != 0;
    out->eaten = p.eaten != 0;
    out->reset_engine = p.reset_engine != 0;
    out->text_len = p.text_len;
    memcpy(out->text, p.text, (size_t)p.text_len * sizeof(uint32_t));
}

void lc_comp_apply(lc_comp *cur, const lc_plan *plan) {
    if (plan->end || plan->reset_engine) {
        cur->len = 0;
        return;
    }
    if (plan->has_text) {
        memcpy(cur->text, plan->text, plan->text_len * sizeof(uint32_t));
        cur->len = plan->text_len;
    }
}

const uint32_t *lc_plan_commit_text(const lc_comp *cur, const lc_plan *plan, size_t *out_len) {
    if (plan->has_text) {
        *out_len = plan->text_len;
        return plan->text;
    }
    *out_len = cur->len;
    return cur->text;
}

/* ---- Ctrl+Shift ---- */

static int64_t monotonic_us(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (int64_t)ts.tv_sec * 1000000 + ts.tv_nsec / 1000;
}

void lc_modifier_toggle_down(lc_modifier_toggle *t, lc_modifier which,
                             int ctrl_down, int shift_down, int alt_or_super) {
    int was_ctrl_armed = t->ctrl_armed;
    if (which == LC_MOD_KEY_CTRL) {
        t->armed = shift_down && !alt_or_super;
    } else if (which == LC_MOD_KEY_SHIFT) {
        t->armed = ctrl_down && !alt_or_super;
    } else {
        t->armed = 0;
    }
    t->ctrl_armed = (which == LC_MOD_KEY_CTRL) && !shift_down && !alt_or_super;
    if (t->ctrl_armed && !was_ctrl_armed) {
        t->ctrl_down_us = monotonic_us();
    }
}

int lc_modifier_toggle_up(lc_modifier_toggle *t, lc_modifier which) {
    if ((which == LC_MOD_KEY_CTRL || which == LC_MOD_KEY_SHIFT) && t->armed) {
        t->armed = 0;
        t->ctrl_armed = 0;
        return 1;
    }
    return 0;
}

int lc_modifier_ctrl_tap_up(lc_modifier_toggle *t, lc_modifier which) {
    if (which == LC_MOD_KEY_CTRL && t->ctrl_armed) {
        t->ctrl_armed = 0;
        return monotonic_us() - t->ctrl_down_us <= LC_CTRL_TAP_MAX_US;
    }
    if (which != LC_MOD_NONE) {
        t->ctrl_armed = 0;
    }
    return 0;
}

void lc_modifier_toggle_reset(lc_modifier_toggle *t) {
    t->armed = 0;
    t->ctrl_armed = 0;
}

/* ---- SF-2 shadow: lc_modifier_toggle vs textvn-session ---- */

static uint32_t shadow_vk(lc_modifier which, int is_space, int is_enter) {
    switch (which) {
    case LC_MOD_KEY_CTRL: return LC_VK_CONTROL;
    case LC_MOD_KEY_SHIFT: return LC_VK_SHIFT;
    case LC_MOD_KEY_OTHER_MODIFIER: return LC_VK_MENU; /* Alt/Super/Lock: đều huỷ */
    default:
        /* phím thường: chỉ Space (chord ADR-011) và Enter (R2-171) cần mã thật */
        return is_space ? LC_VK_SPACE : (is_enter ? LC_VK_RETURN : 0u);
    }
}

/* G8: chỉ loại phím, không bao giờ ký tự. */
static const char *shadow_key_kind(lc_modifier which, int is_space) {
    switch (which) {
    case LC_MOD_KEY_CTRL: return "ctrl";
    case LC_MOD_KEY_SHIFT: return "shift";
    case LC_MOD_KEY_OTHER_MODIFIER: return "other-modifier";
    default: return is_space ? "space" : "non-modifier";
    }
}

/* Đích log shadow: TEXTVN_SESSION_SHADOW_LOG=<tệp> (CI/dev — stderr của engine IBus không tới
 * log của ibus-daemon), mặc định stderr. Chỉ dòng đếm, không chữ (G8). */
static FILE *shadow_log(void) {
    static FILE *fp;
    static int init;
    if (!init) {
        init = 1;
        const char *path = getenv("TEXTVN_SESSION_SHADOW_LOG");
        if (path && *path) {
            fp = fopen(path, "a");
            if (fp) setvbuf(fp, NULL, _IOLBF, 0);
        }
    }
    return fp ? fp : stderr;
}

static uint64_t shadow_now_ms(const lc_session_shadow *s) {
    if (s->now_override_ms) return s->now_override_ms;
    return (uint64_t)(monotonic_us() / 1000);
}

/* Đẩy 1 sự kiện vào session; trả số lệnh `want` (IME_SCMD_*) session phát — với
 * IME_SCMD_ENGINE_RESET trả 1 + arg0 (1 = xoá sạch, 2 = giữ mốc đầu dòng) — 0 nếu không có,
 * -1 nếu lỗi ABI (khi đó shadow tự tắt — không bao giờ ảnh hưởng mã cũ). */
static int shadow_feed_cmd(lc_session_shadow *s, uint32_t kind, uint32_t vk, uint32_t mods,
                           uint32_t arg, uint32_t want) {
    ime_session_event_v1 ev;
    memset(&ev, 0, sizeof(ev));
    ev.abi_version = IME_SESSION_ABI_VERSION;
    ev.kind = kind;
    ev.vk = vk;
    ev.mods = mods;
    ev.arg = arg;
    ev.now_ms = shadow_now_ms(s);
    ime_session_out_v1 out;
    memset(&out, 0, sizeof(out));
    out.abi_version = IME_SESSION_ABI_VERSION;
    if (ime_session_event(s->session, &ev, &out) != IME_OK) {
        lc_session_shadow_free(s);
        return -1;
    }
    for (uint32_t i = 0; i < out.count && i < IME_SESSION_MAX_CMDS; i++) {
        if (out.cmds[i].kind == want) {
            return want == IME_SCMD_ENGINE_RESET ? 1 + (int)(out.cmds[i].arg0 != 0) : 1;
        }
    }
    return 0;
}

/* Bật/tắt Việt–Anh (MODE_INDICATOR) ở sự kiện này? */
static int shadow_feed(lc_session_shadow *s, uint32_t kind, uint32_t vk, uint32_t mods,
                       uint32_t arg) {
    return shadow_feed_cmd(s, kind, vk, mods, arg, IME_SCMD_MODE_INDICATOR);
}

static void shadow_compare(lc_session_shadow *s, const char *phase, lc_modifier which,
                           int is_space, int legacy, int session) {
    if (session < 0) return;
    if (legacy) s->toggles++;
    if (session) s->session_toggles++;
    if ((legacy != 0) == (session != 0)) return;
    s->mismatches++;
    fprintf(shadow_log(), "textvn: SF2 shadow mismatch %s key=%s legacy=%d session=%d (total %u)\n",
            phase, shadow_key_kind(which, is_space), legacy != 0, session != 0,
            (unsigned)s->mismatches);
}

void lc_session_shadow_init(lc_session_shadow *s) {
    if (!s) return;
    memset(s, 0, sizeof(*s));
    const char *v = getenv("TEXTVN_SESSION_SHADOW");
    if (v && strcmp(v, "1") == 0 && lc_session_shadow_init_force(s) == 0) {
        fprintf(shadow_log(), "textvn: SF2 shadow on (textvn-session toggle)\n");
    }
}

int lc_session_shadow_init_force(lc_session_shadow *s) {
    if (!s) return -1;
    if (s->session) return 0;
    ime_session_config_v1 cfg;
    memset(&cfg, 0, sizeof(cfg));
    cfg.abi_version = IME_SESSION_ABI_VERSION;
    cfg.caps = IME_SCAP_PREEDIT | IME_SCAP_SURROUNDING_TEXT | IME_SCAP_DELETE_SURROUNDING |
               IME_SCAP_KEY_UP_EVENTS | IME_SCAP_FORWARD_KEY;
    ime_session *ss = NULL;
    if (ime_session_new(&cfg, &ss) != IME_OK || !ss) return -1;
    s->session = ss;
    return 0;
}

void lc_session_shadow_free(lc_session_shadow *s) {
    if (!s || !s->session) return;
    ime_session_free(s->session);
    s->session = NULL;
}

void lc_session_shadow_reset(lc_session_shadow *s) {
    if (!s || !s->session) return;
    (void)shadow_feed(s, IME_SEV_RESET, 0, 0, IME_SRESET_FOCUS);
}

void lc_session_shadow_toolkit_reset(lc_session_shadow *s, int legacy_line_start) {
    if (!s || !s->session) return;
    int got = shadow_feed_cmd(s, IME_SEV_RESET, 0, 0, IME_SRESET_TOOLKIT, IME_SCMD_ENGINE_RESET);
    if (got < 0) return;
    int session_line_start = got == 2;
    if (got == 0 || (legacy_line_start != 0) != session_line_start) {
        s->mismatches++;
        fprintf(shadow_log(),
                "textvn: SF2 shadow mismatch reset line_start legacy=%d session=%d (total %u)\n",
                legacy_line_start != 0, session_line_start, (unsigned)s->mismatches);
    }
}

void lc_session_shadow_key_down(lc_session_shadow *s, lc_modifier which, int is_space,
                                int is_enter, int ctrl_down, int shift_down, int alt_or_super,
                                int legacy_toggled) {
    if (!s || !s->session) return;
    uint32_t mods = 0;
    if (ctrl_down) mods |= IME_MOD_CTRL;
    if (shift_down) mods |= IME_MOD_SHIFT;
    if (alt_or_super) mods |= IME_MOD_ALT;
    int got = shadow_feed(s, IME_SEV_KEYDOWN, shadow_vk(which, is_space, is_enter), mods, 0);
    shadow_compare(s, "keydown", which, is_space, legacy_toggled, got);
}

void lc_session_shadow_key_up(lc_session_shadow *s, lc_modifier which, int legacy_toggled) {
    if (!s || !s->session) return;
    int got = shadow_feed(s, IME_SEV_KEYUP, shadow_vk(which, 0, 0), 0, 0);
    shadow_compare(s, "keyup", which, 0, legacy_toggled, got);
}

/* R2-152: lưu dữ liệu học vào config.json (Linux không có tray; gọi lúc mất focus). */
void lc_style_persist(ime_instance *inst) {
    char path[1024];
    if (inst && lc_config_resolve_path(path, sizeof(path)) == 0) {
        (void)ime_style_profile_persist(inst, (const uint8_t *)path, strlen(path));
    }
}

int lc_engine_ctrl_tap(ime_instance *inst, ime_result_v1 *out) {
    if (!inst || !out) return IME_ERR_INVALID_ARG;
    ime_key_v1 k;
    ime_result_v1 dummy;
    memset(&k, 0, sizeof(k));
    memset(&dummy, 0, sizeof(dummy));
    k.abi_version = IME_ABI_VERSION;
    k.vk = 0x11u; /* VK_CONTROL */
    k.mods = IME_MOD_CTRL;
    k.key_down = 1;
    int32_t rc = ime_key(inst, &k, &dummy);
    if (rc != IME_OK) return rc;
    k.mods = 0;
    k.key_down = 0;
    memset(out, 0, sizeof(*out));
    return ime_key(inst, &k, out);
}

/* ---- config.json ---- */

int lc_textvn_file_path(char *out, size_t max_len, const char *name) {
    if (!out || max_len == 0 || !name) return -1;
    const char *xdg = getenv("XDG_CONFIG_HOME");
    int n;
    if (xdg && xdg[0] == '/') {
        n = snprintf(out, max_len, "%s/TextVN/%s", xdg, name);
    } else {
        const char *home = getenv("HOME");
        if (!home || !home[0]) return -1;
        n = snprintf(out, max_len, "%s/.config/TextVN/%s", home, name);
    }
    return (n > 0 && (size_t)n < max_len) ? 0 : -1;
}

int lc_config_resolve_path(char *out, size_t max_len) {
    return lc_textvn_file_path(out, max_len, "config.json");
}

int lc_state_resolve_path(char *out, size_t max_len) {
    return lc_textvn_file_path(out, max_len, "state.json");
}

/* stat → (mtime_ns, size); 0 nếu là file thường. */
static int file_stamp(const char *path, long long *mtime_ns, long long *size) {
    struct stat sb;
    if (stat(path, &sb) != 0 || !S_ISREG(sb.st_mode)) return -1;
    *mtime_ns = (long long)sb.st_mtim.tv_sec * 1000000000LL + sb.st_mtim.tv_nsec;
    *size = (long long)sb.st_size;
    return 0;
}

int lc_state_read_enabled(const char *path, int default_enabled) {
    char buf[1024];
    if (!path) {
        if (lc_state_resolve_path(buf, sizeof(buf)) != 0) return default_enabled;
        path = buf;
    }
    ime_settings *s = ime_settings_load(path, IME_SETTINGS_STATE);
    if (!s) return default_enabled;
    int v = ime_settings_get_bool(s, "global_enabled");
    ime_settings_free(s);
    return v < 0 ? default_enabled : v;
}

int lc_state_write_enabled(const char *path, int enabled) {
    char buf[1024];
    if (!path) {
        if (lc_state_resolve_path(buf, sizeof(buf)) != 0) return -1;
        path = buf;
    }
    ime_settings *s = ime_settings_load(path, IME_SETTINGS_STATE);
    if (!s) return -1;
    int rc = ime_settings_set_bool(s, "global_enabled", enabled ? 1 : 0);
    if (rc == IME_OK) rc = ime_settings_save(s, path);
    ime_settings_free(s);
    return rc == IME_OK ? 0 : -1;
}

int lc_state_sync(lc_config_state *st, const char *path, int *enabled) {
    if (!st || !enabled) return 0;
    char buf[1024];
    if (!path) {
        if (lc_state_resolve_path(buf, sizeof(buf)) != 0) return 0;
        path = buf;
    }
    long long mtime_ns = 0, size = 0;
    if (file_stamp(path, &mtime_ns, &size) != 0) return 0;
    if (st->loaded && st->mtime_ns == mtime_ns && st->size == size) return 0;
    st->mtime_ns = mtime_ns;
    st->size = size;
    st->loaded = 1;
    *enabled = lc_state_read_enabled(path, *enabled);
    return 1;
}

int lc_state_read_assist_enabled(const char *path, int default_enabled) {
    char buf[1024];
    if (!path) {
        if (lc_state_resolve_path(buf, sizeof(buf)) != 0) return default_enabled;
        path = buf;
    }
    ime_settings *s = ime_settings_load(path, IME_SETTINGS_STATE);
    if (!s) return default_enabled;
    int v = ime_settings_get_bool(s, "assist_enabled");
    ime_settings_free(s);
    return v < 0 ? default_enabled : v;
}

int lc_state_write_assist_enabled(const char *path, int enabled) {
    char buf[1024];
    if (!path) {
        if (lc_state_resolve_path(buf, sizeof(buf)) != 0) return -1;
        path = buf;
    }
    ime_settings *s = ime_settings_load(path, IME_SETTINGS_STATE);
    if (!s) return -1;
    int rc = ime_settings_set_bool(s, "assist_enabled", enabled ? 1 : 0);
    if (rc == IME_OK) rc = ime_settings_save(s, path);
    ime_settings_free(s);
    return rc == IME_OK ? 0 : -1;
}

int lc_state_sync_assist(lc_config_state *st, const char *path, int *assist_enabled) {
    if (!st || !assist_enabled) return 0;
    char buf[1024];
    if (!path) {
        if (lc_state_resolve_path(buf, sizeof(buf)) != 0) return 0;
        path = buf;
    }
    long long mtime_ns = 0, size = 0;
    if (file_stamp(path, &mtime_ns, &size) != 0) return 0;
    if (st->loaded && st->mtime_ns == mtime_ns && st->size == size) return 0;
    st->mtime_ns = mtime_ns;
    st->size = size;
    st->loaded = 1;
    *assist_enabled = lc_state_read_assist_enabled(path, *assist_enabled);
    return 1;
}

/* TEXTVN_ASSIST_DEBUG=1 — log lý do các gate trợ lý mở/đóng (chẩn đoán máy
 * người dùng; S2: KHÔNG bao giờ log nội dung câu/phím — chỉ cờ và số đếm). */
int lc_assist_debug_enabled(void) {
    static int cached = -1;
    if (cached < 0) {
        const char *v = getenv("TEXTVN_ASSIST_DEBUG");
        cached = (v && *v && strcmp(v, "0") != 0) ? 1 : 0;
    }
    return cached;
}

int lc_assist_is_active(int assist_enabled, int assist_mode) {
    return (assist_enabled != 0) && (assist_mode != LC_ASSIST_MODE_OFF);
}

int lc_assist_should_auto_fix(int assist_mode, int assist_auto_fix, int is_sentence_trigger) {
    /* R-5 · P4-0 §4.3 (đổi 0.2.75): Mode 2 = mode "autocorrect" (luôn mức an toàn), chỉ khi
     * trigger KẾT THÚC CÂU (không phải space/,). `assist_auto_fix` còn trong chữ ký cho tương thích
     * nhưng không còn quyết định gì (UI chỉ còn lựa chọn Chế độ). */
    (void)assist_auto_fix;
    return (assist_mode == LC_ASSIST_MODE_AUTOCORRECT) && (is_sentence_trigger != 0);
}

int lc_assist_should_display(int assist_mode, int is_sentence_trigger) {
    /* R2-129 (chủ repo 2026-10-26: "popup cần hiện nhanh nhất hoặc ẩn đi nhanh
     * nhất theo tình trạng câu đúng sai") — parity Windows: danh sách gợi ý
     * SỐNG, hiện ở MỌI điểm kiểm tra (ranh giới từ lẫn kết thúc câu) khi
     * mode != off; câu sạch thì adapter ẩn. Thay R-6/D11 cũ (chỉ kết thúc câu). */
    (void)is_sentence_trigger;
    return assist_mode != LC_ASSIST_MODE_OFF;
}

/* SF-5 (G22): luật idle do session quyết (ime_assist_idle_arms). */
int lc_assist_idle_arms_key(uint32_t vk, uint32_t ch, uint32_t mods, int vi_enabled) {
    return ime_assist_idle_arms(vk, ch, mods, vi_enabled ? 1 : 0) == 1;
}

/* Keysym X11 (IBus keyval == FcitxKeySym) → (vk canonical, ch) cho luật phím dùng chung. Chỉ các
 * phím luật trợ lý cần phân biệt; phím khác ⇒ (0, 0) (= không phải phím gõ). */
void lc_keysym_to_vk_ch(uint32_t keysym, uint32_t *vk, uint32_t *ch) {
    *vk = 0;
    *ch = 0;
    switch (keysym) {
    case 0xff1b: *vk = 0x1B; return;               /* Escape */
    case 0xff08: *vk = LC_VK_BACK; return;         /* BackSpace */
    case 0xff0d: case 0xff8d: *vk = LC_VK_RETURN; *ch = '\n'; return; /* Return, KP_Enter */
    case 0xff09: *vk = LC_VK_TAB; *ch = '\t'; return;
    default: break;
    }
    if (keysym >= 0x20 && keysym <= 0x7e) {        /* ASCII in được */
        *ch = keysym;
        *vk = (keysym >= 'a' && keysym <= 'z') ? keysym - 'a' + 'A' : keysym;
    } else if (keysym >= 0xa0 && keysym <= 0xff) { /* Latin-1 */
        *ch = keysym;
    } else if (keysym >= 0x01000100 && keysym <= 0x0110ffff) { /* keysym Unicode */
        *ch = keysym - 0x01000000;
    } else if (keysym >= 0xffb0 && keysym <= 0xffb9) {          /* KP_0..9 */
        *ch = '0' + (keysym - 0xffb0);
    } else if (keysym >= 0xffaa && keysym <= 0xffaf) {          /* KP * + , - . / */
        static const char kp[] = "*+,-./";
        *ch = (uint32_t)kp[keysym - 0xffaa];
    }
}

int lc_assist_live_key(uint32_t keysym, int ctrl, int alt, int super) {
    /* SF-5 (G22): luật R2-129 do session quyết (ime_assist_live_key); Linux chưa có UI gọi lại
     * (Ctrl+Shift+G) ⇒ RECALL coi như đóng rồi đi tiếp. */
    uint32_t vk = 0, ch = 0;
    lc_keysym_to_vk_ch(keysym, &vk, &ch);
    uint32_t mods = (ctrl ? IME_MOD_CTRL : 0u) | (alt ? IME_MOD_ALT : 0u) | (super ? IME_MOD_SUPER : 0u);
    int32_t r = ime_assist_live_key(vk, ch, mods);
    if (r == IME_ALIVE_CLOSE) return LC_LIVE_CLOSE;
    if (r >= IME_ALIVE_APPLY_1 && r < IME_ALIVE_APPLY_1 + 3) return LC_LIVE_APPLY_1 + (r - IME_ALIVE_APPLY_1);
    if (r == IME_ALIVE_KEEP) return LC_LIVE_KEEP;
    return LC_LIVE_DISMISS;
}

int lc_config_read_assist_mode(const char *path, int default_mode) {
    char buf[1024];
    if (!path) {
        if (lc_config_resolve_path(buf, sizeof(buf)) != 0) return default_mode;
        path = buf;
    }
    ime_settings *s = ime_settings_load(path, IME_SETTINGS_CONFIG);
    if (!s) return default_mode;
    char *mode = ime_settings_get_str(s, "assist.mode");
    int res = default_mode;
    if (mode) {
        if (strcmp(mode, "highlight") == 0) res = LC_ASSIST_MODE_HIGHLIGHT;
        else if (strcmp(mode, "autocorrect") == 0) res = LC_ASSIST_MODE_AUTOCORRECT;
        else if (strcmp(mode, "off") == 0) res = LC_ASSIST_MODE_OFF;
        ime_settings_string_free(mode);
    }
    ime_settings_free(s);
    return res;
}

int lc_config_read_assist_auto_fix(const char *path, int default_auto_fix) {
    char buf[1024];
    if (!path) {
        if (lc_config_resolve_path(buf, sizeof(buf)) != 0) return default_auto_fix;
        path = buf;
    }
    ime_settings *s = ime_settings_load(path, IME_SETTINGS_CONFIG);
    if (!s) return default_auto_fix;
    char *af = ime_settings_get_str(s, "assist.auto_fix");
    int res = default_auto_fix;
    if (af) {
        if (strcmp(af, "safe") == 0) res = LC_ASSIST_AUTO_FIX_SAFE;
        else if (strcmp(af, "off") == 0) res = LC_ASSIST_AUTO_FIX_OFF;
        ime_settings_string_free(af);
    }
    ime_settings_free(s);
    return res;
}

static size_t lc_strlcpy(char *dst, const char *src, size_t siz) {
    if (!dst || siz == 0) return 0;
    if (!src) {
        dst[0] = '\0';
        return 0;
    }
    size_t slen = strlen(src);
    size_t n = (slen < siz - 1) ? slen : siz - 1;
    memcpy(dst, src, n);
    dst[n] = '\0';
    return slen;
}

int lc_plan_sentence_auto_fix(const ime_instance *inst,
                              const char *sentence_utf8,
                              const ime_assist_result_v1 *result,
                              lc_sentence_fix_plan *out_plan) {
    return lc_plan_sentence_fix_ex(inst, sentence_utf8, result, 0, out_plan);
}

int lc_is_assist_hotkey(uint32_t keysym, int ctrl, int alt, int shift, int super) {
    if (keysym != 0x20 && keysym != 0xff80) return 0; /* space / KP_Space */
    if (shift || super || alt) return 0;
    return ctrl != 0;
}

int lc_is_transcode_hotkey(uint32_t keysym, int ctrl, int alt, int shift, int super) {
    if (keysym != 0xffc6u) return 0; /* XK_F9 */
    if (alt || super) return 0;      /* Alt/Super thuộc phím tắt app khác */
    return ctrl && shift;
}

/* Số byte của codeunit UTF-8 bắt đầu tại `p`; 0 nếu byte đầu không hợp lệ. */
static int utf8_char_len(const unsigned char *p) {
    unsigned char c = p[0];
    if (c < 0x80) return 1;
    if ((c & 0xE0) == 0xC0) return 2;
    if ((c & 0xF0) == 0xE0) return 3;
    if ((c & 0xF8) == 0xF0) return 4;
    return 0;
}

int lc_selection_slice(const char *text, unsigned cursor, unsigned anchor,
                       unsigned max_chars, lc_selection_info *out) {
    if (!text || !out) return 0;
    const size_t start = anchor < cursor ? anchor : cursor;
    const size_t end = anchor > cursor ? anchor : cursor;
    if (end <= start) return 0; /* không selection (anchor == cursor) */
    if (end - start > (size_t)max_chars) return 0; /* trần — không cắt cụt */

    /* Đi tới ranh giới byte của chữ thứ `start` và `end` — decode có kiểm
     * định (kill khi UTF-8 lỗi / tiếp-thiếu continuation / byte NUL giữa). */
    const unsigned char *p = (const unsigned char *)text;
    size_t idx = 0, chars = 0, start_byte = 0, end_byte = 0;
    while (p[idx] != 0) {
        if (chars == start) start_byte = idx;
        if (chars == end) {
            end_byte = idx;
            break;
        }
        const int n = utf8_char_len(p + idx);
        if (n == 0) return 0; /* UTF-8 lỗi ⇒ fail-safe */
        for (int b = 1; b < n; ++b) {
            if (p[idx + b] == 0 || (p[idx + b] & 0xC0) != 0x80) return 0;
        }
        idx += (size_t)n;
        chars++;
    }
    if (chars < end) return 0; /* cursor/anchor ngoài text ⇒ dữ liệu lệch */
    /* Selection kéo tới HẾT chuỗi: vòng lặp thoát ở byte NUL ngay khi `chars`
     * đạt `end` nên chưa kịp ghi `end_byte` ⇒ dùng tổng số byte (`idx`).
     * `end_byte == 0` chắc chắn là "chưa ghi" vì `end ≥ 1` luôn (end > start). */
    if (end_byte == 0) end_byte = idx;
    out->start_byte = start_byte;
    out->byte_len = end_byte - start_byte;
    out->char_len = end - start;
    out->del_offset = (long)start - (long)cursor;
    return 1;
}

int lc_strip_suffix(const char *tail, const char *suffix, char *out, size_t cap) {
    if (!tail || !suffix || !out || cap == 0) return 0;
    size_t tl = strlen(tail), sl = strlen(suffix);
    if (sl > tl || memcmp(tail + (tl - sl), suffix, sl) != 0) return 0;
    if (tl - sl + 1 > cap) return 0;
    memcpy(out, tail, tl - sl);
    out[tl - sl] = '\0';
    return 1;
}

int lc_fixed_sentence(const char *sentence, const char *original_tail,
                      const char *replacement, char *out, size_t cap) {
    if (!replacement) return 0;
    char head[LC_MAX_SENTENCE_FIX_CHARS * 2];
    if (!lc_strip_suffix(sentence, original_tail, head, sizeof(head))) return 0;
    size_t hl = strlen(head), rl = strlen(replacement);
    if (hl + rl + 1 > cap) return 0;
    memcpy(out, head, hl);
    memcpy(out + hl, replacement, rl);
    out[hl + rl] = '\0';
    return 1;
}

/* SF-4 (G22): cổng + nhãn chữ mờ do `textvn_session::ghost` quyết (C ABI ime_ghost_label). */
int lc_preview_label_gated(const char *ghost, uint32_t gates, char *out, size_t cap) {
    if (!ghost || !out || cap == 0) return 0;
    int32_t n = ime_ghost_label((const uint8_t *)ghost, strlen(ghost), gates, (uint8_t *)out,
                                cap - 1);
    if (n <= 0) return 0;
    out[n] = '\0';
    return 1;
}

int lc_preview_label(const char *ghost, char *out, size_t cap) {
    return lc_preview_label_gated(ghost, 0u, out, cap);
}

int lc_plan_sentence_fix_ex(const ime_instance *inst,
                            const char *sentence_utf8,
                            const ime_assist_result_v1 *result,
                            int explicit_fix,
                            lc_sentence_fix_plan *out_plan) {
    if (!out_plan || !sentence_utf8 || !result) return 0;
    memset(out_plan, 0, sizeof(*out_plan));
    if (result->abi_version != IME_ABI_VERSION || result->count == 0) return 0;

    ime_assist_plan_v1 ffi_plan;
    memset(&ffi_plan, 0, sizeof(ffi_plan));
    ffi_plan.abi_version = IME_ABI_VERSION;

    int32_t rc = ime_assist_plan_sentence_fix_ex(inst, sentence_utf8, result,
                                                 explicit_fix ? IME_ASSIST_PLAN_EXPLICIT : 0u,
                                                 &ffi_plan);
    if (rc != 1 || ffi_plan.fixed_count == 0) {
        return 0;
    }

    out_plan->fixed_count = ffi_plan.fixed_count;
    out_plan->delete_glyphs = ffi_plan.delete_glyphs;
    lc_strlcpy(out_plan->replacement, ffi_plan.replacement, sizeof(out_plan->replacement));
    lc_strlcpy(out_plan->original_tail, ffi_plan.original_tail, sizeof(out_plan->original_tail));
    return 1;
}

#define LC_CONFIG_MAX_BYTES (256 * 1024)

int lc_config_read_assist_app_disabled(const char *path, const char *app_id) {
    if (!app_id || !app_id[0]) return 0;
    char buf_path[1024];
    if (!path) {
        if (lc_config_resolve_path(buf_path, sizeof(buf_path)) != 0) return 0;
        path = buf_path;
    }
    long long mtime_ns = 0, size = 0;
    if (file_stamp(path, &mtime_ns, &size) != 0) return 0;
    if (size <= 0 || size > LC_CONFIG_MAX_BYTES) return 0;
    FILE *f = fopen(path, "rb");
    if (!f) return 0;
    char *data = (char *)malloc((size_t)size);
    if (!data) {
        fclose(f);
        return 0;
    }
    size_t got = fread(data, 1, (size_t)size, f);
    fclose(f);
    int res = ime_assist_app_disabled((const uint8_t *)data, got, app_id) == 1 ? 1 : 0;
    free(data);
    return res;
}

int lc_config_sync(ime_instance *inst, lc_config_state *st, const char *path) {
    if (!inst || !st) return 0;
    char buf_path[1024];
    if (!path) {
        if (lc_config_resolve_path(buf_path, sizeof(buf_path)) != 0) return 0;
        path = buf_path;
    }
    long long mtime_ns = 0, size = 0;
    if (file_stamp(path, &mtime_ns, &size) != 0) return 0;
    if (st->loaded && st->mtime_ns == mtime_ns && st->size == size) return 0;
    if (size <= 0 || size > LC_CONFIG_MAX_BYTES) return 0;

    FILE *f = fopen(path, "rb");
    if (!f) return 0;
    char *data = (char *)malloc((size_t)size);
    if (!data) {
        fclose(f);
        return 0;
    }
    size_t got = fread(data, 1, (size_t)size, f);
    fclose(f);

    /* Config sai schema → engine giữ config cũ (P0-3 §1.3); vẫn ghi nhận mtime để
     * không đọc lại file hỏng ở mỗi phím. */
    if (ime_reload_config(inst, (const uint8_t *)data, got) == IME_OK) {
        ime_settings *s = ime_settings_load(path, IME_SETTINGS_CONFIG);
        if (s) {
            st->allow_macro_when_vi_off = ime_settings_get_bool(s, "allow_macro_when_vi_off") == 1;
            int sug_en = ime_settings_get_bool(s, "suggest.enabled") == 1;
            /* Chỉ `suggest.enabled`: engine dự đoán Mode EN theo khoá này (`tab_and_space`
             * một mình không bật gì — composition vô ích). */
            st->suggest_enabled = sug_en ? 1 : 0;
            st->math_enabled = ime_settings_get_bool(s, "math.enabled") == 1 ? 1 : 0;
            /* E106: thời gian dừng gõ của trợ lý (trước đây bộ gõ cứng 1 s, bỏ qua cài đặt). */
            int64_t idle = ime_settings_get_u32(s, "assist.display.idle_ms");
            st->assist_idle_ms = idle >= 0 ? (uint32_t)idle : 0u;
            char *mode = ime_settings_get_str(s, "assist.mode");
            if (mode) {
                if (strcmp(mode, "highlight") == 0) {
                    st->assist_mode = LC_ASSIST_MODE_HIGHLIGHT;
                } else if (strcmp(mode, "autocorrect") == 0) {
                    st->assist_mode = LC_ASSIST_MODE_AUTOCORRECT;
                } else {
                    st->assist_mode = LC_ASSIST_MODE_OFF;
                }
                ime_settings_string_free(mode);
            } else {
                /* Vong 26/28: config có nhưng thiếu assist.mode -> HIGHLIGHT
                 * (mặc định sản phẩm; trước đây là OFF — fresh-install lệch). */
                st->assist_mode = LC_ASSIST_MODE_HIGHLIGHT;
            }
            char *af = ime_settings_get_str(s, "assist.auto_fix");
            if (af) {
                if (strcmp(af, "safe") == 0) {
                    st->assist_auto_fix = LC_ASSIST_AUTO_FIX_SAFE;
                } else {
                    st->assist_auto_fix = LC_ASSIST_AUTO_FIX_OFF;
                }
                ime_settings_string_free(af);
            } else {
                st->assist_auto_fix = LC_ASSIST_AUTO_FIX_OFF;
            }
            /* D16 (Fassist-20): L6 bị lọc ở adapter khi IME đã tự viết hoa.
             * Khoá GỐC của config.v1.json (P0-3 §1.1), mặc định schema = true
             * (`ime_settings_get_bool` đã trả mặc định khi khoá thiếu). */
            int auto_caps = ime_settings_get_bool(s, "auto_capitalize");
            st->auto_capitalize = (auto_caps < 0)
                                      ? LC_ASSIST_DEFAULT_AUTO_CAPITALIZE
                                      : (auto_caps != 0 ? 1 : 0);
            ime_settings_free(s);
        }
    }
    free(data);
    st->mtime_ns = mtime_ns;
    st->size = size;
    st->loaded = 1;
    return 1;
}

/* ---- Bảng cài đặt ---- */

static int is_executable(const char *path) {
    struct stat sb;
    return stat(path, &sb) == 0 && S_ISREG(sb.st_mode) && access(path, X_OK) == 0;
}

static int try_candidate(char *out, size_t max_len, const char *dir, const char *rel) {
    if (!dir || !dir[0]) return -1;
    int n = snprintf(out, max_len, "%s/%s", dir, rel);
    if (n <= 0 || (size_t)n >= max_len) return -1;
    return is_executable(out) ? 0 : -1;
}

int lc_find_settings_binary(char *out, size_t max_len, const char *self_dir) {
    if (!out || max_len == 0) return -1;
    if (try_candidate(out, max_len, self_dir, "textvn-settings") == 0) return 0;
    if (try_candidate(out, max_len, self_dir, "../bin/textvn-settings") == 0) return 0;
    if (try_candidate(out, max_len, self_dir, "../../bin/textvn-settings") == 0) return 0;
    if (try_candidate(out, max_len, self_dir, "../../../bin/textvn-settings") == 0) return 0;

    const char *path = getenv("PATH");
    if (path) {
        char dir[1024];
        const char *p = path;
        while (*p) {
            const char *colon = strchr(p, ':');
            size_t len = colon ? (size_t)(colon - p) : strlen(p);
            /* Chỉ nhận thư mục tuyệt đối: "" hay "." trong PATH là thư mục hiện hành. */
            if (len > 0 && len < sizeof(dir) && p[0] == '/') {
                memcpy(dir, p, len);
                dir[len] = '\0';
                if (try_candidate(out, max_len, dir, "textvn-settings") == 0) return 0;
            }
            if (!colon) break;
            p = colon + 1;
        }
    }
    const char *home = getenv("HOME");
    if (home && home[0] == '/') {
        if (try_candidate(out, max_len, home, ".local/bin/textvn-settings") == 0) return 0;
    }
    return -1;
}

uint32_t lc_assist_idle_ms(const lc_config_state *st) {
    if (!st || !st->loaded || st->assist_idle_ms == 0) return LC_ASSIST_IDLE_MS;
    return st->assist_idle_ms;
}

/* ---- SF-SO pha 2c: shadow ENGINE (session có engine) vs mã cũ ---- */

uint32_t lc_modifier_vk(lc_modifier which) {
    return which == LC_MOD_NONE ? 0u : shadow_vk(which, 0, 0);
}

static uint64_t esh_now_ms(const lc_engine_shadow *s) {
    if (s->now_override_ms) return s->now_override_ms;
    return (uint64_t)(monotonic_us() / 1000);
}

/* Lệnh session của một sự kiện, gom theo trường cần so. */
typedef struct esh_result {
    int      decided; /* có EAT_KEY/FORWARD_KEY */
    int      eaten;
    uint32_t del;
    char     commit[LC_ESH_LOG_MAX];
    size_t   commit_len;
    int      overflow;
} esh_result;

/* Một sự kiện vào session; áp lệnh vào gương preedit/chế độ. Trả 0; -1 khi lỗi ABI (shadow tự
 * tắt — không bao giờ ảnh hưởng mã cũ). */
static int esh_event(lc_engine_shadow *s, uint32_t kind, uint32_t vk, uint32_t ch, uint32_t mods,
                     uint32_t arg, const char *text, size_t text_len, esh_result *r) {
    ime_session_event_v1 ev;
    memset(&ev, 0, sizeof(ev));
    ev.abi_version = IME_SESSION_ABI_VERSION;
    ev.kind = kind;
    ev.vk = vk;
    ev.ch = ch;
    ev.mods = mods;
    ev.arg = arg;
    ev.now_ms = esh_now_ms(s);
    ev.text = (const uint8_t *)text;
    ev.text_len = text_len;
    ime_session_out_v1 out;
    memset(&out, 0, sizeof(out));
    out.abi_version = IME_SESSION_ABI_VERSION;
    if (ime_session_event(s->session, &ev, &out) != IME_OK) {
        fprintf(shadow_log(), "textvn: SF-SO shadow off (session ABI error)\n");
        lc_engine_shadow_free(s);
        return -1;
    }
    for (uint32_t i = 0; i < out.count && i < IME_SESSION_MAX_CMDS; i++) {
        const ime_session_cmd_v1 *c = &out.cmds[i];
        size_t tl = c->text_len;
        if ((size_t)c->text_off + tl > IME_SESSION_ARENA) tl = 0;
        const char *t = (const char *)out.arena + (tl ? c->text_off : 0u);
        switch (c->kind) {
        case IME_SCMD_SET_PREEDIT:
            if (tl > sizeof(s->preedit) - 1) tl = sizeof(s->preedit) - 1;
            memcpy(s->preedit, t, tl);
            s->preedit_len = tl;
            break;
        case IME_SCMD_COMMIT:
            /* Linux: commit luôn đóng preedit (`commit_text` của adapter). */
            s->preedit_len = 0;
            if (r) {
                if (r->commit_len + tl <= sizeof(r->commit)) {
                    memcpy(r->commit + r->commit_len, t, tl);
                    r->commit_len += tl;
                } else {
                    r->overflow = 1;
                }
            }
            break;
        case IME_SCMD_DELETE_BEFORE:
            if (r) r->del += c->arg0;
            break;
        case IME_SCMD_FORWARD_KEY:
        case IME_SCMD_EAT_KEY:
            if (r) {
                r->decided = 1;
                r->eaten = c->kind == IME_SCMD_EAT_KEY;
            }
            break;
        case IME_SCMD_MODE_INDICATOR:
            s->vi_on = c->arg0 != 0;
            break;
        default:
            break;
        }
    }
    return 0;
}

static char *esh_read_config(size_t *len) {
    char path[1024];
    *len = 0;
    if (lc_config_resolve_path(path, sizeof(path)) != 0) return NULL;
    FILE *f = fopen(path, "rb");
    if (!f) return NULL;
    char *buf = (char *)malloc(LC_CONFIG_MAX_BYTES);
    if (buf) *len = fread(buf, 1, LC_CONFIG_MAX_BYTES, f);
    fclose(f);
    return buf;
}

int lc_engine_shadow_init_force(lc_engine_shadow *s, const char *config_json, size_t len) {
    if (!s) return -1;
    if (s->session) return 0;
    memset(s, 0, sizeof(*s));
    s->vi_on = -1;
    s->field = -1;
    ime_session_config_v1 cfg;
    memset(&cfg, 0, sizeof(cfg));
    cfg.abi_version = IME_SESSION_ABI_VERSION;
    cfg.caps = IME_SCAP_PREEDIT | IME_SCAP_SURROUNDING_TEXT | IME_SCAP_DELETE_SURROUNDING |
               IME_SCAP_KEY_UP_EVENTS | IME_SCAP_FORWARD_KEY | IME_SCAP_ENGINE |
               IME_SCAP_POLICY_LINUX;
    cfg.config_json = (const uint8_t *)config_json;
    cfg.config_len = config_json ? len : 0;
    ime_session *ss = NULL;
    int32_t rc = ime_session_new(&cfg, &ss);
    /* Config sai vẫn tạo session với mặc định (IME_ERR_CONFIG) — như ime_instance_new. */
    if ((rc != IME_OK && rc != IME_ERR_CONFIG) || !ss) return -1;
    s->session = ss;
    return 0;
}

void lc_engine_shadow_init(lc_engine_shadow *s) {
    if (!s) return;
    memset(s, 0, sizeof(*s));
    const char *v = getenv("TEXTVN_SESSION_SHADOW");
    if (!v || strcmp(v, "1") != 0) return;
    size_t len = 0;
    char *json = esh_read_config(&len);
    if (lc_engine_shadow_init_force(s, json, len) == 0) {
        fprintf(shadow_log(), "textvn: SF-SO shadow on (session engine)\n");
    }
    free(json);
}

void lc_engine_shadow_free(lc_engine_shadow *s) {
    if (!s || !s->session) return;
    ime_session *ss = s->session;
    s->session = NULL;
    fprintf(shadow_log(), "textvn: SF-SO shadow summary keys=%u mismatches=%u resyncs=%u\n",
            (unsigned)s->keys, (unsigned)s->mismatches, (unsigned)s->resyncs);
    ime_session_free(ss);
}

static void esh_ipc_vi(lc_engine_shadow *s, int on) {
    const char *json = on ? "{\"type\":\"ToggleViEn\",\"app_id\":\"*\",\"enabled\":true}"
                          : "{\"type\":\"ToggleViEn\",\"app_id\":\"*\",\"enabled\":false}";
    if (esh_event(s, IME_SEV_IPC, 0, 0, 0, 0, json, strlen(json), NULL) == 0) s->vi_on = on;
}

void lc_engine_shadow_begin(lc_engine_shadow *s, int vi_on, int secure, int terminal,
                            const lc_config_state *cfg) {
    if (!s || !s->session) return;
    s->cfg = cfg;
    s->legacy_del = 0;
    s->legacy_commit_len = 0;
    s->legacy_overflow = 0;
    int field = (secure ? 1 : 0) | (terminal ? 2 : 0);
    if (field != s->field) {
        uint32_t m = (secure ? IME_SFOCUS_SECURE : 0u) | (terminal ? IME_SFOCUS_TERMINAL : 0u);
        uint32_t role = terminal ? IME_FIELD_TERMINAL : IME_FIELD_BODY;
        if (esh_event(s, IME_SEV_FOCUS_IN, 0, IME_CAP_PREEDIT | IME_CAP_SELECTION, m, role, NULL,
                      0, NULL) != 0) {
            return;
        }
        s->field = field;
    }
    if ((vi_on ? 1 : 0) != s->vi_on) esh_ipc_vi(s, vi_on ? 1 : 0);
}

void lc_engine_shadow_legacy_sent(lc_engine_shadow *s, uint32_t del, const char *utf8, size_t len) {
    if (!s || !s->session) return;
    s->legacy_del += del;
    if (!utf8 || len == 0) return;
    if (s->legacy_commit_len + len <= sizeof(s->legacy_commit)) {
        memcpy(s->legacy_commit + s->legacy_commit_len, utf8, len);
        s->legacy_commit_len += len;
    } else {
        s->legacy_overflow = 1;
    }
}

/* Config mã cũ vừa nạp lại (cùng tệp) ⇒ nạp vào session. */
static void esh_sync_config(lc_engine_shadow *s) {
    const lc_config_state *st = s->cfg;
    if (!st || !st->loaded) return;
    if (st->mtime_ns == s->cfg_mtime_ns && st->size == s->cfg_size) return;
    s->cfg_mtime_ns = st->mtime_ns;
    s->cfg_size = st->size;
    size_t len = 0;
    char *json = esh_read_config(&len);
    if (json) (void)ime_session_reload_config(s->session, (const uint8_t *)json, len);
    free(json);
}

void lc_engine_shadow_resync(lc_engine_shadow *s) {
    if (!s || !s->session) return;
    s->resyncs++;
    (void)esh_event(s, IME_SEV_RESET, 0, 0, 0, IME_SRESET_FOCUS, NULL, 0, NULL);
}

void lc_engine_shadow_reset(lc_engine_shadow *s, int focus_out) {
    if (!s || !s->session) return;
    if (focus_out) {
        (void)esh_event(s, IME_SEV_FOCUS_OUT, 0, 0, 0, 0, NULL, 0, NULL);
    } else {
        (void)esh_event(s, IME_SEV_RESET, 0, 0, 0, IME_SRESET_TOOLKIT, NULL, 0, NULL);
    }
}

void lc_engine_shadow_end(lc_engine_shadow *s, const lc_esh_key *key, lc_esh_route route,
                          int eaten, const uint32_t *comp, size_t comp_len, int vi_on) {
    if (!s || !s->session || !key) return;
    if (route == LC_ESH_SKIP) return;
    if (route == LC_ESH_RESYNC) {
        lc_engine_shadow_resync(s);
        return;
    }
    esh_sync_config(s);
    esh_result r;
    memset(&r, 0, sizeof(r));
    if (esh_event(s, key->down ? IME_SEV_KEYDOWN : IME_SEV_KEYUP, key->vk, key->ch, key->mods, 0,
                  NULL, 0, &r) != 0) {
        return;
    }
    if (route == LC_ESH_FEED_RESYNC) {
        lc_engine_shadow_resync(s);
        return;
    }
    s->keys++;
    if (s->keys == 1) fprintf(shadow_log(), "textvn: SF-SO shadow comparing keys\n");
    char comp8[LC_COMP_MAX * 4 + 1];
    size_t comp8_len = 0;
    if (comp && comp_len > 0) {
        comp8_len = lc_utf32_to_utf8(comp, comp_len > LC_COMP_MAX ? LC_COMP_MAX : comp_len, comp8,
                                     sizeof(comp8));
    }
    /* G8: chỉ tên trường, không chữ. */
    char fields[96];
    fields[0] = '\0';
    if (key->down && (!r.decided || (r.eaten != 0) != (eaten != 0))) strcat(fields, ",eaten");
    if (r.del != s->legacy_del) strcat(fields, ",delete");
    if (r.overflow || s->legacy_overflow || r.commit_len != s->legacy_commit_len ||
        memcmp(r.commit, s->legacy_commit, r.commit_len) != 0) {
        strcat(fields, ",commit");
    }
    if (s->preedit_len != comp8_len || memcmp(s->preedit, comp8, comp8_len) != 0) {
        strcat(fields, ",preedit");
    }
    if (s->vi_on != (vi_on ? 1 : 0)) strcat(fields, ",mode");
    if (fields[0] == '\0') return;
    s->mismatches++;
    fprintf(shadow_log(), "textvn: SF-SO shadow mismatch %s fields=%s (keys %u, total %u)\n",
            key->down ? "keydown" : "keyup", fields + 1, (unsigned)s->keys,
            (unsigned)s->mismatches);
    /* Đưa session về cùng điểm với mã cũ để một lệch không kéo theo cả chuỗi. */
    lc_engine_shadow_resync(s);
}
