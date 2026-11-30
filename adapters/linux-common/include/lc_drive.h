/* lc_drive.h — SF-15: session điều khiển IBus/Fcitx5 (cutover P0-6 §6 bước 5)
 * SPDX-License-Identifier: GPL-3.0-or-later
 *
 * Bộ thực thi lệnh DÙNG CHUNG cho IBus và Fcitx5 (G22): adapter đưa sự kiện (phím, focus, surrounding,
 * reset, timer) cho `textvn-session` qua C ABI `ime_session_event`, rồi CHỈ thực thi chuỗi
 * `IME_SCMD_*` session trả về qua bảng callback của toolkit — như `adapters/linux-wayland-im`.
 * Không có nghiệp vụ nào ở đây: gõ/commit/xoá/ăn phím/chữ mờ/trợ lý/timer đều do session quyết.
 *
 * SF-15c: BẬT MẶC ĐỊNH (P0-6 §6 bước 5 — e2e IBus + Fcitx5 xanh ở chế độ này). Mã cũ chạy khi
 * `TEXTVN_SESSION_LEGACY=1` (giữ một bản phát hành rồi xoá) hoặc khi `TEXTVN_SESSION_SHADOW=1` (bóng so mã
 * cũ với session — cần mã cũ chạy). `TEXTVN_SESSION_DRIVE=1` ép bật (ghi đè cả hai).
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
    void (*timer_start)(void *ctx, uint32_t id, uint32_t ms);
    void (*timer_cancel)(void *ctx, uint32_t id);
    /* Chế độ Việt/Anh mới (1/0) — adapter đổi biểu tượng + lưu state.json. */
    void (*mode)(void *ctx, int vi_on);
    /* Session đã reset engine (`line_start` = giữ mốc đầu dòng) — chỉ để adapter đồng bộ trạng thái UI. */
    void (*engine_reset)(void *ctx, int line_start);
    /* E122: dời caret sang trái `n` bước SAU phần đã chốt của sự kiện (Math template) — adapter gửi phím Left có
     * keycode thật (R2-166). */
    void (*caret_left)(void *ctx, uint32_t n);
} lc_drive_ops;

/* Id timer tự sửa Mode 2 của session (`textvn_session::assist::TIMER_AUTOFIX`; test_drive ghim). */
#define LC_DRIVE_TIMER_AUTOFIX 2u

/* Đuôi văn bản trước caret adapter tự nhớ (byte UTF-8). */
#define LC_DRIVE_DOC_MAX 1024

typedef struct lc_drive {
    ime_session *session; /* NULL = tắt */
    uint32_t     events;  /* số sự kiện đã đưa (G8: chỉ số đếm) */
    uint32_t     errors;  /* lỗi ABI / tràn bộ đệm (sự kiện bị coi như ForwardKey, không áp gì) */
    /* Mô hình chữ TRƯỚC caret (điều kiện D12 của tự sửa/hoàn tác/Ctrl+Space): surrounding text của
     * IBus/Fcitx5 là BẢN CACHE client gửi TRƯỚC phím (E115) ⇒ adapter ghép: cache mới nhất + mọi commit /
     * phím in được đã forward − mọi lần xoá kể từ đó; gửi session `IME_SEV_SURROUNDING` trước mỗi key-down
     * và timer. Không biết (client không có surrounding / xoá quá đầu) ⇒ không gửi (session fail-safe). */
    char         doc[LC_DRIVE_DOC_MAX];
    size_t       doc_len;
    int          doc_known;
    /* Config đã nạp vào session (mtime/size của config.json) — tách khỏi engine mã cũ: `lc_config_sync`
     * của mã cũ "nuốt" lần đổi tệp nên không dùng được giá trị trả về của nó (E120). */
    long long    cfg_mtime_ns;
    long long    cfg_size;
    int          cfg_seen;
} lc_drive;

/* Kết quả một sự kiện (bit). */
#define LC_DRIVE_EATEN     0x1u /* có IME_SCMD_EAT_KEY */
#define LC_DRIVE_FORWARDED 0x2u /* có IME_SCMD_FORWARD_KEY */
#define LC_DRIVE_ERROR     0x4u /* lỗi ABI / tràn ⇒ adapter coi như forward, KHÔNG có lệnh nào được áp */

/* 1 = session điều khiển (mặc định); 0 khi TEXTVN_SESSION_LEGACY=1 hoặc TEXTVN_SESSION_SHADOW=1 (trừ khi
 * TEXTVN_SESSION_DRIVE=1). */
int  lc_drive_enabled_from_env(void);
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
 * người dùng (`ime_session_style_persist`) — gọi ở chỗ mã cũ gọi `lc_style_persist` (mất focus). Không gọi ⇒
 * session điều khiển mặc định làm mất mọi từ/cặp sửa đã học. */
void lc_drive_style_persist(lc_drive *d);
/* Client vừa gửi surrounding text: `before` = phần TRƯỚC caret (UTF-8). NULL ⇒ không biết. */
void lc_drive_client_surrounding(lc_drive *d, const char *before_utf8, size_t len);
/* Đặt chế độ Việt/Anh từ ngoài phím (state.json, IPC, menu) — session chốt từ đang soạn nếu đổi. */
uint32_t lc_drive_set_vi(lc_drive *d, int vi_on, const lc_drive_ops *ops);

/* Tiện ích dựng sự kiện thường dùng. Key-down/timer tự gửi mô hình chữ trước caret trước. */
uint32_t lc_drive_key(lc_drive *d, int down, uint32_t vk, uint32_t ch, uint32_t mods, uint64_t now_ms,
                      const lc_drive_ops *ops);
uint32_t lc_drive_focus_in(lc_drive *d, const char *app_id, int secure, int terminal, uint32_t field_role,
                           uint32_t engine_caps, const lc_drive_ops *ops);
uint32_t lc_drive_focus_out(lc_drive *d, const lc_drive_ops *ops);
uint32_t lc_drive_surrounding(lc_drive *d, const char *before_utf8, size_t len, const lc_drive_ops *ops);
uint32_t lc_drive_reset(lc_drive *d, uint32_t reset_kind, uint64_t now_ms, const lc_drive_ops *ops);
uint32_t lc_drive_timer(lc_drive *d, uint32_t id, uint64_t now_ms, const lc_drive_ops *ops);

#ifdef __cplusplus
}
#endif

#endif /* TEXTVN_LC_DRIVE_H */
