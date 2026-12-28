/* lc_drive.h — SF-15: session điều khiển IBus/Fcitx5 (cutover P0-6 §6 bước 5)
 * SPDX-License-Identifier: GPL-3.0-or-later
 *
 * Bộ thực thi lệnh DÙNG CHUNG cho IBus và Fcitx5 (G22): adapter đưa sự kiện (phím, focus, surrounding,
 * reset, timer) cho `textvn-session` qua C ABI `ime_session_event`, rồi CHỈ thực thi chuỗi
 * `IME_SCMD_*` session trả về qua bảng callback của toolkit — như `adapters/linux-wayland-im`.
 * Không có nghiệp vụ nào ở đây: gõ/commit/xoá/ăn phím/chữ mờ/trợ lý/timer đều do session quyết.
 *
 * SF-15c: bật mặc định từ 0.2.99; SF-23a (sau một bản): mã cũ + bóng so mã cũ đã bỏ — session là đường duy nhất.
 * G8: không bao giờ log chữ.
 */
#ifndef TEXTVN_LC_DRIVE_H
#define TEXTVN_LC_DRIVE_H

#include <stddef.h>
#include <stdint.h>

#include "textvn_ffi.h"
#include "lc_compose.h" /* lc_config_state */

#ifdef __cplusplus
extern "C" {
#endif

/* Bảng callback của toolkit. Mọi con trỏ hàm có thể NULL (lệnh đó bị bỏ qua). Chữ là UTF-8 KHÔNG NUL,
 * chỉ sống trong lời gọi (callback phải tự sao chép nếu giữ). */
typedef struct lc_drive_ops {
    void *ctx;
    /* Preedit mới (len 0 = ẩn); `cursor_utf16` = vị trí caret trong preedit theo UTF-16 như session. */
    void (*set_preedit)(void *ctx, const char *utf8, size_t len, uint32_t cursor_utf16);
    /* Thu hồi preedit KHÔNG chốt (IMK; Linux hiếm gặp) — adapter ẩn preedit. */
    void (*retract_preedit)(void *ctx);
    void (*commit)(void *ctx, const char *utf8, size_t len);
    /* Xoá `chars` ký tự Unicode TRƯỚC caret (delete_surrounding_text). */
    void (*delete_before)(void *ctx, uint32_t chars);
    /* Chữ mờ (len 0 = ẩn); `after_keyup` = 1 khi chỉ vẽ sau key-up (R2-173). */
    void (*ghost)(void *ctx, const char *utf8, size_t len, int after_keyup);
    /* Bảng Trợ lý: `items` = `count` mục "chữ\tthay" cách nhau '\n'. */
    void (*assist_show)(void *ctx, const char *items, size_t len, uint32_t count);
    void (*assist_hide)(void *ctx);
    /* EMOJI-6c (P0-11): bảng emoji inline khi gõ ':' — `items` = các mục
     * "glyph<US>shortcode" cách nhau '<RS>', `sel` = mục đang chọn (arg0 của SCMD 17). */
    void (*emoji_inline_show)(void *ctx, const char *items, size_t len, uint32_t sel);
    void (*emoji_inline_hide)(void *ctx);
    /* EMOJI-6f: người dùng chọn dòng "Mở bảng emoji đầy đủ" của bảng ':' (SCMD 19, sau delete_before xoá `:query`) —
     * adapter mở Bảng Emoji đầy đủ = `textvn-settings --emoji`. Dòng đó là mục có shortcode RỖNG ở `emoji_inline_show`
     * (nhãn `TV_UI_EMOJI_INLINE_MORE`). */
    void (*emoji_open_browser)(void *ctx);
    void (*timer_start)(void *ctx, uint32_t id, uint32_t ms);
    void (*timer_cancel)(void *ctx, uint32_t id);
    /* Chế độ Việt/Anh mới (1/0) — adapter đổi biểu tượng + lưu state.json. */
    void (*mode)(void *ctx, int vi_on);
    /* Session đã reset engine (`line_start` = giữ mốc đầu dòng) — chỉ để adapter đồng bộ trạng thái UI. */
    void (*engine_reset)(void *ctx, int line_start);
    /* E122: dời caret sang trái `n` bước SAU phần đã chốt của sự kiện (Math template) — adapter gửi phím Left có
     * keycode thật (R2-166). */
    void (*caret_left)(void *ctx, uint32_t n);
    /* MATH-4 (G8/G22): người dùng nhấn `Ctrl+Alt+V` (Smart Formula Paste) — adapter kiểm bảo mật clipboard,
     * gọi `lc_drive_smart_paste` rồi commit chuỗi đã chuyển đổi. */
    void (*math_smart_paste)(void *ctx);
} lc_drive_ops;

/* Id timer tự sửa Mode 2 của session (`textvn_session::assist::TIMER_AUTOFIX`; test_drive ghim). */
#define LC_DRIVE_TIMER_AUTOFIX 2u

/* Đuôi chữ trước caret giữ để đối chiếu (byte UTF-8; core so 12 ký tự cuối). */
#define LC_DRIVE_CONTEXT_MAX 128u

typedef struct lc_drive {
    ime_session *session; /* NULL = tắt */
    uint32_t     events;  /* số sự kiện đã đưa (G8: chỉ số đếm) */
    uint32_t     errors;  /* lỗi ABI / tràn bộ đệm (sự kiện bị coi như ForwardKey, không áp gì) */
    /* Config đã nạp vào session (mtime/size của config.json) — tách khỏi engine mã cũ: `lc_config_sync`
     * của mã cũ "nuốt" lần đổi tệp nên không dùng được giá trị trả về của nó (E120). */
    long long    cfg_mtime_ns;
    long long    cfg_size;
    long long    cfg_ino;      /* E146: inode + ctime như `lc_config_state` */
    long long    cfg_ctime_ns;
    int          cfg_seen;
    /* E227: chữ quanh caret client vừa gửi (đuôi, UTF-8), dùng cho MỘT phím kế rồi bỏ. */
    char         ctx_before[LC_DRIVE_CONTEXT_MAX];
    size_t       ctx_len;
    int          ctx_after; /* sau caret còn chữ */
    int          ctx_fresh;
} lc_drive;

/* Kết quả một sự kiện (bit). */
#define LC_DRIVE_EATEN     0x1u /* có IME_SCMD_EAT_KEY */
#define LC_DRIVE_FORWARDED 0x2u /* có IME_SCMD_FORWARD_KEY */
#define LC_DRIVE_ERROR     0x4u /* lỗi ABI / tràn ⇒ adapter coi như forward, KHÔNG có lệnh nào được áp */
#define LC_DRIVE_KEPT      0x8u /* E238: reset tới muộn, session giữ nguyên từ đang soạn ⇒ adapter không quên preedit */

/* Caps session của IBus/Fcitx5 (engine + chính sách Linux + preedit + key-up + forward; surrounding/xoá
 * theo client). */
uint32_t lc_drive_caps(int surrounding, int delete_surrounding);
/* Tạo session với config JSON (NULL/0 = mặc định). Trả 0 khi tạo được (config hỏng vẫn tạo với mặc
 * định — IME_ERR_CONFIG không chặn); -1 khi lỗi. */
int  lc_drive_init(lc_drive *d, uint32_t caps, const char *config_json, size_t len);
void lc_drive_free(lc_drive *d);
int  lc_drive_reload_config(lc_drive *d, const char *config_json, size_t len);
/* Như trên nhưng đọc config.json của người dùng (`lc_config_resolve_path`; thiếu tệp ⇒ mặc định). */
int  lc_drive_init_from_config_file(lc_drive *d, uint32_t caps);
int  lc_drive_reload_config_file(lc_drive *d);

/* Đưa một sự kiện rồi thực thi lệnh theo đúng thứ tự session phát. Trả bit LC_DRIVE_*. */
uint32_t lc_drive_event(lc_drive *d, const ime_session_event_v1 *ev, const lc_drive_ops *ops);

/* SF-15c: năng lực client lúc chạy — có surrounding text / xoá được chữ đã commit trước caret (không xoá được ⇒
 * session chốt nguyên văn + phím tới app thay vì xoá, như mã cũ; ô terminal coi như không xoá được — E64). */
void lc_drive_set_client_caps(lc_drive *d, int surrounding, int delete_surrounding);
/* E120: đồng bộ config.json vào session theo `cfg` (trạng thái tệp `lc_config_sync` vừa đo) — nạp lại khi
 * mtime/size khác lần session đã nạp. Gọi SAU mọi `lc_config_sync` của adapter. */
void lc_drive_sync_config(lc_drive *d, const lc_config_state *cfg);
/* G19 (SF-15c): lưu hồ sơ học (Dream RSI / Style Profile) của engine do session sở hữu vào config.json của
 * người dùng (`ime_session_style_persist`) — gọi ở mất focus. Không gọi ⇒
 * session điều khiển mặc định làm mất mọi từ/cặp sửa đã học. */
void lc_drive_style_persist(lc_drive *d);
/* Client vừa gửi surrounding text: `before` = phần TRƯỚC caret (UTF-8) — nền của mô hình chữ trước caret do session giữ
 * (SF-22, `IME_SCAP_DOC_MODEL`); `text_after` = sau caret còn chữ. NULL ⇒ bỏ qua (session đã "không biết" từ FOCUS_IN).
 * E227: phím kế tiếp sau khi dừng tay đối chiếu câu đang nhớ với chữ này (Qt, Chromium không báo reset khi bấm chuột). */
void lc_drive_client_surrounding(lc_drive *d, const char *before_utf8, size_t len, int text_after);
/* Đặt chế độ Việt/Anh từ ngoài phím (state.json, IPC, menu) — session chốt từ đang soạn nếu đổi. */
uint32_t lc_drive_set_vi(lc_drive *d, int vi_on, const lc_drive_ops *ops);
/* E125: bật/tắt Trợ lý từ ngoài phím (khay: state.json `assist_enabled`, IPC khoá "assist") — tắt ⇒ session không
 * kiểm câu / tự sửa / hiện bảng; bật lại ⇒ như cũ. Adapter đồng bộ như `lc_drive_set_vi`. */
uint32_t lc_drive_set_assist(lc_drive *d, int assist_on, const lc_drive_ops *ops);

/* Tiện ích dựng sự kiện thường dùng. Key-down/timer tự gửi mô hình chữ trước caret trước. */
uint32_t lc_drive_key(lc_drive *d, int down, uint32_t vk, uint32_t ch, uint32_t mods, uint64_t now_ms,
                      const lc_drive_ops *ops);
/* E233: `now_ms` để session biết con trỏ quay về ngay sau Enter (ô chat vừa gửi tin) ⇒ vẫn là đầu dòng. */
uint32_t lc_drive_focus_in(lc_drive *d, const char *app_id, int secure, int terminal, uint32_t field_role,
                           uint32_t engine_caps, uint64_t now_ms, const lc_drive_ops *ops);
uint32_t lc_drive_focus_out(lc_drive *d, const lc_drive_ops *ops);
uint32_t lc_drive_surrounding(lc_drive *d, const char *before_utf8, size_t len, const lc_drive_ops *ops);
uint32_t lc_drive_reset(lc_drive *d, uint32_t reset_kind, uint64_t now_ms, const lc_drive_ops *ops);
/* E238: kiểu reset của toolkit trong phiên này. X11: GTK gửi reset thẳng tới bộ gõ và không ai chốt preedit nó chưa thấy
 * (IME_SRESET_TOOLKIT_UNSEEN). Wayland: compositor chốt preedit thay ứng dụng khi reset (IME_SRESET_TOOLKIT). */
uint32_t lc_toolkit_reset_kind(void);
uint32_t lc_drive_timer(lc_drive *d, uint32_t id, uint64_t now_ms, const lc_drive_ops *ops);

/* MATH-4 (G8): trả 1 nếu danh sách MIME clipboard chứa cờ trình quản lý mật khẩu (`x-kde-passwordManagerHint`). */
int lc_clipboard_types_are_private(const char *types, size_t len);
/* MATH-4 (G8/G22): đọc clipboard Linux (Wayland wl-paste / X11 xclip-xsel) có kiểm bảo mật trước khi đọc,
 * chuyển đổi công thức qua `ime_session_smart_paste`, ghi kết quả UTF-8 + NUL vào `out_utf8` (cap byte).
 * Trả 1 nếu có công thức cần commit (*out_len > 0), 0 nếu bỏ qua / riêng tư / không phải công thức. */
int lc_drive_smart_paste(lc_drive *d, char *out_utf8, size_t cap, size_t *out_len);

#ifdef __cplusplus
}
#endif

#endif /* TEXTVN_LC_DRIVE_H */
