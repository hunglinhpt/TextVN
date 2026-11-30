/* textvn_ibus_engine.h — TextVN IBus Engine public header
 * SPDX-License-Identifier: GPL-3.0-or-later
 *
 * NGUỒN SỰ THẬT: docs/40-linux/P3-1-ibus.md §2-§6, mô hình preedit: lc_compose.h
 */

#ifndef TEXTVN_IBUS_ENGINE_H
#define TEXTVN_IBUS_ENGINE_H

#include <ibus.h>

#include "textvn_ffi.h"
#include "linux_common.h"
#include "lc_compose.h"
#include "lc_edit_batch.h"
#include "lc_emoji.h"
#include "lc_drive.h"

/* SF-15: số khe timer session (id 1 = dừng gõ, 2 = tự sửa Mode 2; id ≥ khe ⇒ bỏ qua). */
#define TEXTVN_IBUS_DRIVE_TIMERS 8

G_BEGIN_DECLS

#define TEXTVN_TYPE_IBUS_ENGINE (textvn_ibus_engine_get_type())

typedef struct _TextVNIbusEngine TextVNIbusEngine;
typedef struct _TextVNIbusEngineClass TextVNIbusEngineClass;

/* Candidate suggestion for Mode 1 */
typedef struct _TextVNAssistCandidate {
    uint32_t delete_glyphs;
    char     replacement[LC_MAX_SENTENCE_FIX_CHARS];
    char     original_tail[LC_MAX_SENTENCE_FIX_CHARS];
} TextVNAssistCandidate;

/* ibus-daemon tạo MỘT engine object cho mỗi input context. */
struct _TextVNIbusEngine {
    IBusEngine            parent;
    ime_instance         *inst;
    lc_comp               comp;        /* preedit đang mở (len == 0: không composing) */
    lc_config_state       config;      /* mtime config.json đã nạp */
    lc_modifier_toggle    toggle;      /* Ctrl+Shift kiểu UniKey */
    lc_session_shadow     shadow;      /* SF-2: TEXTVN_SESSION_SHADOW=1 (CI/dev) */
    lc_engine_shadow      eshadow;     /* SF-SO 2c: session CÓ engine song song (cùng env) */
    lc_esh_route          esh_route;   /* đường phím hiện tại đi tới session hay nhánh riêng adapter */
    int                   esh_eaten;   /* quyết định compose của phím (-1 = dùng giá trị trả về) */
    gboolean              secure;      /* input purpose password/PIN */
    int                   ctx_enabled; /* ime_context_v1.enabled đã đẩy vào engine */
    gboolean              terminal;    /* ô terminal (input purpose) — không dự đoán/học */
    IBusPropList         *props;
    IBusProperty         *mode_prop;
    IBusProperty         *setup_prop;
    IBusProperty         *diag_prop;

    /* Trợ lý ngữ pháp (AS-060 / P4-6) */
    IBusLookupTable      *lookup_table;
    gboolean              assist_ui_showing;
    /* R2-155: timer "dừng gõ 1 s" (g_timeout_add; 0 = không treo) + cờ vừa tự sửa câu. */
    guint                 assist_idle_id;
    gboolean              assist_autofixed;
    /* R2-134: dòng phụ đang hiện bản xem trước dự đoán ("⇥ phần mềm"). */
    gboolean              preview_showing;
    guint                 assist_candidate_count;
    TextVNAssistCandidate assist_candidates[3];

    /* Single-step undo (AS-050 / R-4) */
    gboolean              assist_undo_valid;
    guint64               assist_undo_timestamp_ms;
    uint32_t              assist_undo_replacement_glyphs;
    char                  assist_undo_original_tail[LC_MAX_SENTENCE_FIX_CHARS];
    char                  assist_undo_replacement[LC_MAX_SENTENCE_FIX_CHARS];

    /* P12: Bộ chọn Emoji nhẹ qua IBusLookupTable (X11 + Wayland) */
    lc_emoji_picker       emoji;

    /* R2-165: chỉnh sửa document của phím đang xử lý — gửi tối đa 1 xoá + 1 commit
     * (text-input-v3/mutter chỉ giữ lệnh cuối mỗi `done`, xem lc_edit_batch.h). */
    lc_edit_batch         edits;
    /* R2-167: preedit chỉ được đóng SAU commit đã gom (commit trước, ẩn preedit sau). */
    gboolean              hide_preedit_after_commit;
    /* R2-171: thời điểm (g_get_monotonic_time, µs) nhấn Enter gần nhất; 0 = không có. */
    gint64                enter_at_us;
    /* SF-15: session điều khiển (TEXTVN_SESSION_DRIVE=1) — `drive.session` NULL = mã cũ. */
    lc_drive              drive;
    guint                 drive_timer[TEXTVN_IBUS_DRIVE_TIMERS]; /* g_source id theo id timer session */
    gboolean              drive_preedit;         /* session đang hiện preedit */
    gboolean              drive_drop_commit;     /* focus-out/reset: daemon tự chốt preedit (PREEDIT_COMMIT) */
    gboolean              drive_vi;              /* chế độ đã đồng bộ vào session */
    gboolean              drive_assist;          /* E125: công tắc Trợ lý (khay) đã đồng bộ vào session */
};

struct _TextVNIbusEngineClass {
    IBusEngineClass parent_class;
};

GType textvn_ibus_engine_get_type(void);

G_END_DECLS

#endif /* TEXTVN_IBUS_ENGINE_H */
