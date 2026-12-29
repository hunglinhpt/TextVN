/* engine.c — IBusEngine của TextVN
 * SPDX-License-Identifier: GPL-3.0-or-later
 *
 * SF-23a: `textvn-session` điều khiển MỌI phím (lc_drive — luật gõ, composition, phím chuyển, chữ mờ, Trợ lý ở
 * session, G22); adapter chỉ thực thi lệnh session bằng API IBus (preedit/commit/xoá/forward/bảng gợi ý/timer) và
 * giữ hai nhánh riêng chưa vào session: Bảng Emoji (P12) và chuyển mã vùng bôi đen (OP-007). Mã cũ
 * (công tắc môi trường chọn mã cũ, bóng SF-2/SF-SO) đã bỏ sau một bản ở mặc định session (0.2.99–0.2.100).
 * Session không dựng được ⇒ phím đi thẳng app (fail-open).
 *
 * Trạng thái VN/EN nằm ở ~/.config/TextVN/state.json (như tray Windows): nhớ qua lần
 * khởi động sau, và bảng cài đặt đổi được khi IME đang chạy. Tắt VN nhưng bật
 * "Gõ tắt cả khi tắt tiếng Việt" → phím vẫn qua engine (passthrough) để bung gõ tắt.
 *
 * Commit-before-hide (B2): preedit gửi với IBUS_ENGINE_PREEDIT_COMMIT nên ibus-daemon
 * commit nó khi client reset / mất focus; engine chỉ quên từ ở các sự kiện đó.
 * Các commit chủ động (ranh giới từ, chord, tắt VN, disable) do engine làm.
 * Không reset theo set_surrounding_text: app báo caret mới sau MỖI lần commit, bản
 * cũ reset engine ở đó nên không bao giờ biến đổi được chữ (không gõ được tiếng Việt).
 */

#include "engine.h"
#include "keymap.h"

#include "lc_assist_text.h"
#include "ui_strings_generated.h"

#include <stdlib.h>
#include <string.h>

G_DEFINE_TYPE(TextVNIbusEngine, textvn_ibus_engine, IBUS_TYPE_ENGINE)

/* Trạng thái VN/EN dùng chung cho mọi input context của process (như UniKey). */
static gboolean        s_vi_enabled = TRUE;
static gboolean        s_state_loaded = FALSE;
static lc_config_state s_state_watch;
static lc_ipc_client  *s_ipc = NULL;
static uint32_t       s_global_seq_seen = 0; /* BUG-03: seq "*" da tieu thu */
static int            s_base_vi = TRUE;  /* C4: trang thai tu state.json/broadcast "*" */

/* Trạng thái Assist cấp tiến trình (AS-060 / P4-6) */
static gboolean        s_assist_enabled = FALSE;
static gboolean        s_assist_state_loaded = FALSE;
static lc_config_state s_assist_state_watch;
static uint32_t        s_assist_seq_seen = 0;
static int             s_base_assist = FALSE;

#define PROP_MODE  "TextVN.InputMode"
#define PROP_SETUP "TextVN.Setup"
#define PROP_DIAG  "TextVN.Diagnose"
#define PROP_EMOJI "TextVN.EmojiBrowser"  /* EMOJI-6e */

/* ---- Tiện ích text ---- */

static void flush_edits(TextVNIbusEngine *self);
/* SF-15 (định nghĩa ở khối "session điều khiển"). */
static void drive_cancel_all_timers(TextVNIbusEngine *self);
static void gate_clear(TextVNIbusEngine *self);
static gboolean adapter_hotkey_key(TextVNIbusEngine *self, guint keyval, guint state);

/* Ẩn preedit (preedit mới do session vẽ qua `drive_op_preedit`). */
static void hide_preedit(TextVNIbusEngine *self) {
    IBusEngine *engine = (IBusEngine *)self;
    ibus_engine_hide_preedit_text(engine);
    ibus_engine_update_preedit_text(engine, ibus_text_new_from_static_string(""), 0, FALSE);
}

/* ---- R2-165: mỗi phím gửi tối đa 1 xoá + 1 commit (lc_edit_batch.h) ----
 *
 * Mọi xoá-trước-caret và commit đi qua 3 hàm dưới. Đang trong một phím (batch active) thì
 * gom lại; hết phím (`edits_end`) gửi đúng MỘT `delete_surrounding_text` rồi MỘT
 * `commit_text`. Ngoài phím (focus/reset/timer) gửi thẳng như cũ. Trước khi làm việc phụ
 * thuộc thứ tự trên dây (forward phím, vẽ preedit mới, xoá vùng bôi đen) phải `flush_edits`. */
static void send_edits_now(TextVNIbusEngine *self, uint32_t del, const char *text, size_t len) {
    IBusEngine *engine = (IBusEngine *)self;
    if (del > 0) ibus_engine_delete_surrounding_text(engine, -(gint)del, del);
    if (len > 0) {
        gchar *s = g_strndup(text, len);
        ibus_engine_commit_text(engine, ibus_text_new_from_string(s));
        g_free(s);
    }
}

/* R2-167 (ibus-bamboo#574/#589, PR#581): commit TRƯỚC rồi mới đóng preedit. Đóng preedit
 * trước ⇒ Chrome/Electron coi là huỷ composition rồi chèn chữ mới riêng ⇒ editor React
 * (Messenger, Instagram, GitHub) lặp lại từ cuối sau Enter hoặc đẩy từ lên đầu câu. */
static void settle_preedit_after_commit(TextVNIbusEngine *self) {
    if (!self->hide_preedit_after_commit) return;
    self->hide_preedit_after_commit = FALSE;
    hide_preedit(self);
}

static void flush_edits(TextVNIbusEngine *self) {
    uint32_t del = 0;
    const char *text = NULL;
    size_t len = 0;
    if (lc_edit_batch_take(&self->edits, &del, &text, &len)) send_edits_now(self, del, text, len);
    settle_preedit_after_commit(self);
}

static void edits_begin(TextVNIbusEngine *self) {
    lc_edit_batch_begin(&self->edits);
}

static void edits_end(TextVNIbusEngine *self) {
    uint32_t del = 0;
    const char *text = NULL;
    size_t len = 0;
    if (lc_edit_batch_end(&self->edits, &del, &text, &len)) send_edits_now(self, del, text, len);
    if (!lc_edit_batch_active(&self->edits)) settle_preedit_after_commit(self);
}

/* Xoá `n` ký tự Unicode trước caret (đã kiểm IBUS_CAP_SURROUNDING_TEXT ở caller). */
static void send_delete_before(TextVNIbusEngine *self, uint32_t n) {
    if (n == 0) return;
    if (lc_edit_batch_active(&self->edits)) {
        lc_edit_batch_delete(&self->edits, n);
        return;
    }
    ibus_engine_delete_surrounding_text((IBusEngine *)self, -(gint)n, n);
}

static void send_commit_utf8(TextVNIbusEngine *self, const char *utf8) {
    if (!utf8 || !utf8[0]) return;
    const size_t len = strlen(utf8);
    if (lc_edit_batch_commit(&self->edits, utf8, len)) return;
    /* Không gom (ngoài phím) hoặc hết chỗ: giữ thứ tự — gửi phần đã gom trước. */
    flush_edits(self);
    ibus_engine_commit_text((IBusEngine *)self, ibus_text_new_from_string(utf8));
}

/* Ẩn giao diện gợi ý Mode 1 */
static void drive_op_emoji_inline_hide(void *ctx);

static void clear_assist_ui(TextVNIbusEngine *self) {
    drive_op_emoji_inline_hide(self);
    if (!self->assist_ui_showing) return;
    self->assist_ui_showing = FALSE;
    self->assist_candidate_count = 0;
    self->emoji_inline_showing = FALSE;
    IBusEngine *engine = (IBusEngine *)self;
    if (self->lookup_table) {
        ibus_lookup_table_clear(self->lookup_table);
        ibus_engine_hide_lookup_table(engine);
    }
    ibus_engine_hide_auxiliary_text(engine);
}

/* BRAND-1: tên TextVN màu xám ở dòng phụ trên danh sách gợi ý của Trợ lý, để biết bảng này của TextVN (bảng do IBus vẽ,
 * không nhận ảnh; panel không hỗ trợ màu thì hiện chữ thường). */
static void show_brand(IBusEngine *engine) {
    IBusText *text = ibus_text_new_from_static_string(LC_BRAND_NAME);
    ibus_text_append_attribute(text, IBUS_ATTR_TYPE_FOREGROUND, LC_BRAND_RGB, 0,
                               (gint)ibus_text_get_length(text));
    ibus_engine_update_auxiliary_text(engine, text, TRUE);
}

/* P12: ẩn/vẽ Bảng chọn Emoji nhẹ qua IBusLookupTable (chạy mượt X11 + Wayland). */
static void hide_emoji_ui(TextVNIbusEngine *self) {
    if (!self->emoji.active) return;
    lc_emoji_close(&self->emoji);
    IBusEngine *engine = (IBusEngine *)self;
    if (self->lookup_table) {
        ibus_lookup_table_clear(self->lookup_table);
        ibus_engine_hide_lookup_table(engine);
    }
    ibus_engine_hide_auxiliary_text(engine);
}

static void render_emoji_ui(TextVNIbusEngine *self) {
    IBusEngine *engine = (IBusEngine *)self;
    if (!self->emoji.active) return;
    if (!self->lookup_table) {
        self->lookup_table = ibus_lookup_table_new(LC_EMOJI_PAGE_SIZE, 0, TRUE, TRUE);
        g_object_ref_sink(self->lookup_table);
    }
    ibus_lookup_table_set_page_size(self->lookup_table, LC_EMOJI_PAGE_SIZE);
    ibus_lookup_table_clear(self->lookup_table);

    size_t page_start = (self->emoji.selected / LC_EMOJI_PAGE_SIZE) * LC_EMOJI_PAGE_SIZE;
    size_t page_end = page_start + LC_EMOJI_PAGE_SIZE;
    if (page_end > self->emoji.count) page_end = self->emoji.count;
    for (size_t i = page_start; i < page_end; i++) {
        char label[96];
        g_snprintf(label, sizeof(label), "%s :%s:",
                   self->emoji.items[i].glyph, self->emoji.items[i].shortcode);
        ibus_lookup_table_append_candidate(self->lookup_table, ibus_text_new_from_string(label));
    }
    if (page_end > page_start) {
        ibus_lookup_table_set_cursor_pos(self->lookup_table,
                                         (guint)(self->emoji.selected - page_start));
        ibus_engine_update_lookup_table(engine, self->lookup_table, TRUE);
    } else {
        ibus_engine_hide_lookup_table(engine);
    }
    char aux[256];
    lc_emoji_format_aux(&self->emoji, aux, sizeof(aux));
    ibus_engine_update_auxiliary_text(engine, ibus_text_new_from_string(aux), TRUE);
}

/* R2-134: ẩn bản xem trước dự đoán (dòng phụ) nếu đang hiện. */
static void hide_preview(TextVNIbusEngine *self) {
    if (!self->preview_showing) return;
    self->preview_showing = FALSE;
    if (self->assist_ui_showing) {
        show_brand((IBusEngine *)self); /* dòng phụ trở lại tên TextVN của bảng đang hiện */
    } else {
        ibus_engine_hide_auxiliary_text((IBusEngine *)self);
    }
}

/* ---- Trạng thái VN/EN ---- */

static void update_mode_prop(TextVNIbusEngine *self) {
    if (!self->mode_prop) return;
    ibus_property_set_label(self->mode_prop,
                            ibus_text_new_from_static_string(s_vi_enabled ? "VN" : "EN"));
    ibus_property_set_symbol(self->mode_prop,
                             ibus_text_new_from_static_string(s_vi_enabled ? "V" : "E"));
    ibus_property_set_icon(self->mode_prop, s_vi_enabled ? "textvn_v" : "textvn_e");
    ibus_engine_update_property((IBusEngine *)self, self->mode_prop);
}

static void set_vietnamese(TextVNIbusEngine *self, gboolean on, gboolean persist) {
    if (on == s_vi_enabled) return;
    s_vi_enabled = on;
    if (persist) {
        /* R2-107: phím chuyển/menu là công tắc TOÀN CỤC → cập nhật cả base (C4). Lần
         * ghi state.json dưới đây bị lc_state_sync "hấp thụ" nên sync_state không bao
         * giờ thấy nó; thiếu dòng này, lần focus kế tiếp gán s_vi_enabled = base CŨ —
         * đổi V/E rồi chuyển cửa sổ là bị lật lại. */
        s_base_vi = on;
        lc_state_write_enabled(NULL, on ? 1 : 0);
        int ignored = on;
        lc_state_sync(&s_state_watch, NULL, &ignored); /* hấp thụ lần ghi của chính mình */
    }
    if (s_ipc) lc_ipc_client_toggle_vi_en(s_ipc, "*", on ? 1 : 0);
    update_mode_prop(self);
}

/* Bảng cài đặt vừa đổi state.json → theo ngay (một stat mỗi lần gọi). */
/* Vong 13 (BUG-03): tieu thu broadcast toan cuc "*" cua tray — ap dung dung
 * MOT lan moi su kien (so sanh seq, khong sticky de tranh xung dot voi kenh
 * state.json). Poll chi chay tai init/focus, khong tren duong phim. */
static void consume_global_ipc(void) {
    if (!s_ipc) return;
    lc_ipc_client_poll(s_ipc);
    int g = 0;
    uint32_t seq = 0;
    if (lc_ipc_client_get_global_override(s_ipc, &g, &seq) && seq != s_global_seq_seen) {
        s_global_seq_seen = seq;
        s_base_vi = g ? TRUE : FALSE; /* C4: broadcast "*" = base */
        s_vi_enabled = g ? TRUE : FALSE;
    }
}

static void sync_state(TextVNIbusEngine *self) {
    if (!s_state_loaded) {
        s_vi_enabled = lc_state_read_enabled(NULL, 1) ? TRUE : FALSE;
        s_state_loaded = TRUE;
    }
    int enabled = s_vi_enabled;
    if (lc_state_sync(&s_state_watch, NULL, &enabled)) {
        s_base_vi = enabled ? TRUE : FALSE; /* C4: file = nguon cua base */
        set_vietnamese(self, enabled ? TRUE : FALSE, FALSE);
    }
}

static void consume_assist_ipc(void) {
    if (!s_ipc) return;
    int a = 0;
    uint32_t seq = 0;
    if (lc_ipc_client_get_assist_override(s_ipc, &a, &seq) && seq != s_assist_seq_seen) {
        s_assist_seq_seen = seq;
        s_base_assist = (a != 0);
        s_assist_enabled = (a != 0);
    }
}

static void sync_assist_state(TextVNIbusEngine *self) {
    (void)self;
    if (!s_assist_state_loaded) {
        s_assist_enabled = lc_state_read_assist_enabled(NULL, 1) ? TRUE : FALSE;
        s_base_assist = s_assist_enabled;
        s_assist_state_loaded = TRUE;
    }
    int enabled = s_assist_enabled ? 1 : 0;
    if (lc_state_sync_assist(&s_assist_state_watch, NULL, &enabled)) {
        s_base_assist = (enabled != 0);
        s_assist_enabled = (enabled != 0);
    }
}

/* OP-007 (P5 §7.4) · R2-139: Ctrl+Shift+F9 — chuyển mã vùng bôi đen (như
 * Windows/macOS). IBus surrounding text là BẢN CACHE client đẩy lên TRƯỚC
 * phím (xem text_before_caret_matches) ⇒ selection có thể stale (RL5/B7);
 * đọc/xoá/commit đi qua `lc_selection_slice` để slice luôn nằm trên ranh
 * giới ký tự. Trần 64 000 ký tự — `selection_check::MAX_TRANSCODE_CHARS`
 * của Windows.
 *
 * cursor/anchor đếm theo KÝ TỰ Unicode; anchor == cursor khi không có
 * selection; selection = đoạn [min, max).
 *
 * Không selection / trần vượt / UTF-8 lỗi ⇒ KHÔNG làm gì và KHÔNG nuốt phím
 * (fail-open: F9 tới app — khác Windows 1 nhí vì API IBus đồng bộ, không có
 * RequestEditSession async). Đọc được selection mà không đổi gì ⇒ không ghi
 * document nhưng VẪN nuốt (khớp "đã xử lý đường convert"). Cache stale của
 * IBus ⇒ phần xoá có thể lệch — chấp nhận theo chính sách RL5/B7 như đường
 * assist (đặt ở comment delete_surrounding_text dùng chung). */
#define TRANSCODE_MAX_CHARS 64000u

static gboolean perform_selection_convert(TextVNIbusEngine *self) {
    IBusEngine *engine = (IBusEngine *)self;
    if (!self || !self->inst) return FALSE;
    if (!(engine->client_capabilities & IBUS_CAP_SURROUNDING_TEXT)) return FALSE;
    /* S3 + E64: ô mật khẩu / terminal — không đọc hay xoá surrounding text trong terminal. */
    if (self->secure || self->terminal) return FALSE;

    /* Chụp MỘT lần surrounding: text/cursor/anchor phải cùng chụp. */
    IBusText *text = NULL;
    guint cursor_pos = 0;
    guint anchor_pos = 0;
    ibus_engine_get_surrounding_text(engine, &text, &cursor_pos, &anchor_pos);
    if (!text) return FALSE;
    /* ibus_text_get_text trả con trỏ NỘI BỘ (không copy, không free) —
     * `text` là REF transfer-full (ibusengine.c: `g_object_ref(priv->...)`)
     * ⇒ MỌI exit path sau get phải `g_object_unref(text)` (trừ khi chưa ref). */
    const gchar *str = ibus_text_get_text(text);
    if (!str) {
        g_object_unref(text);
        return FALSE;
    }

    lc_selection_info info;
    if (!lc_selection_slice(str, cursor_pos, anchor_pos, TRANSCODE_MAX_CHARS, &info)) {
        g_object_unref(text);
        return FALSE; /* không selection / trần / UTF-8 lỗi */
    }
    const char *sel = str + info.start_byte;

    /* FFI ime_convert_selection: UTF-8 vào/ra; cap 2× đầu vào + 32 (khớp
     * CoreBridge Swift — đầu ra không dài hơn đáng kể); 0 = không đổi /
     * không fit. */
    size_t cap = info.byte_len * 2 + 32;
    char *out = g_malloc(cap);
    const int n = ime_convert_selection(self->inst, sel, info.byte_len, out, cap);
    if (n <= 0 || (size_t)n >= cap) {
        g_free(out);
        g_object_unref(text);
        return TRUE; /* không đổi gì — nuốt phím nhưng không ghi document */
    }
    out[n] = '\0';
    if ((size_t)n == info.byte_len && memcmp(out, sel, info.byte_len) == 0) {
        g_free(out);
        g_object_unref(text);
        return TRUE; /* không đổi gì */
    }
    /* Không còn dùng `str`/`sel` — hạ ref TRƯỚC khi sửa document. */
    g_object_unref(text);

    /* Xoá selection: offset từ caret (âm nếu bắt đầu TRƯỚC caret) — parity
     * `delete_surrounding_text` của đường assist; rồi commit bản mới. */
    /* R2-165: vùng bôi đen có thể nằm SAU caret — không gom được; gửi phần đã gom trước
     * (từ vừa chốt) rồi mới xoá + commit (đúng thứ tự cũ). */
    flush_edits(self);
    ibus_engine_delete_surrounding_text(engine, (gint)info.del_offset, (guint)info.char_len);
    ibus_engine_commit_text(engine, ibus_text_new_from_string(out));
    g_free(out);
    /* Document đã đổi: buffer câu của engine (Emoji/chuyển mã) không còn đúng. */
    ime_reset(self->inst);
    return TRUE;
}

/* SEL-4a (P0-9 §3): Ctrl+Shift+F7 — kiểm tra & sửa toàn bộ vùng bôi đen qua SEL-1 C ABI. */
static gboolean perform_selection_check(TextVNIbusEngine *self) {
    IBusEngine *engine = (IBusEngine *)self;
    if (!self || !self->inst || !s_assist_enabled ||
        self->config.assist_mode == LC_ASSIST_MODE_OFF) {
        return FALSE;
    }
    if (!(engine->client_capabilities & IBUS_CAP_SURROUNDING_TEXT)) return FALSE;
    if (self->secure || self->terminal) return FALSE;

    IBusText *text = NULL;
    guint cursor_pos = 0;
    guint anchor_pos = 0;
    ibus_engine_get_surrounding_text(engine, &text, &cursor_pos, &anchor_pos);
    if (!text) return FALSE;
    const gchar *str = ibus_text_get_text(text);
    if (!str) {
        g_object_unref(text);
        return FALSE;
    }

    lc_selection_info info;
    if (!lc_selection_slice(str, cursor_pos, anchor_pos, IME_DOCUMENT_MAX_CHARS, &info)) {
        g_object_unref(text);
        return FALSE;
    }

    char *fixed = NULL;
    size_t fixed_len = 0;
    uint64_t fixes = 0;
    const int auto_cap = lc_assist_auto_capitalize_enabled(&self->config);
    const int changed = lc_document_fix_selection_counted(self->inst, str + info.start_byte,
                                                          info.byte_len, auto_cap, &fixed,
                                                          &fixed_len, &fixes);
    g_object_unref(text);
    if (!changed || !fixed) {
        return TRUE; /* đọc được selection nhưng không có sửa hợp lệ — nuốt F7 */
    }

    flush_edits(self);
    ibus_engine_delete_surrounding_text(engine, (gint)info.del_offset, (guint)info.char_len);
    ibus_engine_commit_text(engine, ibus_text_new_from_string(fixed));
    free(fixed);
    /* SEL-5b (G19a): đếm lỗi đã sửa vào engine của SESSION (engine duy nhất được lưu qua
     * ime_session_style_persist — cùng lớp E142). */
    if (fixes > 0 && self->drive.session) {
        (void)ime_session_note_sel_fixes(self->drive.session, fixes);
    }
    ime_reset(self->inst);
    return TRUE;
}


/* Mở bảng điều khiển (textvn-settings cạnh bản cài / trong PATH), tùy chọn truyền cờ (vd --diagnose). */
static void launch_settings_arg(const gchar *extra_arg) {
    gchar *exe = g_file_read_link("/proc/self/exe", NULL);
    gchar *dir = exe ? g_path_get_dirname(exe) : NULL;
    char path[1024];
    if (lc_find_settings_binary(path, sizeof(path), dir) == 0) {
        gchar *argv[3] = {path, (gchar *)extra_arg, NULL};
        GError *err = NULL;
        /* Không DO_NOT_REAP: GLib tự thu dọn tiến trình con (không để zombie). */
        if (!g_spawn_async(NULL, argv, NULL, G_SPAWN_DEFAULT, NULL, NULL, NULL, &err)) {
            lc_log(LC_LOG_WARN, "IBus", "cannot launch textvn-settings");
            g_clear_error(&err);
        }
    } else {
        lc_log(LC_LOG_WARN, "IBus", "textvn-settings not found");
    }
    g_free(dir);
    g_free(exe);
}

/* ---- GObject ---- */

static void textvn_ibus_engine_init(TextVNIbusEngine *self) {
    memset(&self->config, 0, sizeof(self->config));
    /* Vong 26/28: fresh-install (chưa có config) -> HIGHLIGHT — struct zeroed
     * là OFF trước đây, lệch mặc định 3 nen tang. */
    self->config.assist_mode = LC_ASSIST_MODE_HIGHLIGHT;
    self->secure = FALSE;
    self->inst = NULL;
    if (ime_instance_new(NULL, 0, &self->inst) != IME_OK || !self->inst) {
        lc_log(LC_LOG_ERROR, "IBus", "ime_instance_new failed; engine fail-open");
        self->inst = NULL;
    }
    lc_config_sync(self->inst, &self->config, NULL);
    if (!s_ipc) s_ipc = lc_ipc_client_new("ibus", NULL);
    consume_global_ipc();
    if (!s_state_loaded) {
        s_vi_enabled = lc_state_read_enabled(NULL, 1) ? TRUE : FALSE;
        s_state_loaded = TRUE;
    }

    self->props = ibus_prop_list_new();
    g_object_ref_sink(self->props);
    self->mode_prop = ibus_property_new(PROP_MODE, PROP_TYPE_NORMAL,
                                        ibus_text_new_from_static_string("VN"), "textvn_v",
                                        ibus_text_new_from_static_string(TV_UI_MENU_TOGGLE_TIP_LINUX),
                                        TRUE, TRUE, PROP_STATE_UNCHECKED, NULL);
    g_object_ref_sink(self->mode_prop);
    ibus_prop_list_append(self->props, self->mode_prop);
    self->setup_prop = ibus_property_new(PROP_SETUP, PROP_TYPE_NORMAL,
                                         ibus_text_new_from_static_string(TV_UI_MENU_SETTINGS_LINUX),
                                         "preferences-system",
                                         ibus_text_new_from_static_string(TV_UI_TIP_SETTINGS_LINUX),
                                         TRUE, TRUE, PROP_STATE_UNCHECKED, NULL);
    g_object_ref_sink(self->setup_prop);
    ibus_prop_list_append(self->props, self->setup_prop);
    self->diag_prop = ibus_property_new(PROP_DIAG, PROP_TYPE_NORMAL,
                                        ibus_text_new_from_static_string(TV_UI_MENU_DIAG_DOTS),
                                        "dialog-information",
                                        ibus_text_new_from_static_string(TV_UI_TIP_DIAG),
                                        TRUE, TRUE, PROP_STATE_UNCHECKED, NULL);
    g_object_ref_sink(self->diag_prop);
    ibus_prop_list_append(self->props, self->diag_prop);
    /* EMOJI-6e: mục "Bảng Emoji đầy đủ" trong menu IBus property. */
    self->emoji_prop = ibus_property_new(PROP_EMOJI, PROP_TYPE_NORMAL,
                                         ibus_text_new_from_static_string(TV_UI_MENU_EMOJI_BROWSER),
                                         "face-smile",
                                         ibus_text_new_from_static_string(TV_UI_TIP_EMOJI_BROWSER_LINUX),
                                         TRUE, TRUE, PROP_STATE_UNCHECKED, NULL);
    g_object_ref_sink(self->emoji_prop);
    ibus_prop_list_append(self->props, self->emoji_prop);

    /* Trợ lý ngữ pháp (AS-060 / P4-6) */
    self->lookup_table = ibus_lookup_table_new(3, 0, TRUE, TRUE);
    ibus_lookup_table_set_orientation(self->lookup_table, IBUS_ORIENTATION_VERTICAL);
    g_object_ref_sink(self->lookup_table);
    self->assist_ui_showing = FALSE;
    self->assist_candidate_count = 0;
    self->emoji_inline_showing = FALSE;
    sync_assist_state(self);
    consume_assist_ipc();

    /* SF-15c / SF-23a: session điều khiển mọi phím (mã cũ đã bỏ). */
    memset(&self->drive, 0, sizeof(self->drive));
    memset(self->drive_timer, 0, sizeof(self->drive_timer));
    lc_key_gate_clear(&self->gate);
    self->gate_timer = 0;
    self->unfocused = FALSE;
    self->gate_outs = 0;
    self->drive_preedit = FALSE;
    self->drive_drop_commit = FALSE;
    self->drive_vi = TRUE;
    if (lc_drive_init_from_config_file(&self->drive, lc_drive_caps(1, 1)) == 0) {
        self->drive_vi = s_vi_enabled;
        (void)lc_drive_set_vi(&self->drive, s_vi_enabled ? 1 : 0, NULL);
        self->drive_assist = s_assist_enabled;
        (void)lc_drive_set_assist(&self->drive, s_assist_enabled ? 1 : 0, NULL); /* E125 */
        lc_log(LC_LOG_INFO, "IBus", "SF-15: session drives");
    } else {
        lc_log(LC_LOG_ERROR, "IBus", "session init failed; keys pass through (fail-open)");
    }
}

static void textvn_ibus_engine_finalize(GObject *object) {
    TextVNIbusEngine *self = (TextVNIbusEngine *)object;
    gate_clear(self);
    drive_cancel_all_timers(self);
    lc_drive_free(&self->drive);
    clear_assist_ui(self);
    if (self->lookup_table) {
        g_clear_object(&self->lookup_table);
    }
    if (self->inst) {
        ime_instance_free(self->inst);
        self->inst = NULL;
    }
    g_clear_object(&self->mode_prop);
    g_clear_object(&self->setup_prop);
    g_clear_object(&self->diag_prop);
    g_clear_object(&self->props);
    G_OBJECT_CLASS(textvn_ibus_engine_parent_class)->finalize(object);
}

/* ---- SF-15: session điều khiển (lc_drive — G22) ----
 *
 * Mọi quyết định gõ/commit/xoá/ăn phím/chữ mờ/Trợ lý/timer/chế độ đến từ `textvn-session`; phần dưới chỉ
 * đổi lệnh thành API IBus (năng lực OS) và đưa sự kiện IBus vào session. Bảng Emoji và chuyển mã vùng bôi
 * đen (Ctrl+Shift+F9) vẫn là nhánh riêng của adapter (chưa vào session) — chốt từ session trước khi chạy. */

static uint64_t drive_now_ms(void) {
    return (uint64_t)(g_get_monotonic_time() / 1000);
}

static void drive_op_preedit(void *ctx, const char *utf8, size_t len, uint32_t cursor_utf16) {
    TextVNIbusEngine *self = (TextVNIbusEngine *)ctx;
    IBusEngine *engine = (IBusEngine *)self;
    if (len == 0) {
        self->drive_preedit = FALSE;
        /* R2-167: lệnh session luôn đặt commit TRƯỚC ẩn preedit; trong phím, ẩn sau khi gửi lô. */
        if (lc_edit_batch_active(&self->edits)) {
            self->hide_preedit_after_commit = TRUE;
        } else {
            hide_preedit(self);
        }
        return;
    }
    flush_edits(self); /* R2-165: preedit mới tới sau phần commit đã gom */
    gchar *s = g_strndup(utf8, len);
    IBusText *t = ibus_text_new_from_string(s);
    glong chars = g_utf8_strlen(s, -1);
    g_free(s);
    guint cursor = cursor_utf16 < (uint32_t)chars ? (guint)cursor_utf16 : (guint)chars;
    self->drive_preedit = TRUE;
    self->hide_preedit_after_commit = FALSE;
    ibus_engine_update_preedit_text_with_mode(engine, t, cursor, TRUE, IBUS_ENGINE_PREEDIT_COMMIT);
}

static void drive_op_retract(void *ctx) {
    TextVNIbusEngine *self = (TextVNIbusEngine *)ctx;
    self->drive_preedit = FALSE;
    hide_preedit(self);
}

static void drive_op_commit(void *ctx, const char *utf8, size_t len) {
    TextVNIbusEngine *self = (TextVNIbusEngine *)ctx;
    /* Focus-out/reset của toolkit: ibus-daemon tự chốt preedit (PREEDIT_COMMIT) — chốt thêm ⇒ lặp chữ. */
    if (self->drive_drop_commit || len == 0) return;
    gchar *s = g_strndup(utf8, len);
    send_commit_utf8(self, s);
    g_free(s);
}

static void drive_op_delete(void *ctx, uint32_t chars) {
    send_delete_before((TextVNIbusEngine *)ctx, chars);
}

static void drive_op_ghost(void *ctx, const char *utf8, size_t len, int after_keyup) {
    TextVNIbusEngine *self = (TextVNIbusEngine *)ctx;
    (void)after_keyup; /* dòng phụ IBus không vướng thứ tự key-up */
    char ghost[512];
    char label[540];
    if (len == 0 || len >= sizeof(ghost)) {
        hide_preview(self);
        return;
    }
    memcpy(ghost, utf8, len);
    ghost[len] = '\0';
    /* Cổng đã do session quyết (ghost rỗng khi bị chặn) ⇒ gates = 0, chỉ dựng nhãn "⇥ …". */
    if (!lc_preview_label_gated(ghost, 0, label, sizeof(label))) {
        hide_preview(self);
        return;
    }
    ibus_engine_update_auxiliary_text((IBusEngine *)self, ibus_text_new_from_string(label), TRUE);
    self->preview_showing = TRUE;
}

static void drive_op_assist_show(void *ctx, const char *items, size_t len, uint32_t count) {
    TextVNIbusEngine *self = (TextVNIbusEngine *)ctx;
    IBusEngine *engine = (IBusEngine *)self;
    if (!self->lookup_table) return;
    hide_preview(self);
    drive_op_emoji_inline_hide(self);
    ibus_lookup_table_clear(self->lookup_table);
    ibus_lookup_table_set_page_size(self->lookup_table, 3);
    guint shown = 0;
    size_t i = 0;
    while (i < len && shown < count && shown < 3) {
        size_t end = i;
        while (end < len && items[end] != '\n') end++;
        size_t tab = i;
        while (tab < end && items[tab] != '\t') tab++;
        gchar *label = g_strndup(items + i, tab - i);
        ibus_lookup_table_append_candidate(self->lookup_table, ibus_text_new_from_string(label));
        g_free(label);
        shown++;
        i = end + 1;
    }
    if (shown == 0) {
        clear_assist_ui(self);
        return;
    }
    self->assist_ui_showing = TRUE;
    self->assist_candidate_count = shown;
    show_brand(engine);
    ibus_engine_update_lookup_table(engine, self->lookup_table, TRUE);
}

static void drive_op_assist_hide(void *ctx) {
    clear_assist_ui((TextVNIbusEngine *)ctx);
}

static const lc_drive_ops *drive_ops(TextVNIbusEngine *self);

/* EMOJI-6c (REVIEW CHAN-2): hiện bảng emoji inline qua LOOKUP TABLE DỌC native
 * (bố cục đồng nhất Windows/macOS; session đã nuốt ↑↓/Enter/Tab/Esc và phím số nên
 * không xung; chuột click ứng viên => IME_SEV_EMOJI_ACCEPT ở candidate_clicked_inner).
 * Chuỗi vào: "glyph<US>shortcode" cách nhau '<RS>'. */
#define EMOJI_INLINE_RS 0x1E
#define EMOJI_INLINE_US 0x1F
#define EMOJI_INLINE_MAX 9u

static void drive_op_emoji_inline_show(void *ctx, const char *items, size_t len, uint32_t sel) {
    TextVNIbusEngine *self = (TextVNIbusEngine *)ctx;
    IBusEngine *engine = (IBusEngine *)self;
    if (!self->lookup_table) return;
    clear_assist_ui(self);
    hide_preview(self);
    ibus_lookup_table_clear(self->lookup_table);
    ibus_lookup_table_set_page_size(self->lookup_table, EMOJI_INLINE_MAX);
    ibus_lookup_table_set_orientation(self->lookup_table, IBUS_ORIENTATION_VERTICAL);
    guint shown = 0;
    size_t i = 0;
    while (i < len && shown < EMOJI_INLINE_MAX) {
        size_t end = i;
        while (end < len && (unsigned char)items[end] != EMOJI_INLINE_RS) end++;
        size_t us = i;
        while (us < end && (unsigned char)items[us] != EMOJI_INLINE_US) us++;
        if (us > i && us < end) {
            gchar *glyph = g_strndup(items + i, us - i);
            /* EMOJI-6f: shortcode rỗng = dòng cuối "Mở bảng emoji đầy đủ" (nhãn chung `TV_UI_EMOJI_INLINE_MORE`). */
            gchar *label;
            if (end - us - 1 == 0) {
                label = g_strconcat(glyph, "  ", TV_UI_EMOJI_INLINE_MORE, NULL);
            } else {
                gchar *sc = g_strndup(items + us + 1, end - us - 1);
                /* MATH-3: nhãn Math (`\alpha`...) không bọc `:...:`. */
                if (sc[0] == '\\') {
                    label = g_strconcat(glyph, " ", sc, NULL);
                } else {
                    label = g_strconcat(glyph, " :", sc, ":", NULL);
                }
                g_free(sc);
            }
            g_free(glyph);
            ibus_lookup_table_append_candidate(self->lookup_table, ibus_text_new_from_string(label));
            g_free(label);
            shown++;
        }
        i = end + 1;
    }
    if (shown == 0) {
        drive_op_emoji_inline_hide(self);
        return;
    }
    if (sel >= shown) sel = shown - 1;
    ibus_lookup_table_set_cursor_pos(self->lookup_table, sel);
    ibus_engine_update_lookup_table(engine, self->lookup_table, TRUE);
    self->emoji_inline_showing = TRUE;
}

/* EMOJI-6f: chọn dòng "Mở bảng emoji đầy đủ" ⇒ mở cửa sổ Bảng Emoji (cùng lệnh với mục menu IBus). */
static void drive_op_emoji_open_browser(void *ctx) {
    (void)ctx;
    launch_settings_arg("--emoji");
}

/* MATH-4 (G8/G22): Ctrl+Alt+V Smart Formula Paste — kiểm bảo mật clipboard, chuyển đổi qua session rồi commit. */
static void drive_op_math_smart_paste(void *ctx) {
    TextVNIbusEngine *self = (TextVNIbusEngine *)ctx;
    char buf[8192];
    size_t len = 0;
    if (lc_drive_smart_paste(&self->drive, buf, sizeof(buf), &len) && len > 0) {
        send_commit_utf8(self, buf);
    }
}

static void drive_op_emoji_inline_hide(void *ctx) {
    TextVNIbusEngine *self = (TextVNIbusEngine *)ctx;
    if (!self->emoji_inline_showing) return;
    self->emoji_inline_showing = FALSE;
    IBusEngine *engine = (IBusEngine *)self;
    if (self->lookup_table) {
        ibus_lookup_table_clear(self->lookup_table);
        ibus_engine_hide_lookup_table(engine);
    }
    ibus_engine_hide_auxiliary_text(engine);
}

/* E144 audit (chỉ CI E2E, env TEXTVN_IBUS_E2E_DIAG=1): ghi Ctrl/Shift tới engine và lần đổi chế độ để biết
 * khi Ctrl+Shift "không đổi trạng thái" thì phím có tới engine không. Chỉ loại modifier — không mã phím
 * chữ, không nội dung (G8). */
static int e2e_diag_on(void) {
    static int on = -1;
    if (on < 0) {
        const char *v = g_getenv("TEXTVN_IBUS_E2E_DIAG");
        on = (v && strcmp(v, "1") == 0) ? 1 : 0;
    }
    return on;
}

typedef struct drive_timer_ref {
    TextVNIbusEngine *self;
    uint32_t          id;
} drive_timer_ref;

static gboolean drive_timer_fire(gpointer data) {
    drive_timer_ref *ref = (drive_timer_ref *)data;
    TextVNIbusEngine *self = ref->self;
    if (ref->id < TEXTVN_IBUS_DRIVE_TIMERS) self->drive_timer[ref->id] = 0;
    edits_begin(self);
    (void)lc_drive_timer(&self->drive, ref->id, drive_now_ms(), drive_ops(self));
    edits_end(self);
    return G_SOURCE_REMOVE;
}

static void drive_op_timer_cancel(void *ctx, uint32_t id) {
    TextVNIbusEngine *self = (TextVNIbusEngine *)ctx;
    if (id >= TEXTVN_IBUS_DRIVE_TIMERS || self->drive_timer[id] == 0) return;
    g_source_remove(self->drive_timer[id]);
    self->drive_timer[id] = 0;
}

static void drive_op_timer_start(void *ctx, uint32_t id, uint32_t ms) {
    TextVNIbusEngine *self = (TextVNIbusEngine *)ctx;
    if (id >= TEXTVN_IBUS_DRIVE_TIMERS) return;
    drive_op_timer_cancel(ctx, id);
    drive_timer_ref *ref = g_new0(drive_timer_ref, 1);
    ref->self = self;
    ref->id = id;
    self->drive_timer[id] =
        g_timeout_add_full(G_PRIORITY_DEFAULT, ms, drive_timer_fire, ref, g_free);
}

static void drive_cancel_all_timers(TextVNIbusEngine *self) {
    for (uint32_t id = 0; id < TEXTVN_IBUS_DRIVE_TIMERS; id++) drive_op_timer_cancel(self, id);
}

static void drive_op_mode(void *ctx, int vi_on) {
    TextVNIbusEngine *self = (TextVNIbusEngine *)ctx;
    /* Session đã chốt từ đang soạn; adapter chỉ lưu state.json + báo khay + đổi biểu tượng (như
     * `set_vietnamese(persist)` của mã cũ). */
    self->drive_vi = vi_on ? TRUE : FALSE;
    if (e2e_diag_on()) {
        lc_log(LC_LOG_INFO, "IBus", "E144 diag mode vi=%d s_vi=%d", vi_on ? 1 : 0, s_vi_enabled ? 1 : 0);
    }
    if (s_vi_enabled == self->drive_vi) return;
    s_vi_enabled = self->drive_vi;
    s_base_vi = self->drive_vi;
    lc_state_write_enabled(NULL, vi_on ? 1 : 0);
    int ignored = vi_on;
    lc_state_sync(&s_state_watch, NULL, &ignored); /* hấp thụ lần ghi của chính mình */
    if (s_ipc) lc_ipc_client_toggle_vi_en(s_ipc, "*", vi_on ? 1 : 0);
    update_mode_prop(self);
}

/* E122: Math template — như mã cũ R2-166: lô chốt tới app TRƯỚC, rồi mỗi bước gửi nhấn LẪN nhả phím Left kèm
 * keycode evdev thật (chỉ nhấn ⇒ GNOME coi phím đang giữ; keycode 0 ⇒ mutter không dựng được wl_keyboard.key). */
static void drive_op_caret_left(void *ctx, uint32_t n) {
    TextVNIbusEngine *self = (TextVNIbusEngine *)ctx;
    IBusEngine *engine = (IBusEngine *)self;
    flush_edits(self);
    uint32_t steps = n > 64u ? 64u : n;
    for (uint32_t i = 0; i < steps; i++) {
        ibus_engine_forward_key_event(engine, IBUS_KEY_Left, LC_EVDEV_KEY_LEFT, 0);
        ibus_engine_forward_key_event(engine, IBUS_KEY_Left, LC_EVDEV_KEY_LEFT, IBUS_RELEASE_MASK);
    }
}

static const lc_drive_ops *drive_ops(TextVNIbusEngine *self) {
    static lc_drive_ops ops;
    memset(&ops, 0, sizeof(ops));
    ops.ctx = self;
    ops.set_preedit = drive_op_preedit;
    ops.retract_preedit = drive_op_retract;
    ops.commit = drive_op_commit;
    ops.delete_before = drive_op_delete;
    ops.ghost = drive_op_ghost;
    ops.assist_show = drive_op_assist_show;
    ops.assist_hide = drive_op_assist_hide;
    ops.emoji_inline_show = drive_op_emoji_inline_show;
    ops.emoji_inline_hide = drive_op_emoji_inline_hide;
    ops.emoji_open_browser = drive_op_emoji_open_browser;
    ops.timer_start = drive_op_timer_start;
    ops.timer_cancel = drive_op_timer_cancel;
    ops.mode = drive_op_mode;
    ops.caret_left = drive_op_caret_left;
    ops.math_smart_paste = drive_op_math_smart_paste;
    return &ops;
}

/* Chế độ của mã cũ (state.json, IPC khay, override theo app) đổi ngoài phím ⇒ đưa vào session. */
static void drive_sync_vi(TextVNIbusEngine *self) {
    if (!self->drive.session || self->drive_vi == s_vi_enabled) return;
    self->drive_vi = s_vi_enabled;
    (void)lc_drive_set_vi(&self->drive, s_vi_enabled ? 1 : 0, drive_ops(self));
}

/* E125: công tắc Trợ lý của khay (state.json `assist_enabled` / IPC) đổi ngoài phím ⇒ đưa vào session. */
static void drive_sync_assist(TextVNIbusEngine *self) {
    if (!self->drive.session || self->drive_assist == s_assist_enabled) return;
    self->drive_assist = s_assist_enabled;
    (void)lc_drive_set_assist(&self->drive, s_assist_enabled ? 1 : 0, drive_ops(self));
}

/* SF-15c: client không có surrounding text / ô terminal (E64) ⇒ session không xoá chữ đã commit. */
static void drive_client_caps(TextVNIbusEngine *self) {
    const int sur = (((IBusEngine *)self)->client_capabilities & IBUS_CAP_SURROUNDING_TEXT) != 0;
    lc_drive_set_client_caps(&self->drive, sur, sur && !self->terminal);
}

static void drive_focus(TextVNIbusEngine *self) {
    if (!self->drive.session) return;
    (void)lc_config_sync(self->inst, &self->config, NULL);
    lc_drive_sync_config(&self->drive, &self->config); /* E120 */
    drive_sync_vi(self);
    drive_sync_assist(self);
    drive_client_caps(self);
    uint32_t role = self->terminal ? IME_FIELD_TERMINAL : IME_FIELD_BODY;
    (void)lc_drive_focus_in(&self->drive, "", self->secure ? 1 : 0, self->terminal ? 1 : 0, role,
                            IME_CAP_PREEDIT | IME_CAP_SELECTION, drive_now_ms(), drive_ops(self));
}

/* Chốt từ session đang soạn (trước nhánh riêng adapter: Emoji, chuyển mã). */
static void drive_end_composition(TextVNIbusEngine *self) {
    if (!self->drive.session || !self->drive_preedit) return;
    (void)lc_drive_reset(&self->drive, IME_SRESET_APP, drive_now_ms(), drive_ops(self));
}

/* Nhánh riêng adapter (chưa vào session): Bảng Emoji (P12, Ctrl+Alt+E — tắt trong terminal / ô mật khẩu, E64)
 * và chuyển mã vùng bôi đen (OP-007 · R2-139, Ctrl+Shift+F9). Session đã chốt từ đang soạn trước khi tới đây. */
static gboolean adapter_hotkey_key(TextVNIbusEngine *self, guint keyval, guint state) {
    IBusEngine *engine = (IBusEngine *)self;
    const int ctrl = (state & IBUS_CONTROL_MASK) != 0;
    const int alt = (state & IBUS_MOD1_MASK) != 0;
    const int shift = (state & IBUS_SHIFT_MASK) != 0;
    const int super = (state & (IBUS_SUPER_MASK | IBUS_MOD4_MASK)) != 0;
    hide_preview(self); /* R2-134: bản xem trước chỉ sống tới phím kế tiếp */
    if (!self->secure && !self->terminal &&
        lc_is_emoji_hotkey((uint32_t)keyval, ctrl, alt, shift, super)) {
        clear_assist_ui(self);
        if (self->emoji.active) {
            hide_emoji_ui(self);
        } else {
            lc_emoji_open(&self->emoji, self->inst);
            render_emoji_ui(self);
        }
        return TRUE;
    }
    if (self->emoji.active) {
        uint32_t mods = textvn_ibus_mods(state);
        if (mods & (IME_MOD_CTRL | IME_MOD_ALT | IME_MOD_SUPER | IME_MOD_META)) {
            hide_emoji_ui(self);
            return FALSE;
        }
        uint32_t evk = 0, ech = 0;
        textvn_ibus_map_key(keyval, &evk, &ech);
        if (keyval == IBUS_KEY_Left) evk = 0x25u;
        else if (keyval == IBUS_KEY_Up) evk = 0x26u;
        else if (keyval == IBUS_KEY_Right) evk = 0x27u;
        else if (keyval == IBUS_KEY_Down) evk = 0x28u;
        char glyph[LC_EMOJI_GLYPH_MAX];
        int res = lc_emoji_handle_key(&self->emoji, self->inst, evk, ech, shift ? 1 : 0, glyph,
                                      sizeof(glyph));
        if (res == LC_EMOJI_COMMIT) {
            if (self->lookup_table) {
                ibus_lookup_table_clear(self->lookup_table);
                ibus_engine_hide_lookup_table(engine);
            }
            ibus_engine_hide_auxiliary_text(engine);
            send_commit_utf8(self, glyph);
        } else if (res == LC_EMOJI_CLOSED) {
            if (self->lookup_table) {
                ibus_lookup_table_clear(self->lookup_table);
                ibus_engine_hide_lookup_table(engine);
            }
            ibus_engine_hide_auxiliary_text(engine);
        } else {
            render_emoji_ui(self);
        }
        return TRUE;
    }
    /* Chỉ nuốt phím khi đã chạy đường convert/selection-check tới cùng; còn lại tới app. */
    if (lc_is_transcode_hotkey((uint32_t)keyval, ctrl, alt, shift, super)) {
        return perform_selection_convert(self) ? TRUE : FALSE;
    }
    if (lc_is_selection_check_hotkey((uint32_t)keyval, ctrl, alt, shift, super)) {
        return perform_selection_check(self) ? TRUE : FALSE;
    }
    return FALSE;
}

static gboolean drive_process_key(TextVNIbusEngine *self, guint keyval, guint keycode, guint state) {
    (void)keycode;
    const int down = (state & IBUS_RELEASE_MASK) == 0;
    lc_modifier which = textvn_ibus_modifier_kind(keyval);
    if (e2e_diag_on() && which != LC_MOD_NONE) {
        lc_log(LC_LOG_INFO, "IBus", "E144 diag mod=%d %s ctrl=%d shift=%d other_mods=%d", (int)which,
               down ? "down" : "up", (state & IBUS_CONTROL_MASK) != 0, (state & IBUS_SHIFT_MASK) != 0,
               (state & (IBUS_MOD1_MASK | IBUS_SUPER_MASK | IBUS_MOD4_MASK)) != 0);
    }
    uint32_t vk = 0, ch = 0;
    if (which != LC_MOD_NONE) {
        vk = lc_modifier_vk(which);
    } else {
        textvn_ibus_map_key(keyval, &vk, &ch);
    }
    uint32_t mods = textvn_ibus_mods(state);
    if (!down) {
        (void)lc_drive_key(&self->drive, 0, vk, 0, mods, drive_now_ms(), drive_ops(self));
        return FALSE; /* không bao giờ nuốt phím nhả */
    }
    if (which == LC_MOD_NONE) {
        const int ctrl = (state & IBUS_CONTROL_MASK) != 0;
        const int alt = (state & IBUS_MOD1_MASK) != 0;
        const int shift = (state & IBUS_SHIFT_MASK) != 0;
        const int super = (state & (IBUS_SUPER_MASK | IBUS_MOD4_MASK)) != 0;
        /* Nhánh riêng adapter (chưa vào session): Bảng Emoji + chuyển mã / kiểm tra vùng bôi đen. */
        if (self->emoji.active ||
            (!self->secure && !self->terminal &&
             lc_is_emoji_hotkey((uint32_t)keyval, ctrl, alt, shift, super)) ||
            lc_is_transcode_hotkey((uint32_t)keyval, ctrl, alt, shift, super) ||
            (s_assist_enabled && self->config.assist_mode != LC_ASSIST_MODE_OFF &&
             lc_is_selection_check_hotkey((uint32_t)keyval, ctrl, alt, shift, super))) {
            drive_end_composition(self);
            return adapter_hotkey_key(self, keyval, state);
        }
        /* Bảng Trợ lý SỐNG đang hiện: luật phím một nguồn (`ime_assist_live_key`); áp/đóng do session. */
        if (self->assist_ui_showing) {
            int live = lc_assist_live_key((uint32_t)keyval, ctrl, alt, super);
            ime_session_event_v1 ev;
            memset(&ev, 0, sizeof(ev));
            ev.abi_version = IME_SESSION_ABI_VERSION;
            ev.kind = IME_SEV_ASSIST_ACTION;
            if (live == LC_LIVE_CLOSE) {
                ev.arg = IME_SASSIST_DISMISS;
                (void)lc_drive_event(&self->drive, &ev, drive_ops(self));
                clear_assist_ui(self);
                return TRUE;
            }
            if (live >= LC_LIVE_APPLY_1 &&
                (guint)(live - LC_LIVE_APPLY_1) < self->assist_candidate_count) {
                ev.arg = IME_SASSIST_SELECT;
                ev.ch = (uint32_t)(live - LC_LIVE_APPLY_1);
                (void)lc_drive_event(&self->drive, &ev, drive_ops(self));
                clear_assist_ui(self);
                return TRUE;
            }
            if (live != LC_LIVE_KEEP) {
                ev.arg = IME_SASSIST_DISMISS;
                (void)lc_drive_event(&self->drive, &ev, drive_ops(self));
                clear_assist_ui(self);
            }
        }
        /* Config/state.json/IPC đổi ⇒ theo trước phím (như mã cũ ở đầu từ). */
        if (!self->drive_preedit) {
            (void)lc_config_sync(self->inst, &self->config, NULL);
            lc_drive_sync_config(&self->drive, &self->config); /* E120 */
            sync_state(self);
            consume_global_ipc();
            drive_sync_vi(self);
            sync_assist_state(self); /* E125 */
            consume_assist_ipc();
            drive_sync_assist(self);
        }
    }
    uint32_t res = lc_drive_key(&self->drive, 1, vk, ch, mods, drive_now_ms(), drive_ops(self));
    if (res & LC_DRIVE_ERROR) return FALSE; /* fail-open: phím tới app */
    if (res & LC_DRIVE_FORWARDED) flush_edits(self); /* R2-165: chữ đã chốt tới app TRƯỚC phím */
    return (res & LC_DRIVE_EATEN) ? TRUE : FALSE;
}

/* IBus nhận surrounding text mới của client ⇒ làm mới mô hình chữ trước caret của lc_drive. */
static void drive_set_surrounding(TextVNIbusEngine *self, IBusText *text, guint cursor_pos) {
    if (!self->drive.session) return;
    const gchar *str = text ? ibus_text_get_text(text) : NULL;
    if (!str) {
        lc_drive_client_surrounding(&self->drive, NULL, 0, 0);
        return;
    }
    const gchar *p = str;
    guint i = 0;
    while (i < cursor_pos && *p) {
        p = g_utf8_next_char(p);
        i++;
    }
    if (i != cursor_pos) {
        lc_drive_client_surrounding(&self->drive, NULL, 0, 0); /* caret ngoài text ⇒ không biết */
        return;
    }
    const size_t before_len = (size_t)(p - str);
    if (before_len == 0 || str[before_len - 1] == '\n') {
        lc_key_gate_note_enter_ack(&self->gate); /* E264 (#530): ứng dụng đã xử lý Enter */
    }
    lc_drive_client_surrounding(&self->drive, str, before_len, *p != '\0');
}

/* ---- IBusEngine vfuncs ---- */

/* Quên từ đang gõ mà KHÔNG commit: preedit (PREEDIT_COMMIT) do ibus-daemon commit khi
 * client reset/mất focus — engine commit thêm sẽ thành chữ lặp (kiểm chứng e2e). */
/* Mất focus: đóng giao diện riêng của adapter (bảng gợi ý, Bảng Emoji). */
static void forget_word(TextVNIbusEngine *self) {
    clear_assist_ui(self);
    hide_emoji_ui(self);
}

/* E67: truyền con trỏ hợp lệ thay vì NULL để tránh g_return_if_fail trên IBus 1.5.19 (RHEL 8.10). */
static void request_surrounding_text(IBusEngine *engine) {
    IBusText *text = NULL;
    guint cursor_pos = 0;
    guint anchor_pos = 0;
    ibus_engine_get_surrounding_text(engine, &text, &cursor_pos, &anchor_pos);
    if (text) g_object_unref(text);
}

static void engine_enable(IBusEngine *engine) {
    /* Đăng ký yêu cầu surrounding text với ibus-daemon và client application */
    request_surrounding_text(engine);
    IBUS_ENGINE_CLASS(textvn_ibus_engine_parent_class)->enable(engine);
}

static void engine_focus_in(IBusEngine *engine) {
    TextVNIbusEngine *self = (TextVNIbusEngine *)engine;
    self->unfocused = FALSE;
    lc_key_gate_note_focus(&self->gate, (self->gate_outs % 2u == 0) ? 1 : 0, drive_now_ms()); /* E264 */
    lc_config_sync(self->inst, &self->config, NULL);
    sync_state(self);
    consume_global_ipc();
    sync_assist_state(self);
    consume_assist_ipc();
    int app_enabled = 1;
    if (s_ipc && lc_ipc_client_get_app_override(s_ipc, &app_enabled)) {
        /* Vòng 32 (audit F-B, R2-28): TOÀN CỤC AND override — khớp Windows
         * `effective_enabled`: override chỉ TẮT riêng được app, không "hồi
         * sinh" app khi toàn cục đang EN (kill-switch là master). */
        s_vi_enabled = s_base_vi && (app_enabled != 0);
    } else {
        /* C4 (audit): override da bi clear (app khong co trong snapshot) —
         * phai ve ve BASE (state.json/broadcast "*"), khong de ke thừa EN cua
         * app truoc. */
        s_vi_enabled = s_base_vi;
    }
    request_surrounding_text(engine);
    ibus_engine_register_properties(engine, self->props);
    update_mode_prop(self);
    drive_focus(self); /* SF-15 */
    IBUS_ENGINE_CLASS(textvn_ibus_engine_parent_class)->focus_in(engine);
}

static void engine_focus_out(IBusEngine *engine) {
    TextVNIbusEngine *self = (TextVNIbusEngine *)engine;
    /* E246: phím đang giữ chờ con trỏ trở lại, Chrome bỏ rồi trả focus ngay sau khi gửi tin. */
    self->unfocused = TRUE;
    self->gate_outs++;
    lc_key_gate_note_focus(&self->gate, 0, drive_now_ms()); /* E264 */
    if (self->drive.session) {
        /* SF-15: daemon tự chốt preedit (PREEDIT_COMMIT) ⇒ bỏ lệnh commit của session ở đây. */
        self->drive_drop_commit = TRUE;
        (void)lc_drive_focus_out(&self->drive, drive_ops(self));
        self->drive_drop_commit = FALSE;
        self->drive_preedit = FALSE;
        drive_cancel_all_timers(self);
        lc_drive_client_surrounding(&self->drive, NULL, 0, 0);
    }
    forget_word(self);
    lc_drive_style_persist(&self->drive); /* G19: hồ sơ học nằm ở engine của session (SF-15c) */
    IBUS_ENGINE_CLASS(textvn_ibus_engine_parent_class)->focus_out(engine);
}

static void engine_reset(IBusEngine *engine) {
    TextVNIbusEngine *self = (TextVNIbusEngine *)engine;
    if (self->drive.session) {
        /* SF-15: R2-171 (mốc đầu dòng sau Enter) do session tự quyết; daemon tự chốt preedit. */
        self->drive_drop_commit = TRUE;
        const uint32_t res = lc_drive_reset(&self->drive, lc_toolkit_reset_kind(), drive_now_ms(), drive_ops(self));
        self->drive_drop_commit = FALSE;
        if (res & LC_DRIVE_KEPT) return; /* E238: reset của dấu cách / Enter trước đó, từ đang soạn vẫn còn */
        self->drive_preedit = FALSE;
    }
    forget_word(self);
    IBUS_ENGINE_CLASS(textvn_ibus_engine_parent_class)->reset(engine);
}

static void engine_disable(IBusEngine *engine) {
    TextVNIbusEngine *self = (TextVNIbusEngine *)engine;
    /* E253: ibus-daemon gọi `focus_out` trước `disable` (và ở `disable` chữ giao ra không còn tới
     * ứng dụng), nên không thể giao lại phím đang giữ sau Enter như Fcitx5 — chỉ dừng timer, xoá
     * hàng đợi và đặt lại `gate_outs`. */
    gate_clear(self);
    self->gate_outs = 0;
    hide_preview(self);
    clear_assist_ui(self);
    IBUS_ENGINE_CLASS(textvn_ibus_engine_parent_class)->disable(engine);
}

static void engine_set_content_type(IBusEngine *engine, guint purpose, guint hints) {
    TextVNIbusEngine *self = (TextVNIbusEngine *)engine;
    const gboolean secure = purpose == IBUS_INPUT_PURPOSE_PASSWORD || purpose == IBUS_INPUT_PURPOSE_PIN;
    /* IBUS_INPUT_PURPOSE_TERMINAL (= GTK_INPUT_PURPOSE_TERMINAL) — header cũ chưa có tên. */
    const gboolean terminal = purpose == 10;
    const gboolean changed = (secure != self->secure) || (terminal != self->terminal);
    if (secure && !self->secure) {
        hide_preview(self);
        clear_assist_ui(self);
    }
    self->secure = secure;
    if (terminal != self->terminal) {
        self->terminal = terminal;
        if (terminal) {
            clear_assist_ui(self);
            hide_emoji_ui(self);
            hide_preview(self);
        }
    }
    if (changed) {
        drive_focus(self); /* E264: chỉ đổi ngữ cảnh session khi secure/terminal thực sự đổi */
    }
    IBUS_ENGINE_CLASS(textvn_ibus_engine_parent_class)->set_content_type(engine, purpose, hints);
}

/* E238: ibus-daemon báo năng lực của client SAU focus_in khi vừa đổi sang TextVN ⇒ đưa vào session ngay, không chờ lần
 * nhận con trỏ kế tiếp. */
static void engine_set_capabilities(IBusEngine *engine, guint caps) {
    IBUS_ENGINE_CLASS(textvn_ibus_engine_parent_class)->set_capabilities(engine, caps);
    drive_client_caps((TextVNIbusEngine *)engine);
}

static void engine_property_activate(IBusEngine *engine, const gchar *name, guint state) {
    if (g_strcmp0(name, PROP_MODE) == 0) {
        TextVNIbusEngine *self = (TextVNIbusEngine *)engine;
        if (self->drive.session) {
            /* SF-15: session chốt từ đang soạn rồi đổi chế độ; adapter lưu/báo như phím chuyển. */
            gboolean on = !s_vi_enabled;
            edits_begin(self);
            (void)lc_drive_set_vi(&self->drive, on ? 1 : 0, drive_ops(self));
            edits_end(self);
            drive_op_mode(self, on ? 1 : 0);
            return;
        }
        set_vietnamese(self, !s_vi_enabled, TRUE);
        return;
    }
    if (g_strcmp0(name, PROP_SETUP) == 0) {
        launch_settings_arg(NULL);
        return;
    }
    if (g_strcmp0(name, PROP_DIAG) == 0) {
        launch_settings_arg("--diagnose");
        return;
    }
    if (g_strcmp0(name, PROP_EMOJI) == 0) {
        launch_settings_arg("--emoji");
        return;
    }
    IBUS_ENGINE_CLASS(textvn_ibus_engine_parent_class)->property_activate(engine, name, state);
}

static void candidate_clicked_inner(IBusEngine *engine, guint index, guint button, guint state) {
    (void)button;
    (void)state;
    TextVNIbusEngine *self = (TextVNIbusEngine *)engine;
    if (self->emoji.active) {
        size_t page_start = (self->emoji.selected / LC_EMOJI_PAGE_SIZE) * LC_EMOJI_PAGE_SIZE;
        char glyph[LC_EMOJI_GLYPH_MAX];
        if (lc_emoji_pick_index(&self->emoji, self->inst, page_start + index, glyph, sizeof(glyph))) {
            if (self->lookup_table) {
                ibus_lookup_table_clear(self->lookup_table);
                ibus_engine_hide_lookup_table(engine);
            }
            ibus_engine_hide_auxiliary_text(engine);
            send_commit_utf8(self, glyph);
        }
        return;
    }
    if (self->emoji_inline_showing && index < EMOJI_INLINE_MAX) {
        if (self->drive.session) {
            ime_session_event_v1 ev;
            memset(&ev, 0, sizeof(ev));
            ev.abi_version = IME_SESSION_ABI_VERSION;
            ev.kind = IME_SEV_EMOJI_ACCEPT;
            ev.arg = index;
            (void)lc_drive_event(&self->drive, &ev, drive_ops(self));
        }
        drive_op_emoji_inline_hide(self);
        return;
    }
    if (self->assist_ui_showing && index < self->assist_candidate_count) {
        if (self->drive.session) {
            /* SF-15: bấm gợi ý = IME_SASSIST_SELECT; session áp bản sửa (D12). */
            ime_session_event_v1 ev;
            memset(&ev, 0, sizeof(ev));
            ev.abi_version = IME_SESSION_ABI_VERSION;
            ev.kind = IME_SEV_ASSIST_ACTION;
            ev.arg = IME_SASSIST_SELECT;
            ev.ch = index;
            (void)lc_drive_event(&self->drive, &ev, drive_ops(self));
        }
        clear_assist_ui(self);
    }
}

/* R2-165: mọi chỉnh sửa document trong MỘT phím gom lại, gửi tối đa 1 xoá + 1 commit
 * TRƯỚC khi trả lời phím (app nhận phím không nuốt SAU phần đã commit — như cũ). */
static gboolean process_key_now(TextVNIbusEngine *self, guint keyval, guint keycode, guint state) {
    edits_begin(self);
    gboolean driven = drive_process_key(self, keyval, keycode, state);
    edits_end(self);
    if (!driven && (state & IBUS_RELEASE_MASK) == 0 && textvn_ibus_modifier_kind(keyval) == LC_MOD_NONE) {
        /* E264: đặt lại mốc chẵn/lẻ focus-out ngay khi forward Enter/Space, không đợi tới phím đầu bị giữ
         * (tránh đảo chẵn/lẻ nếu blur() đồng bộ chạy trước khi phím sau tới cửa). */
        if (self->gate.count == 0) self->gate_outs = 0;
        lc_key_gate_forwarded(&self->gate, keyval, drive_now_ms());
        if ((((IBusEngine *)self)->client_capabilities & IBUS_CAP_SURROUNDING_TEXT) != 0) {
            lc_key_gate_expect_enter_ack(&self->gate); /* E264 (#530) */
        }
    }
    return driven;
}

/* ---- E246: giữ thứ tự với phím module GTK gửi lại (lc_key_gate.h) ---- */

static void gate_clear(TextVNIbusEngine *self) {
    if (self->gate_timer) g_source_remove(self->gate_timer);
    self->gate_timer = 0;
    lc_key_gate_clear(&self->gate);
}

static gboolean gate_fire(gpointer data);

/* Thời gian còn phải chờ. Khi ô nhập bỏ con trỏ, ibus-daemon gắn bộ gõ vào một ngữ cảnh giả và báo focus-in ngay; chữ giao lúc
 * đó mất hẳn. Quay lại ô thật thì có thêm một focus-out của ngữ cảnh giả, nên số focus-out lẻ là đang ở ngữ cảnh giả. */
static uint32_t gate_wait_ms(TextVNIbusEngine *self) {
    const int focused = !self->unfocused && self->gate_outs % 2u == 0;
    return lc_key_gate_wait_ms(&self->gate, focused, drive_now_ms());
}

static void gate_arm(TextVNIbusEngine *self) {
    if (self->gate_timer || self->gate.count == 0) return;
    const uint32_t ms = gate_wait_ms(self);
    self->gate_timer = g_timeout_add(ms, gate_fire, self);
}

/* Giao lại các phím đang giữ; phím bộ gõ không nhận thì gửi cho ứng dụng (nhấn + nhả, keycode thật). `all` = 0: dừng sau một
 * phím như vậy, phần còn lại chờ nhịp kế vì phím đó cũng đi đường gửi lại. */
static void gate_drain(TextVNIbusEngine *self, gboolean all) {
    IBusEngine *engine = (IBusEngine *)self;
    lc_gate_key k;
    while (lc_key_gate_pop(&self->gate, &k)) {
        if (process_key_now(self, k.sym, k.code, k.state)) continue;
        ibus_engine_forward_key_event(engine, k.sym, k.code, k.state);
        ibus_engine_forward_key_event(engine, k.sym, k.code, k.state | IBUS_RELEASE_MASK);
        if (!all) break;
    }
}

static gboolean gate_fire(gpointer data) {
    TextVNIbusEngine *self = (TextVNIbusEngine *)data;
    self->gate_timer = 0;
    /* E253: tính `focused` (kể cả số lần focus-out lẻ của ngữ cảnh giả ibus-daemon) TRƯỚC khi đặt lại `gate_outs`. */
    const int focused = !self->unfocused && (self->gate_outs % 2u == 0);
    switch (lc_key_gate_fire_action(&self->gate, focused, self->secure ? 1 : 0, drive_now_ms())) {
    case LC_GATE_DROP:
        self->gate_outs = 0;
        lc_key_gate_clear(&self->gate); /* không ô nhận thật, hoặc con trỏ đã sang ô mật khẩu */
        break;
    case LC_GATE_DRAIN:
        self->gate_outs = 0;
        gate_drain(self, FALSE);
        break;
    case LC_GATE_WAIT:
    case LC_GATE_NONE:
    case LC_GATE_FLUSH:
        break;
    }
    gate_arm(self);
    return G_SOURCE_REMOVE;
}

/* Phím này mở một từ đang soạn (chữ hiện ngay, không qua hàng đợi phím của ứng dụng). */
static gboolean gate_opens_word(TextVNIbusEngine *self, guint keyval, guint state) {
    if (!s_vi_enabled || self->secure || self->drive_preedit || self->emoji.active || self->assist_ui_showing) return FALSE;
    if (state & (IBUS_CONTROL_MASK | IBUS_MOD1_MASK | IBUS_SUPER_MASK | IBUS_MOD4_MASK)) return FALSE;
    uint32_t vk = 0, ch = 0;
    textvn_ibus_map_key(keyval, &vk, &ch);
    return ch > 0x20u;
}

static gboolean engine_process_key_event(IBusEngine *engine, guint keyval, guint keycode,
                                         guint state) {
    TextVNIbusEngine *self = (TextVNIbusEngine *)engine;
    if (!self->drive.session) return FALSE; /* session không dựng được ⇒ phím đi thẳng (fail-open) */
    if ((state & IBUS_RELEASE_MASK) == 0 && textvn_ibus_modifier_kind(keyval) == LC_MOD_NONE &&
        lc_key_gate_should_hold(&self->gate, gate_opens_word(self, keyval, state), drive_now_ms())) {
        const lc_gate_key k = {keyval, keycode, state};
        if (lc_key_gate_push(&self->gate, k)) {
            gate_arm(self);
            return TRUE;
        }
        gate_drain(self, TRUE); /* đầy: giao hết ngay, không mất phím */
    }
    return process_key_now(self, keyval, keycode, state);
}

/* SF-15: cache surrounding mới của client ⇒ mô hình chữ trước caret của session (lc_drive). */
static void engine_set_surrounding_text(IBusEngine *engine, IBusText *text, guint cursor_index,
                                        guint anchor_pos) {
    IBUS_ENGINE_CLASS(textvn_ibus_engine_parent_class)
        ->set_surrounding_text(engine, text, cursor_index, anchor_pos);
    drive_set_surrounding((TextVNIbusEngine *)engine, text, cursor_index);
}

static void engine_candidate_clicked(IBusEngine *engine, guint index, guint button, guint state) {
    TextVNIbusEngine *self = (TextVNIbusEngine *)engine;
    edits_begin(self);
    candidate_clicked_inner(engine, index, button, state);
    edits_end(self);
}

static void textvn_ibus_engine_class_init(TextVNIbusEngineClass *klass) {
    GObjectClass *gobject_class = G_OBJECT_CLASS(klass);
    gobject_class->finalize = textvn_ibus_engine_finalize;

    IBusEngineClass *engine_class = IBUS_ENGINE_CLASS(klass);
    engine_class->process_key_event = engine_process_key_event;
    engine_class->focus_in = engine_focus_in;
    engine_class->focus_out = engine_focus_out;
    engine_class->reset = engine_reset;
    engine_class->enable = engine_enable;
    engine_class->disable = engine_disable;
    engine_class->set_content_type = engine_set_content_type;
    engine_class->set_capabilities = engine_set_capabilities;
    engine_class->property_activate = engine_property_activate;
    engine_class->candidate_clicked = engine_candidate_clicked;
    engine_class->set_surrounding_text = engine_set_surrounding_text;
}
