/* lc_compose.h — tiện ích dùng chung cho IBus / Fcitx5 / bảng cài đặt Linux:
 * nạp config.json/state.json, cắt selection, hotkey chuyển mã, nhãn chữ mờ
 * (gated), phím danh sách gợi ý, phân loại phím (test keymap), tìm binary cài đặt.
 *
 * SF-23a-2: mô hình preedit/compose/modifier-toggle/shadow C cũ đã xoá — luồng gõ
 * do `textvn_session` (Rust) quyết qua lc_drive.h (G22 một nguồn sự thật).
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

#ifndef TEXTVN_LC_COMPOSE_H
#define TEXTVN_LC_COMPOSE_H

#include <stddef.h>
#include <stdint.h>

#include "textvn_ffi.h"

#ifdef __cplusplus
extern "C" {
#endif

/* Win VK canonical (P0-2 §1) — adapter Linux map keysym về đây. */
#define LC_VK_BACK   0x08u
#define LC_VK_TAB    0x09u
#define LC_VK_RETURN 0x0Du
#define LC_VK_ESCAPE 0x1Bu
#define LC_VK_SPACE  0x20u
#define LC_VK_SHIFT   0x10u
#define LC_VK_CONTROL 0x11u
#define LC_VK_MENU    0x12u

/* R2-166: keycode thật của phím Left khi bộ gõ gửi lại phím (Math `cursor_left`).
 * IBus dùng mã evdev (`KEY_LEFT` = 105); Fcitx5 `Key::code()` dùng mã XKB = evdev + 8. */
#define LC_EVDEV_KEY_LEFT 105u
#define LC_XKB_KEY_LEFT   (LC_EVDEV_KEY_LEFT + 8u)

/* R2-171 (fcitx5-lotus#597): GtkTextView reset input context NGAY khi chèn dòng mới (cùng
 * phím Enter, vài ms). Reset tới trong cửa sổ này sau Enter — không phím nào, không đổi
 * focus xen giữa — là reset đó ⇒ adapter gọi `ime_reset_with_tail(LC_LINE_START_TAIL)` để chữ
 * đầu dòng mới vẫn tự viết hoa. Click chuột sau Enter luôn tới muộn hơn ⇒ reset thường. */
#define LC_RESET_AFTER_ENTER_US 250000
/* Tail "con trỏ ở đầu dòng" cho `ime_reset_with_tail` (1 byte, ký tự xuống dòng). */
#define LC_LINE_START_TAIL "\n"

typedef enum lc_key_kind {
    LC_KEY_CHAR = 0,  /* sinh ký tự in được (gồm Space) */
    LC_KEY_BACKSPACE,
    LC_KEY_ESCAPE,
    LC_KEY_ENTER,
    LC_KEY_TAB,
    LC_KEY_CTRL_SPACE,
    LC_KEY_OTHER      /* mũi tên, Delete, Home/End, F-key… */
} lc_key_kind;

typedef struct lc_key {
    lc_key_kind kind;
    uint32_t    ch;   /* chỉ có nghĩa khi kind == LC_KEY_CHAR */
} lc_key;

/* `ch` = ký tự Unicode của keysym (0 nếu không sinh ký tự). Ký tự điều khiển được
 * quy về phím tương ứng; phím không sinh ký tự không bao giờ bị coi là chữ.
 * (Test keymap của IBus/Fcitx5 kiểm trực tiếp hàm này.) */
lc_key lc_key_classify(uint32_t vk, uint32_t ch);

typedef enum lc_modifier {
    LC_MOD_NONE = 0,
    LC_MOD_KEY_CTRL,
    LC_MOD_KEY_SHIFT,
    LC_MOD_KEY_OTHER_MODIFIER   /* Alt/Super/CapsLock… tự đứng một mình */
} lc_modifier;

/* LC_VK_* của phím modifier (Ctrl/Shift/Alt-Super-Lock); 0 = phím thường. */
uint32_t lc_modifier_vk(lc_modifier which);

/* ---- Trợ lý ngữ pháp (AS-060 / P4-0 §7) ---- */
typedef enum lc_assist_mode {
    LC_ASSIST_MODE_OFF = 0,
    LC_ASSIST_MODE_HIGHLIGHT = 1,   /* Mode 1: gợi ý / candidate */
    LC_ASSIST_MODE_AUTOCORRECT = 2  /* Mode 2: tự sửa câu (auto-fix) */
} lc_assist_mode;

typedef enum lc_assist_auto_fix {
    LC_ASSIST_AUTO_FIX_OFF = 0,
    LC_ASSIST_AUTO_FIX_SAFE = 1
} lc_assist_auto_fix;

/* D16 (Fassist-20): mặc định `config.auto_capitalize` — khớp
 * `Config::default().auto_capitalize` (crate `config`, P0-3 §1.1) và
 * `settings_model.c` (`get_bool(s, "auto_capitalize", 1)`). */
#define LC_ASSIST_DEFAULT_AUTO_CAPITALIZE 1

/* ---- config.json / state.json (do textvn-settings ghi — cùng định dạng tray Windows) ---- */
typedef struct lc_config_state {
    long long mtime_ns;
    long long size;
    /* E146: inode + ctime của tệp đã nạp. Trình ghi nguyên tử (tệp tạm + rename: g_file_set_contents,
     * ime_settings_save) luôn tạo inode MỚI ⇒ hai lần ghi trùng mtime (đồng hồ thô) + trùng kích thước vẫn
     * bị phát hiện. */
    long long ino;
    long long ctime_ns;
    int       loaded;
    /* config.allow_macro_when_vi_off của lần nạp hợp lệ gần nhất (adapter cần biết để
     * vẫn đưa phím qua engine khi tắt tiếng Việt). */
    int       allow_macro_when_vi_off;
    /* config.suggest.enabled (hoặc trigger == "tab_and_space"): khi bật, Mode EN vẫn
     * đưa phím qua engine (passthrough) để dự đoán/hoàn tất từ và cụm tiếng Anh. */
    int       suggest_enabled;
    /* P11/E62: config.math.enabled — khi bật, Mode EN và mọi app/terminal đều đi qua engine. */
    int       math_enabled;
    /* Trợ lý ngữ pháp (AS-060 / P4-6) */
    int       assist_mode;     /* LC_ASSIST_MODE_* (0=off, 1=highlight, 2=autocorrect) */
    int       assist_auto_fix; /* LC_ASSIST_AUTO_FIX_* (0=off, 1=safe) */
    /* D16 (Fassist-20): `config.auto_capitalize` của lần nạp **hợp lệ** gần
     * nhất. Bật ⇒ bỏ lỗi L6 ở tầng adapter (IME đã tự viết hoa ⇒ trùng chức
     * năng). Đọc trong `lc_config_sync` — cùng đường với `assist_mode`/
     * `assist_auto_fix`, không mở đường config mới. */
    int       auto_capitalize;
    /* E106: `assist.display.idle_ms` của lần nạp hợp lệ gần nhất (0 = chưa nạp). */
    uint32_t  assist_idle_ms;
} lc_config_state;

/* R2-129: phím khi danh sách gợi ý SỐNG đang hiện (parity Windows `PopupKind::Live`)
 * — danh sách không chiếm phím gõ: chữ/số/cách/dấu câu/Backspace giữ danh sách
 * (`LC_LIVE_KEEP`, phím đi tiếp như thường); Esc đóng; Alt+1..3 áp gợi ý thứ n
 * (KHÔNG dùng phím số trần — gõ "giá 100" sẽ áp nhầm); phím khác (Enter, Tab,
 * mũi tên, chord) đóng danh sách rồi đi tiếp. `keysym` = keysym X11. */
enum {
    LC_LIVE_KEEP = 0,
    LC_LIVE_DISMISS = 1,
    LC_LIVE_CLOSE = 2,
    LC_LIVE_APPLY_1 = 10, /* + chỉ số gợi ý (0..2) */
};
int lc_assist_live_key(uint32_t keysym, int ctrl, int alt, int super);

/* ---- D16 (Fassist-20): loại L6 khi `config.auto_capitalize` bật (định nghĩa ở assist_result.c) ---- */

/* Crate `assist` **không** đọc config (0-dep, không I/O) ⇒ nó **luôn** trả lỗi
 * L6 ("chữ thường đầu câu"). Khi `auto_capitalize=true` thì IME đã tự viết hoa
 * ⇒ báo/sửa L6 là **trùng chức năng** ⇒ lớp adapter (chỗ đọc được config) lọc.
 *
 * `lc_assist_auto_capitalize_enabled` — giá trị hiệu lực từ `lc_config_state`:
 * `st == NULL` hoặc config chưa nạp ⇒ `LC_ASSIST_DEFAULT_AUTO_CAPITALIZE` (1),
 * khớp `Config::default().auto_capitalize` của crate `config`.
 *
 * `lc_assist_filter_auto_capitalize` — lọc **tại chỗ** `result->issues` (giữ
 * nguyên thứ tự các lỗi khác), trả số lỗi còn lại. Gọi **sau**
 * `ime_assist_check_instance` và **trước** cả Mode 1 (hiển thị candidate) lẫn
 * Mode 2 (tự sửa câu) — hai chế độ không bao giờ thấy L6 khi auto_capitalize
 * bật. `auto_capitalize == 0` ⇒ không đổi gì. Hàm thuần (test: không cần engine). */
int      lc_assist_auto_capitalize_enabled(const lc_config_state *st);
uint32_t lc_assist_filter_auto_capitalize(ime_assist_result_v1 *result, int auto_capitalize);

/* Mã loại lỗi ổn định cho wire format (`AssistReport.issues[].kind` — khớp
 * `IssueKind::as_str()` của crate `assist`, macOS `assistKindName` và
 * `schemas/ipc.v1.md`). Mã lạ → "unknown". */
const char *lc_assist_kind_name(uint32_t kind);

/* $XDG_CONFIG_HOME/TextVN/<name> hoặc ~/.config/TextVN/<name>. */
int lc_textvn_file_path(char *out, size_t max_len, const char *name);
/* $XDG_CONFIG_HOME/TextVN/config.json hoặc ~/.config/TextVN/config.json. */
int lc_config_resolve_path(char *out, size_t max_len);

/* Nạp lại config vào engine khi file đổi (mtime/size). Trả 1 nếu đã nạp lại.
 * `path` NULL = đường dẫn mặc định. Rẻ (một stat) — gọi ở focus-in và đầu mỗi từ. */
int lc_config_sync(ime_instance *inst, lc_config_state *st, const char *path);

/* state.json: {"global_enabled": bool, "apps": {...}} — trạng thái bật/tắt tiếng Việt,
 * nhớ qua các lần khởi động và chia sẻ với bảng cài đặt (giống tray Windows). */
int lc_state_resolve_path(char *out, size_t max_len);
/* global_enabled; file thiếu/hỏng → `default_enabled`. `path` NULL = mặc định. */
int lc_state_read_enabled(const char *path, int default_enabled);
/* Ghi global_enabled nguyên tử (giữ các khoá khác). 0 = OK. */
int lc_state_write_enabled(const char *path, int enabled);
/* File đổi kể từ lần trước → đọc lại, gán *enabled, trả 1. Không đổi/không có → 0. */
int lc_state_sync(lc_config_state *st, const char *path, int *enabled);

/* state.json assist_enabled (kill-switch D20): mặc định 1 (bật, vòng 26). */
int lc_state_read_assist_enabled(const char *path, int default_enabled);
/* Ghi assist_enabled vào state.json. 0 = OK. */
int lc_state_write_assist_enabled(const char *path, int enabled);
/* Đồng bộ assist_enabled khi state.json đổi. Trả 1 nếu có đổi. */
int lc_state_sync_assist(lc_config_state *st, const char *path, int *assist_enabled);

/* OP-007 (P5 §7.4) · R2-139: phím tắt Ctrl+Shift+F9 — chuyển mã vùng bôi đen
 * (như Windows `assist::is_transcode_chord`, macOS `isTranscodeChord`). Chỉ
 * Ctrl+Shift, KHÔNG Alt/Super; keysym XK_F9 = 0xffc6. CapsLock không có tham
 * số (parity ADR-011 — bit Caps không làm chết hotkey). Hàm thuần. */
int lc_is_transcode_hotkey(uint32_t keysym, int ctrl, int alt, int shift, int super);

/* SEL-4a (P0-9 §3): phím tắt Ctrl+Shift+F7 — kiểm tra & sửa toàn bộ vùng bôi đen
 * (như Windows `assist::is_selection_check_chord`). Chỉ Ctrl+Shift, KHÔNG Alt/Super;
 * keysym XK_F7 = 0xffc4. Hàm thuần. */
int lc_is_selection_check_hotkey(uint32_t keysym, int ctrl, int alt, int shift, int super);

/* OP-007 (R2-139): thẻ thông tin selection láy từ surrounding text của
 * Fcitx5/IBus — `cursor`/`anchor` trừ ibus_engine_get_surrounding_text /
 * fcitx::SurroundingText đều đếm theo KÝ TỰ Unicode (xem surrounding_match.cpp §"QUY ƯỚC OFFSET"); anchor == cursor khi không có
 * selection ⇒ selection = đoạn [min, max). */
typedef struct lc_selection_info {
    size_t start_byte; /* byte offset BẮT ĐẦU selection trong text */
    size_t byte_len;   /* UTF-8 byte count của selection */
    size_t char_len;   /* số ký tự Unicode của selection */
    /* offset từ caret tới BẮT ĐẦU selection (đơn vị ký tự) — quy ước
     * `deleteSurroundingText(offset, size)` của Fcitx5/IBus: âm = TRƯỚC caret. */
    long   del_offset;
} lc_selection_info;

/* Cắt selection từ text UTF-8 nguyên vẹn của client (cursor/anchor theo KÝ
 * TỰ — có thể bất đồng bộ nếu client cache cũ, RL5/B7 ⇒ fail-safe). Trả 1 +
 * điền `out` khi đọc được (selection ≥ 1 ký tự, ≤ `max_chars`); 0 khi không
 * selection / anchor hoặc cursor ngoài text / UTF-8 lỗi — caller không làm
 * gì, không nuốt phím (fail-open). Trần `max_chars` khớp
 * `selection_check::MAX_TRANSCODE_CHARS` của Windows (64 000). Không phụ
 * thuộc glib (chạy được cả trên Windows test). */
int lc_selection_slice(const char *text, unsigned cursor, unsigned anchor,
                       unsigned max_chars, lc_selection_info *out);

/* SEL-4a (P0-9 §3 / G22): kiểm tra & áp sửa toàn vùng bôi đen `text[0..len)` qua SEL-1 C ABI
 * (`ime_document_check_v1` + `ime_document_report_apply_checked`). Đường áp thẳng không có bảng xem
 * trước nên CHỈ áp mục an toàn (`safe_only = 1`, D7); gợi ý mơ hồ không bao giờ tự áp.
 * Trả 1 nếu có thay đổi và ghi buffer UTF-8 cấp phát bằng `malloc` (kèm NUL) vào `*out_utf8`
 * (`*out_len` là số byte không tính NUL — caller PHẢI giải phóng bằng `free()`).
 * Trả 0 nếu sạch, không đổi, quá `IME_DOCUMENT_MAX_CHARS`, hoặc đầu vào không hợp lệ (`*out_utf8 = NULL`). */
int lc_document_fix_selection(const ime_instance *inst, const char *text, size_t len,
                              int auto_capitalize, char **out_utf8, size_t *out_len);

/* SEL-5b (G19a): như lc_document_fix_selection, thêm `*out_fixes` (NULL được) = số lỗi thực áp
 * (`fixes_applied` của SEL-5). Adapter cộng vào Dream RSI bằng `ime_session_note_sel_fixes` CHỈ SAU
 * KHI đã ghi văn bản đã sửa vào tài liệu thành công. Trả 0 ⇒ `*out_fixes = 0`. */
int lc_document_fix_selection_counted(const ime_instance *inst, const char *text, size_t len,
                                      int auto_capitalize, char **out_utf8, size_t *out_len,
                                      uint64_t *out_fixes);

/* SF-4 (G22): nhãn xem trước dự đoán ("⇥ phần mềm") kèm cổng IME_GHOST_* —
 * `textvn_session::ghost` quyết ẩn/hiện (C ABI ime_ghost_label). 0 = rỗng / không vừa. */
int lc_preview_label_gated(const char *ghost, uint32_t gates, char *out, size_t cap);

/* Tìm binary bảng cài đặt `textvn-settings` (theo thứ tự): cạnh `self_dir`,
 * `self_dir/../../bin` (prefix/lib/textvn → prefix/bin), $PATH, ~/.local/bin.
 * `self_dir` có thể NULL. 0 = tìm thấy (đường dẫn tuyệt đối trong `out`). */
int lc_find_settings_binary(char *out, size_t max_len, const char *self_dir);

#ifdef __cplusplus
}
#endif

#endif /* TEXTVN_LC_COMPOSE_H */
