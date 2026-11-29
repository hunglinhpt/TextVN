/* lc_compose.h — Mô hình preedit dùng chung cho IBus / Fcitx5 + nạp config.json
 * SPDX-License-Identifier: GPL-3.0-or-later
 *
 * Port 1:1 của `adapters/windows-tsf/src/compose.rs` (nguồn sự thật, kiểm chứng bằng
 * `textvn-cli replay --adapter tsf` trên toàn bộ corpus):
 *
 *   Cả từ đang gõ nằm trong PREEDIT do engine sở hữu; mọi `delete_count` của engine
 *   rơi trong preedit; tới ranh giới từ (Space, dấu câu, Enter, phím điều hướng,
 *   chord…) preedit được COMMIT rồi phím ranh giới mới đi tới app.
 *
 * Vì sao không "gõ không gạch chân" (delete_surrounding + commit) làm mặc định:
 * surrounding text không đáng tin ở Chromium/Electron/Qt/XWayland (RL5, B7) — khi
 * app báo sai vị trí caret, xóa lùi sẽ xóa nhầm chữ của người dùng. Preedit là
 * giao thức mọi client IBus/Fcitx5 đều hỗ trợ.
 *
 * Bất biến (test ở tests/test_compose.c):
 * - plan.eaten == 0 ⇒ plan.end == 1 hoặc không composing: app không bao giờ nhận
 *   phím khi preedit còn mở (Enter gửi tin nhắn không để lại chữ treo — B2).
 * - RESTORE/COMMIT ở ranh giới: bỏ ký tự ranh giới khỏi text và để app nhận phím
 *   THẬT (Enter là Enter, không phải '\n' chèn vào).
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
#define LC_VK_SHIFT   0x10u /* SF-2 shadow */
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
 * quy về phím tương ứng; phím không sinh ký tự không bao giờ bị coi là chữ. */
lc_key   lc_key_classify(uint32_t vk, uint32_t ch);
/* Phân loại kèm modifier: nhận diện Ctrl+Space (trigger Text Prediction & Text Correct). */
lc_key   lc_key_classify_with_mods(uint32_t vk, uint32_t ch, uint32_t mods);
/* `ime_key_v1.ch` gửi engine: chỉ ký tự in được (Enter/Tab để engine nhận qua vk). */
uint32_t lc_key_engine_ch(lc_key key);
/* Dựng `ime_key_v1` (key-down) cho phím đã phân loại. */
void     lc_key_to_ime(lc_key key, uint32_t vk, uint32_t mods, ime_key_v1 *out);

#define LC_COMP_MAX 256

/* Text preedit hiện tại (UTF-32). len == 0 ⇒ không composing. */
typedef struct lc_comp {
    uint32_t text[LC_COMP_MAX];
    size_t   len;
} lc_comp;

typedef struct lc_plan {
    /* Ký tự đã commit NGAY TRƯỚC preedit phải xóa (macro/emoji vượt ranh giới).
     * Adapter chỉ xóa khi client hỗ trợ surrounding text; không thì fail-open. */
    uint16_t delete_before;
    int      has_text;              /* 1 = cập nhật preedit thành `text` */
    uint32_t text[LC_COMP_MAX];
    size_t   text_len;
    int      end;                   /* commit `text` (hoặc preedit hiện tại) rồi đóng */
    int      eaten;                 /* 1 = nuốt phím; 0 = app nhận phím gốc */
    int      reset_engine;          /* commit + ime_reset (preedit tràn LC_COMP_MAX; Ctrl+Space tới app) */
    uint16_t cursor_left;           /* P11/E62: số bước mũi tên trái sau khi commit template Math */
} lc_plan;

/* Tính kế hoạch cho một phím từ kết quả engine. Hàm thuần. */
void lc_plan_key(const lc_comp *cur, lc_key key, const ime_result_v1 *r, lc_plan *out);
/* Kế hoạch "commit nguyên văn, phím đi thẳng" (chord, field bảo mật, tắt VN…). */
void lc_plan_pass_through(const lc_comp *cur, lc_plan *out);
/* Cập nhật model sau khi adapter áp kế hoạch thành công. */
void lc_comp_apply(lc_comp *cur, const lc_plan *plan);
/* Text sẽ được commit khi `plan.end` (text mới nếu có, ngược lại preedit hiện tại). */
const uint32_t *lc_plan_commit_text(const lc_comp *cur, const lc_plan *plan, size_t *out_len);

/* ---- Phím chuyển Ctrl+Shift kiểu UniKey (nhấn cả hai rồi nhả, không kèm phím khác)
 *      và standalone Ctrl tap (nhấn rồi nhả riêng Ctrl để giữ nguyên tử / khôi phục âm tiết) ---- */
typedef struct lc_modifier_toggle {
    int armed;
    int ctrl_armed;
    int64_t ctrl_down_us; /* mốc bấm Ctrl của lần tap đang chờ (đồng hồ đơn điệu) */
} lc_modifier_toggle;

/* Giữ Ctrl lâu hơn ngần này không còn là "tap": người dùng đang Ctrl+click, Ctrl+lăn
 * chuột… mà bộ gõ không thấy (R2-143 — cùng trị số Windows/macOS). */
#define LC_CTRL_TAP_MAX_US 400000

typedef enum lc_modifier {
    LC_MOD_NONE = 0,
    LC_MOD_KEY_CTRL,
    LC_MOD_KEY_SHIFT,
    LC_MOD_KEY_OTHER_MODIFIER   /* Alt/Super/CapsLock… tự đứng một mình */
} lc_modifier;

/* Key-down. `which` = phím hiện tại là Ctrl/Shift/modifier khác/phím thường;
 * ctrl_down/shift_down/alt_or_super = trạng thái các phím còn lại. */
void lc_modifier_toggle_down(lc_modifier_toggle *t, lc_modifier which,
                             int ctrl_down, int shift_down, int alt_or_super);
/* Key-up: trả 1 đúng MỘT lần khi nhả Ctrl/Shift của một lần bấm hợp lệ. */
int  lc_modifier_toggle_up(lc_modifier_toggle *t, lc_modifier which);
/* Key-up của riêng phím Ctrl (standalone Ctrl tap): trả 1 đúng MỘT lần khi nhả Ctrl đơn lẻ. */
int  lc_modifier_ctrl_tap_up(lc_modifier_toggle *t, lc_modifier which);
void lc_modifier_toggle_reset(lc_modifier_toggle *t);
/* Gửi cặp sự kiện Ctrl key-down + Ctrl key-up vào engine và nhận kết quả ở `out` (IME_OK = 0). */
int  lc_engine_ctrl_tap(ime_instance *inst, ime_result_v1 *out);

/* ---- SF-2 (P0-6 §5): shadow mode `TEXTVN_SESSION_SHADOW=1` (chỉ CI/dev) ----
 * Chạy máy toggle của `textvn-session` (qua C ABI `ime_session_*`) song song với
 * `lc_modifier_toggle`: chỉ mã cũ được áp, shadow chỉ ĐẾM lệch "có bật/tắt Việt–Anh hay không"
 * và ghi stderr. Đầu vào của shadow lấy đúng các cờ mà mã cũ dùng (ctrl/shift/alt_or_super) để
 * lệch chỉ có thể đến từ logic. Log ra stderr hoặc tệp `TEXTVN_SESSION_SHADOW_LOG`. G8: log chỉ ghi loại phím (ctrl/shift/other/space/non-modifier)
 * và số đếm, không bao giờ ghi ký tự. Tắt (mặc định) ⇒ mọi hàm là no-op. */
typedef struct lc_session_shadow {
    ime_session *session;     /* NULL = tắt */
    uint32_t     mismatches;
    uint32_t     toggles;     /* số lần mã cũ bật/tắt khi shadow bật (mẫu số) */
    uint32_t     session_toggles; /* số lần session bật/tắt */
    uint64_t     now_override_ms; /* test: != 0 thay đồng hồ đơn điệu */
} lc_session_shadow;

/* Bật nếu env TEXTVN_SESSION_SHADOW=1. */
void lc_session_shadow_init(lc_session_shadow *s);
/* Bật bất kể env (test). Trả 0 khi tạo được session. */
int  lc_session_shadow_init_force(lc_session_shadow *s);
void lc_session_shadow_free(lc_session_shadow *s);
/* Mất focus / reset input context (cùng chỗ gọi lc_modifier_toggle_reset). */
void lc_session_shadow_reset(lc_session_shadow *s);
/* Gọi ngay sau lc_modifier_toggle_down, cùng tham số; `is_space` = phím Space; `is_enter` = phím
 * Enter (SF-3 R2-171: session nhớ mốc Enter); `legacy_toggled` = mã cũ sẽ bật/tắt ở phím này. */
void lc_session_shadow_key_down(lc_session_shadow *s, lc_modifier which, int is_space,
                                int is_enter, int ctrl_down, int shift_down, int alt_or_super,
                                int legacy_toggled);
/* SF-3 (R2-171/E78): reset của toolkit (IBus engine_reset / Fcitx5 InputContextReset) — so quyết
 * định "giữ mốc đầu dòng" của mã cũ với lệnh IME_SCMD_ENGINE_RESET của session. */
void lc_session_shadow_toolkit_reset(lc_session_shadow *s, int legacy_line_start);
/* Gọi ở key-up sau lc_modifier_ctrl_tap_up/lc_modifier_toggle_up; `legacy_toggled` = mã cũ
 * vừa bật/tắt. */
void lc_session_shadow_key_up(lc_session_shadow *s, lc_modifier which, int legacy_toggled);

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
    /* E106: `assist.display.idle_ms` của lần nạp hợp lệ gần nhất (0 = chưa nạp ⇒ LC_ASSIST_IDLE_MS). */
    uint32_t  assist_idle_ms;
} lc_config_state;

/* E106: thời gian dừng gõ (ms) trước khi hiện danh sách gợi ý — cài đặt của người dùng, mặc định
 * LC_ASSIST_IDLE_MS (= textvn_config::ASSIST_IDLE_MS_DEFAULT). */
uint32_t lc_assist_idle_ms(const lc_config_state *st);

/* ---- SF-SO pha 2c (P0-6 §5): shadow ENGINE `TEXTVN_SESSION_SHADOW=1` (chỉ CI/dev) ----
 * Một session CÓ engine (`IME_SCAP_ENGINE | IME_SCAP_POLICY_LINUX`) chạy song song mã cũ, nhận
 * đúng những phím mà adapter sẽ đưa cho session khi session thay mã cũ: mọi key-down/key-up trừ
 * phím đã bị nhánh RIÊNG của adapter tiêu thụ (trợ lý, emoji, chuyển mã, phím tắt sửa câu). Mỗi
 * phím so: quyết định ăn/forward (key-down), tổng ký tự đã xoá và chữ đã commit lên dây trong phím
 * (`lc_engine_shadow_legacy_sent` móc ở chỗ gửi duy nhất), preedit sau phím và chế độ Việt/Anh sau
 * phím. Mã cũ vẫn là thứ DUY NHẤT được áp. Nhánh riêng đổi engine/document cũ ⇒ resync (commit +
 * reset như `finish_word`). G8: log chỉ tên trường lệch + số đếm, không bao giờ chữ. Tắt ⇒ no-op. */
typedef enum lc_esh_route {
    LC_ESH_FEED = 0,     /* phím tới session ⇒ đưa vào + so */
    LC_ESH_SKIP,         /* nhánh riêng adapter tiêu thụ, engine/document không đổi ⇒ bỏ qua */
    LC_ESH_RESYNC,       /* nhánh riêng adapter tiêu thụ và đổi engine/document ⇒ resync */
    LC_ESH_FEED_RESYNC   /* đã tới session nhưng mã cũ rẽ nhánh session chưa có ⇒ đưa vào, resync, không so */
} lc_esh_route;

typedef struct lc_engine_shadow {
    ime_shadow  *shadow;      /* NULL = tắt — bộ so chung `textvn_session::shadow` (SF-10, G22) */
    uint32_t     keys;        /* số phím đã so (đọc lại từ ime_shadow_stats) */
    uint32_t     mismatches;
    uint32_t     resyncs;
    int          field;       /* bit 1 secure, bit 2 terminal đã gửi; -1 = chưa gửi */
    const lc_config_state *cfg; /* config mã cũ (đọc ở cuối phím) */
    long long    cfg_mtime_ns; /* config đã nạp vào session */
    long long    cfg_size;
    uint64_t     now_override_ms; /* test: != 0 thay đồng hồ đơn điệu */
} lc_engine_shadow;

/* Phím đưa session: `vk`/`ch` theo P0-2 (modifier: `lc_modifier_vk`), `mods` = IME_MOD_*. */
typedef struct lc_esh_key {
    int      down;
    uint32_t vk;
    uint32_t ch;
    uint32_t mods;
} lc_esh_key;

/* LC_VK_* của phím modifier (Ctrl/Shift/Alt-Super-Lock); 0 = phím thường. */
uint32_t lc_modifier_vk(lc_modifier which);

/* Bật nếu env TEXTVN_SESSION_SHADOW=1; đọc config.json như engine cũ. */
void lc_engine_shadow_init(lc_engine_shadow *s);
/* Bật bất kể env (test) với config JSON (NULL/0 = mặc định). Trả 0 khi tạo được session. */
int  lc_engine_shadow_init_force(lc_engine_shadow *s, const char *config_json, size_t len);
void lc_engine_shadow_free(lc_engine_shadow *s);
/* Đầu phím (trước mã cũ): đồng bộ chế độ Việt/Anh + ô secure/terminal, nhớ `cfg`, xoá nhật ký. */
void lc_engine_shadow_begin(lc_engine_shadow *s, int vi_on, int secure, int terminal,
                            const lc_config_state *cfg);
/* Móc ở chỗ adapter gửi xoá/commit lên dây (mọi đường). */
void lc_engine_shadow_legacy_sent(lc_engine_shadow *s, uint32_t del, const char *utf8, size_t len);
/* SF-10 mục 2: mã cũ vừa vẽ lại chữ mờ (`update_preview`) — `peek` của engine cũ (NULL = không có) +
 * cổng IME_GHOST_* đã đo; bộ so chung áp luật `ghost_text` (bỏ cổng Trợ lý). */
void lc_engine_shadow_legacy_ghost(lc_engine_shadow *s, const char *peek, uint32_t gates);
/* SF-11 (2b-5): timer dừng gõ của mã cũ nhảy — `legacy` = kết quả kiểm câu mã cũ (loại ON_DEMAND, E112);
 * bộ so chung so với lần kiểm của session (trường lệch `assist`). */
void lc_engine_shadow_assist_idle(lc_engine_shadow *s, const ime_assist_result_v1 *legacy);
/* Cuối phím: đưa phím vào session theo `route` rồi so với mã cũ (`eaten` bỏ qua ở key-up; `comp` =
 * preedit mã cũ sau phím; `vi_on` = chế độ mã cũ sau phím). */
void lc_engine_shadow_end(lc_engine_shadow *s, const lc_esh_key *key, lc_esh_route route,
                          int eaten, const uint32_t *comp, size_t comp_len, int vi_on);
/* Ngoài phím, mã cũ đổi engine/document (chốt từ khi đổi ô secure, bấm gợi ý, tắt engine…). */
void lc_engine_shadow_resync(lc_engine_shadow *s);
/* Reset của toolkit (`IME_SRESET_TOOLKIT`) hoặc mất focus (`IME_SEV_FOCUS_OUT` khi `focus_out`). */
void lc_engine_shadow_reset(lc_engine_shadow *s, int focus_out);

/* $XDG_CONFIG_HOME/TextVN/<name> hoặc ~/.config/TextVN/<name>. */
int lc_textvn_file_path(char *out, size_t max_len, const char *name);
/* $XDG_CONFIG_HOME/TextVN/config.json hoặc ~/.config/TextVN/config.json. */
int lc_config_resolve_path(char *out, size_t max_len);

/* R2-152: gộp dữ liệu học pending của engine vào config.json (không có tray trên Linux). */
void lc_style_persist(ime_instance *inst);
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

/* Trợ lý có đang hoạt động hay không (kill-switch bật VÀ mode != OFF). */
int lc_assist_is_active(int assist_enabled, int assist_mode);

/* R-5: Mode 2 (tự sửa cả câu) chỉ bật khi `assist.mode == "autocorrect"` VÀ
 * `assist.auto_fix == "safe"` VÀ trigger là **kết thúc câu** (`.` `!` `?`).
 * Cùng ngữ nghĩa cho cả 3 OS (P4-0 §4.3) — hàm thuần, test được. */
int lc_assist_should_auto_fix(int assist_mode, int assist_auto_fix, int is_sentence_trigger);

/* Điểm **hiển thị** (Mode 1 — candidate list): R2-129 — danh sách SỐNG, hiện ở
 * mọi điểm kiểm tra (ranh giới từ + kết thúc câu) khi `assist.mode != "off"`;
 * câu sạch ⇒ adapter ẩn. `is_sentence_trigger` giữ cho ABI nội bộ — hàm thuần. */
int lc_assist_should_display(int assist_mode, int is_sentence_trigger);

/* R2-155 (parity Windows P9, chủ repo: "panel chỉ hiện khi dừng gõ ~1 giây"): danh sách gợi ý
 * KHÔNG hiện ngay tại phím trigger — mọi phím gõ chữ/dấu câu/xoá hẹn lại timer, dừng đủ ngần
 * này thì adapter mới kiểm tra câu và hiện; gõ tiếp là ẩn. Cùng trị số Windows/macOS. */
#define LC_ASSIST_IDLE_MS 1000

/* Phím nào hẹn lại timer idle (khớp `panel_idle::idle_arms` của Windows): chữ in được, dấu
 * câu, xoá. `is_char`/`is_backspace` do adapter phân loại (lc_key_kind). */
int lc_assist_idle_arms_key(uint32_t vk, uint32_t ch, uint32_t mods, int vi_enabled);
/* Keysym X11 → (vk canonical, ch) cho luật phím dùng chung (SF-5). */
void lc_keysym_to_vk_ch(uint32_t keysym, uint32_t *vk, uint32_t *ch);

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

/* ---- D16 (Fassist-20): loại L6 khi `config.auto_capitalize` bật ---- */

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

/* Đọc trực tiếp assist.mode và assist.auto_fix từ config.json. */
int lc_config_read_assist_mode(const char *path, int default_mode);
int lc_config_read_assist_auto_fix(const char *path, int default_auto_fix);
/* SF-10 mục 5 (E108): 1 = app `app_id` (Fcitx5 `program()`) bị tắt Trợ lý riêng theo `assist.per_app`
 * trong config ở `path` (NULL = đường mặc định). Luật một nguồn `ime_assist_app_disabled` (không phân
 * biệt hoa/thường); app id rỗng / thiếu file / JSON hỏng ⇒ 0. Đọc file — adapter nhớ theo mtime. */
int lc_config_read_assist_app_disabled(const char *path, const char *app_id);

/* Kế hoạch tự sửa câu (Mode 2 - autocorrect / AS-060) */
/* Đuôi câu tối đa 256 ký tự Unicode (cap của core) → UTF-8 tối đa 4 byte/ký tự
 * = 1024 byte + NUL. Buffer phải chứa được CẢ câu (không cắt cụt — R-10). */
#define LC_MAX_SENTENCE_FIX_CHARS 1024
typedef struct lc_sentence_fix_plan {
    uint32_t fixed_count;                       /* Số lỗi objective đã sửa */
    uint32_t delete_glyphs;                     /* Số glyph cần xoá lùi (surrounding text) */
    char     replacement[LC_MAX_SENTENCE_FIX_CHARS]; /* Chuỗi UTF-8 thay thế để commit */
    /* R-2: đuôi câu GỐC mà engine biết (UTF-8). Adapter dùng để
     * (1) XÁC MINH vùng text trước caret trong document trước khi xoá
     *     (fail-safe: không xác minh được ⇒ không sửa) và
     * (2) hoàn tác 1 bước (Ctrl+Z). */
    char     original_tail[LC_MAX_SENTENCE_FIX_CHARS];
} lc_sentence_fix_plan;

/* Tính toán kế hoạch tự sửa câu từ kết quả ime_assist_check_instance.
 * sentence_utf8: chuỗi câu UTF-8 lấy từ ime_assist_sentence_tail.
 * result: kết quả từ ime_assist_check_instance.
 * inst: engine instance để gọi ime_assist_glyph_len.
 * out_plan: nhận kế hoạch sửa câu.
 * Trả 1 nếu có kế hoạch hợp lệ (cần sửa), 0 nếu không cần sửa hoặc không thể sửa an toàn.
 */
int lc_plan_sentence_auto_fix(const ime_instance *inst,
                              const char *sentence_utf8,
                              const ime_assist_result_v1 *result,
                              lc_sentence_fix_plan *out_plan);

/* R2-131: như lc_plan_sentence_auto_fix; `explicit_fix` != 0 = hành động người
 * dùng CHỦ ĐỘNG (chọn gợi ý, Alt+1..3, phím tắt sửa câu) — gồm cả lỗi chính tả
 * có gợi ý và dấu phẩy cuối câu (FFI ime_assist_plan_sentence_fix_ex,
 * IME_ASSIST_PLAN_EXPLICIT). Mode 2 tự sửa: 0. */
int lc_plan_sentence_fix_ex(const ime_instance *inst,
                            const char *sentence_utf8,
                            const ime_assist_result_v1 *result,
                            int explicit_fix,
                            lc_sentence_fix_plan *out_plan);

/* R2-131/R2-136: phím tắt trợ lý = Ctrl+Space (không Shift/Alt/Super) — parity
 * Windows (macOS: Option+Space vì Ctrl+Space là phím đổi nguồn nhập của hệ
 * thống). Alt+Space KHÔNG thuộc TextVN (menu cửa sổ GNOME/KDE, launcher). Tham
 * số `alt` giữ để chặn Ctrl+Alt+Space (thường là phím tắt toàn cục của app khác). */
int lc_is_assist_hotkey(uint32_t keysym, int ctrl, int alt, int shift, int super);

/* OP-007 (P5 §7.4) · R2-139: phím tắt Ctrl+Shift+F9 — chuyển mã vùng bôi đen
 * (như Windows `assist::is_transcode_chord`, macOS `isTranscodeChord`). Chỉ
 * Ctrl+Shift, KHÔNG Alt/Super; keysym XK_F9 = 0xffc6. CapsLock không có tham
 * số (parity ADR-011 — bit Caps không làm chết hotkey). Hàm thuần, test ở
 * tests/test_compose.c. */
int lc_is_transcode_hotkey(uint32_t keysym, int ctrl, int alt, int shift, int super);

/* TEXTVN_ASSIST_DEBUG=1 — chẩn đoán gate trợ lý (S2: không log nội dung). */
int lc_assist_debug_enabled(void);

/* OP-007 (R2-139): thẻ thông tin selection láy từ surrounding text của
 * Fcitx5/IBus — `cursor`/`anchor` trừ ibus_engine_get_surrounding_text /
 * fcitx::SurroundingText đều đếm theo KÝ TỰ Unicode (xem
 * surrounding_match.cpp §"QUY ƯỚC OFFSET"); anchor == cursor khi không có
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

/* `tail` kết thúc bằng `suffix` ⇒ chép phần trước suffix vào `out`, trả 1;
 * không khớp / không vừa ⇒ 0. Dùng tính đuôi document khi từ đang gõ còn ở
 * preedit (chưa nằm trong document). */
int lc_strip_suffix(const char *tail, const char *suffix, char *out, size_t cap);

/* R2-131: câu sau khi sửa = `sentence` bỏ đuôi `original_tail` + `replacement`
 * (nạp lại engine bằng ime_reset_with_tail để dự đoán tiếp theo ngữ cảnh).
 * 0 = sentence không kết thúc bằng original_tail / không vừa `cap`. */
int lc_fixed_sentence(const char *sentence, const char *original_tail,
                      const char *replacement, char *out, size_t cap);

/* R2-134: nhãn xem trước dự đoán ("⇥ phần mềm") từ kết quả
 * ime_peek_completion — bỏ khoảng trắng đầu. 0 = rỗng / không vừa. */
int lc_preview_label(const char *ghost, char *out, size_t cap);
/* SF-4: như lc_preview_label kèm cổng IME_GHOST_* (session quyết ẩn/hiện — P0-6 §5). */
int lc_preview_label_gated(const char *ghost, uint32_t gates, char *out, size_t cap);

/* Tìm binary bảng cài đặt `textvn-settings` (theo thứ tự): cạnh `self_dir`,
 * `self_dir/../../bin` (prefix/lib/textvn → prefix/bin), $PATH, ~/.local/bin.
 * `self_dir` có thể NULL. 0 = tìm thấy (đường dẫn tuyệt đối trong `out`). */
int lc_find_settings_binary(char *out, size_t max_len, const char *self_dir);

#ifdef __cplusplus
}
#endif

#endif /* TEXTVN_LC_COMPOSE_H */
