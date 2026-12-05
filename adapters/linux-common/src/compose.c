/* lc_compose — phần còn lại sau SF-23a-2 (dọn mã gõ legacy C sang textvn-session Rust):
 * nạp config.json/state.json, cắt selection từ surrounding text, hotkey chuyển mã,
 * nhãn chữ mờ (gated), phím danh sách gợi ý đang sống, phân loại phím (test keymap)
 * và tìm binary bảng cài đặt. Logic preedit/compose/shadow/modifier-toggle cũ đã xoá —
 * luồng gõ do `textvn_session` (Rust) quyết qua lc_drive.h.
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

#define _POSIX_C_SOURCE 200809L

#include "lc_compose.h"
#include "linux_common.h" /* lc_log (E146) */
#include "textvn_settings.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

/* ---- Phân loại phím (test keymap của IBus/Fcitx5 kiểm trực tiếp) ---- */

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

/* ---- config.json / state.json ---- */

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

/* Dấu của tệp: mtime + kích thước + inode + ctime (E146). 0 nếu là file thường. */
typedef struct lc_file_stamp {
    long long mtime_ns, size, ino, ctime_ns;
} lc_file_stamp;

static int file_stamp(const char *path, lc_file_stamp *fs) {
    struct stat sb;
    if (stat(path, &sb) != 0 || !S_ISREG(sb.st_mode)) return -1;
    fs->mtime_ns = (long long)sb.st_mtim.tv_sec * 1000000000LL + sb.st_mtim.tv_nsec;
    fs->size = (long long)sb.st_size;
    fs->ino = (long long)sb.st_ino;
    fs->ctime_ns = (long long)sb.st_ctim.tv_sec * 1000000000LL + sb.st_ctim.tv_nsec;
    return 0;
}

/* E146: tệp chưa đổi so với lần nạp trước (so đủ 4 thành phần). */
static int stamp_same(const lc_config_state *st, const lc_file_stamp *fs) {
    return st->loaded && st->mtime_ns == fs->mtime_ns && st->size == fs->size && st->ino == fs->ino &&
           st->ctime_ns == fs->ctime_ns;
}

static void stamp_store(lc_config_state *st, const lc_file_stamp *fs) {
    st->mtime_ns = fs->mtime_ns;
    st->size = fs->size;
    st->ino = fs->ino;
    st->ctime_ns = fs->ctime_ns;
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
    lc_file_stamp fs;
    if (file_stamp(path, &fs) != 0) return 0;
    if (stamp_same(st, &fs)) return 0;
    stamp_store(st, &fs);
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
    lc_file_stamp fs;
    if (file_stamp(path, &fs) != 0) return 0;
    if (stamp_same(st, &fs)) return 0;
    stamp_store(st, &fs);
    st->loaded = 1;
    *assist_enabled = lc_state_read_assist_enabled(path, *assist_enabled);
    return 1;
}

/* R2-129: phím khi danh sách gợi ý SỐNG đang hiện (parity Windows `PopupKind::Live`) —
 * SF-5 (G22): luật do session quyết (ime_assist_live_key); Linux chưa có UI gọi lại
 * (Ctrl+Shift+G) ⇒ RECALL coi như đóng rồi đi tiếp. */
int lc_assist_live_key(uint32_t keysym, int ctrl, int alt, int super) {
    uint32_t vk = 0, ch = 0;
    /* SF-12 (G22): cùng ánh xạ phím với đường gõ (`textvn_session::xkb`). */
    (void)ime_keysym_to_vk_ch(keysym, 0, &vk, &ch);
    uint32_t mods = (ctrl ? IME_MOD_CTRL : 0u) | (alt ? IME_MOD_ALT : 0u) | (super ? IME_MOD_SUPER : 0u);
    int32_t r = ime_assist_live_key(vk, ch, mods);
    if (r == IME_ALIVE_CLOSE) return LC_LIVE_CLOSE;
    if (r >= IME_ALIVE_APPLY_1 && r < IME_ALIVE_APPLY_1 + 3) return LC_LIVE_APPLY_1 + (r - IME_ALIVE_APPLY_1);
    if (r == IME_ALIVE_KEEP) return LC_LIVE_KEEP;
    return LC_LIVE_DISMISS;
}

/* OP-007 (P5 §7.4) · R2-139: phím tắt Ctrl+Shift+F9 — chuyển mã vùng bôi đen
 * (như Windows `assist::is_transcode_chord`, macOS `isTranscodeChord`). Chỉ
 * Ctrl+Shift, KHÔNG Alt/Super; keysym XK_F9 = 0xffc6. Hàm thuần. */
int lc_is_transcode_hotkey(uint32_t keysym, int ctrl, int alt, int shift, int super) {
    if (keysym != 0xffc6u) return 0; /* XK_F9 */
    if (alt || super) return 0;      /* Alt/Super thuộc phím tắt app khác */
    return ctrl && shift;
}

int lc_is_selection_check_hotkey(uint32_t keysym, int ctrl, int alt, int shift, int super) {
    if (keysym != 0xffc4u) return 0; /* XK_F7 */
    if (alt || super) return 0;
    return ctrl && shift;
}

/* ---- Selection từ surrounding text (OP-007 / R2-139) ---- */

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

/* SEL-5b: áp qua MỘT nguồn `ime_document_report_apply_checked` (SEL-5 — D12 so `current` với bản đã kiểm,
 * trả số lỗi thực áp cho Dream RSI `sel_fixes`). `current` = đúng đoạn chữ vừa kiểm (đọc lại trước khi ghi là
 * việc của adapter — Fcitx5 recheck surrounding; xem lc_compose.h). */
static int apply_document_report_alloc(const ime_document_report *rpt, const char *current,
                                       size_t current_len, int safe_only, char **out_buf,
                                       size_t *out_len, uint64_t *out_fixes) {
    size_t need = 0;
    uint64_t fixes = 0;
    int32_t rc = ime_document_report_apply_checked(rpt, (const uint8_t *)current, current_len, NULL,
                                                   0, safe_only, NULL, 0, &need, &fixes);
    if (rc != IME_ERR_BUFFER || need >= SIZE_MAX) return 0;
    char *buf = (char *)malloc(need + 1u);
    if (!buf) return 0;
    size_t written = 0;
    rc = ime_document_report_apply_checked(rpt, (const uint8_t *)current, current_len, NULL, 0,
                                           safe_only, (uint8_t *)buf, need, &written, &fixes);
    if (rc != IME_OK || written > need) {
        free(buf);
        return 0;
    }
    buf[written] = '\0';
    *out_buf = buf;
    *out_len = written;
    if (out_fixes) *out_fixes = fixes;
    return 1;
}

int lc_document_fix_selection(const ime_instance *inst, const char *text, size_t len,
                              int auto_capitalize, char **out_utf8, size_t *out_len) {
    return lc_document_fix_selection_counted(inst, text, len, auto_capitalize, out_utf8, out_len,
                                             NULL);
}

int lc_document_fix_selection_counted(const ime_instance *inst, const char *text, size_t len,
                                      int auto_capitalize, char **out_utf8, size_t *out_len,
                                      uint64_t *out_fixes) {
    if (out_utf8) *out_utf8 = NULL;
    if (out_len) *out_len = 0;
    if (out_fixes) *out_fixes = 0;
    if (!text || len == 0 || !out_utf8 || !out_len) return 0;

    ime_document_policy_v1 pol;
    memset(&pol, 0, sizeof(pol));
    pol.abi_version = IME_DOCUMENT_ABI_VERSION;
    pol.flags = IME_DOC_FLAG_FRAGMENT_START | IME_DOC_FLAG_INCLUDE_SUGGESTIONS |
                (auto_capitalize ? IME_DOC_FLAG_AUTO_CAPITALIZE : 0u);
    pol.max_chars = (uint32_t)IME_DOCUMENT_MAX_CHARS;

    ime_document_report *rpt = NULL;
    if (ime_document_check_v1((const uint8_t *)text, len, &pol, NULL, inst, &rpt) != IME_OK || !rpt) {
        return 0;
    }

    uint32_t status = IME_DOC_STATUS_TOO_LONG;
    uint32_t edit_count = 0;
    if (ime_document_report_summary(rpt, &status, NULL, &edit_count) != IME_OK ||
        status != IME_DOC_STATUS_OK || edit_count == 0) {
        ime_document_report_free(rpt);
        return 0;
    }

    char *buf = NULL;
    size_t written = 0;
    uint64_t fixes = 0;
    if (apply_document_report_alloc(rpt, text, len, 1, &buf, &written, &fixes)) {
        if (written != len || memcmp(buf, text, len) != 0) {
            ime_document_report_free(rpt);
            *out_utf8 = buf;
            *out_len = written;
            if (out_fixes) *out_fixes = fixes;
            return 1;
        }
        free(buf);
        buf = NULL;
        written = 0;
    }

    /* D7 + G22: đường áp thẳng không có bảng xem trước CHỈ áp mục auto_fixable. */
    ime_document_report_free(rpt);
    return 0;
}

/* ---- Nhãn chữ mờ (dự đoán) ---- */

/* SF-4 (G22): cổng + nhãn chữ mờ do `textvn_session::ghost` quyết (C ABI ime_ghost_label). */
int lc_preview_label_gated(const char *ghost, uint32_t gates, char *out, size_t cap) {
    if (!ghost || !out || cap == 0) return 0;
    int32_t n = ime_ghost_label((const uint8_t *)ghost, strlen(ghost), gates, (uint8_t *)out,
                                cap - 1);
    if (n <= 0) return 0;
    out[n] = '\0';
    return 1;
}

/* ---- Nạp lại config vào engine khi file đổi ---- */

#define LC_CONFIG_MAX_BYTES (256 * 1024)

int lc_config_sync(ime_instance *inst, lc_config_state *st, const char *path) {
    if (!inst || !st) return 0;
    char buf_path[1024];
    if (!path) {
        if (lc_config_resolve_path(buf_path, sizeof(buf_path)) != 0) return 0;
        path = buf_path;
    }
    lc_file_stamp fs;
    if (file_stamp(path, &fs) != 0) return 0;
    if (stamp_same(st, &fs)) return 0;
    const long long size = fs.size;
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
    const int32_t reload_rc = ime_reload_config(inst, (const uint8_t *)data, got);
    /* E146: một dòng mỗi lần nạp lại (chỉ số liệu tệp, G8) — e2e in nhật ký này khi đỏ để biết bộ gõ có
     * thấy lần ghi cấu hình hay không. */
    lc_log(LC_LOG_INFO, "config", "nap lai config.json: size=%lld ino=%lld mtime_ns=%lld rc=%d", fs.size, fs.ino,
           fs.mtime_ns, (int)reload_rc);
    if (reload_rc == IME_OK) {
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
    stamp_store(st, &fs);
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

/* LC_VK_* của phím modifier (Ctrl/Shift/Alt-Super-Lock); 0 = phím thường. */
uint32_t lc_modifier_vk(lc_modifier which) {
    switch (which) {
    case LC_MOD_KEY_CTRL: return LC_VK_CONTROL;
    case LC_MOD_KEY_SHIFT: return LC_VK_SHIFT;
    case LC_MOD_KEY_OTHER_MODIFIER: return LC_VK_MENU; /* Alt/Super/Lock */
    default: return 0u;
    }
}
