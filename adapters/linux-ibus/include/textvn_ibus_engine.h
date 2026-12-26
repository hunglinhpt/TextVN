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
#include "lc_key_gate.h"

/* SF-15: số khe timer session (id 1 = dừng gõ, 2 = tự sửa Mode 2; id ≥ khe ⇒ bỏ qua). */
#define TEXTVN_IBUS_DRIVE_TIMERS 8

G_BEGIN_DECLS

#define TEXTVN_TYPE_IBUS_ENGINE (textvn_ibus_engine_get_type())

typedef struct _TextVNIbusEngine TextVNIbusEngine;
typedef struct _TextVNIbusEngineClass TextVNIbusEngineClass;

/* ibus-daemon tạo MỘT engine object cho mỗi input context. */
struct _TextVNIbusEngine {
    IBusEngine            parent;
    ime_instance         *inst;        /* chỉ cho nhánh riêng adapter: Bảng Emoji, chuyển mã vùng bôi đen */
    lc_config_state       config;      /* mtime config.json đã nạp */
    gboolean              secure;      /* input purpose password/PIN */
    gboolean              terminal;    /* ô terminal (input purpose) — không dự đoán/học */
    IBusPropList         *props;
    IBusProperty         *mode_prop;
    IBusProperty         *setup_prop;
    IBusProperty         *diag_prop;
    IBusProperty         *emoji_prop; /* EMOJI-6e */

    /* Bảng gợi ý Trợ lý do session phát (`drive_op_assist_show`). */
    IBusLookupTable      *lookup_table;
    gboolean              assist_ui_showing;
    /* EMOJI-6c: bảng emoji inline (gõ ':') đang hiện qua lookup table. */
    gboolean              emoji_inline_showing;
    /* R2-134: dòng phụ đang hiện chữ mờ của session ("⇥ phần mềm"). */
    gboolean              preview_showing;
    guint                 assist_candidate_count;

    /* P12: Bộ chọn Emoji nhẹ qua IBusLookupTable (X11 + Wayland) */
    lc_emoji_picker       emoji;

    /* R2-165: chỉnh sửa document của phím đang xử lý — gửi tối đa 1 xoá + 1 commit
     * (text-input-v3/mutter chỉ giữ lệnh cuối mỗi `done`, xem lc_edit_batch.h). */
    lc_edit_batch         edits;
    /* R2-167: preedit chỉ được đóng SAU commit đã gom (commit trước, ẩn preedit sau). */
    gboolean              hide_preedit_after_commit;
    /* SF-15 / SF-23a: session điều khiển mọi phím — `drive.session` NULL ⇒ phím đi thẳng (fail-open). */
    lc_drive              drive;
    guint                 drive_timer[TEXTVN_IBUS_DRIVE_TIMERS]; /* g_source id theo id timer session */
    gboolean              drive_preedit;         /* session đang hiện preedit */
    gboolean              drive_drop_commit;     /* focus-out/reset: daemon tự chốt preedit (PREEDIT_COMMIT) */
    gboolean              drive_vi;              /* chế độ đã đồng bộ vào session */
    /* E246: chữ tới sát sau phím vừa trả cho ứng dụng thì giữ lại một nhịp (lc_key_gate.h). */
    lc_key_gate           gate;
    guint                 gate_timer;
    gboolean              unfocused;             /* đã mất focus (mặc định coi như đang có) */
    guint gate_outs; /* E246: số focus-out từ lúc bắt đầu giữ phím */
    gboolean              drive_assist;          /* E125: công tắc Trợ lý (khay) đã đồng bộ vào session */
};

struct _TextVNIbusEngineClass {
    IBusEngineClass parent_class;
};

GType textvn_ibus_engine_get_type(void);

G_END_DECLS

#endif /* TEXTVN_IBUS_ENGINE_H */
