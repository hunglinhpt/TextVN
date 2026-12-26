/* e2e_ibus.c — Kiểm thử đầu-cuối với ibus-daemon THẬT
 * SPDX-License-Identifier: GPL-3.0-or-later
 *
 * Chạy qua scripts/e2e-linux.sh (dbus-run-session + ibus-daemon + textvn-ibus-engine).
 * Đóng vai app: tạo IBusInputContext, chọn engine "textvn", gửi phím, nhận
 * commit-text / update-preedit-text; phím engine không nuốt thì "app" tự xử lý.
 */

#include <ibus.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static GString *g_doc;      /* text app đã nhận */
static GString *g_preedit;  /* preedit đang hiển thị */

/* ---- Surrounding text (precondition D12 của Trợ lý ngữ pháp) ---- */
/* Client GTK đẩy surrounding text TRƯỚC mỗi phím; test làm y vậy để engine
 * xác minh được vùng text trước caret (IBus chỉ có BẢN CACHE, không truy vấn
 * trực tiếp được). */
static gboolean g_push_surrounding = FALSE;
static guint    g_lookup_candidates = 0; /* số ứng viên trong candidate list */
static gboolean g_lookup_visible = FALSE; /* R2-129: candidate list đang hiện */
static GString *g_aux = NULL;   /* Vòng 47: auxiliary text (ghost preview) */
static gboolean g_aux_visible = FALSE;

/* R2-165: text-input-v3 (mutter/KWin/wlroots) chỉ áp MỘT xoá + MỘT commit mỗi `done` —
 * đếm theo TỪNG lần process_key_event, bất biến toàn phiên: <= 1 commit, <= 1 xoá. */
static guint g_commits_this_key = 0, g_deletes_this_key = 0;
static guint g_max_commits_per_key = 0, g_max_deletes_per_key = 0;
/* R2-166: phím engine gửi lại (Math cursor_left) — nhấn và nhả phải cân, keycode != 0. */
static guint g_fwd_press = 0, g_fwd_release = 0, g_fwd_zero_keycode = 0;
static gboolean g_fwd_apply = FALSE; /* E246: app giả xử lý luôn phím bộ gõ gửi lại */
/* R2-167: preedit đang hiện ĐÚNG lúc commit tới (commit trước, ẩn preedit sau). */
static GString *g_preedit_at_commit = NULL;

static void push_surrounding(IBusInputContext *ic) {
    if (!g_push_surrounding) return;
    if (!ibus_input_context_needs_surrounding_text(ic)) return;
    glong chars = g_utf8_strlen(g_doc->str, -1);
    IBusText *t = ibus_text_new_from_string(g_doc->str);
    /* Chuyển quyền sở hữu cho input context (không unref ở đây). */
    ibus_input_context_set_surrounding_text(ic, t, (guint32)chars, (guint32)chars);
}

static void on_delete_surrounding(IBusInputContext *ic, gint offset, guint n_chars,
                                  gpointer data) {
    (void)ic;
    (void)data;
    /* Chỉ dùng xoá TRƯỚC caret (offset < 0) — phần sau caret không thuộc
     * phạm vi sửa (D22). */
    g_deletes_this_key++;
    if (offset >= 0) return;
    glong chars = g_utf8_strlen(g_doc->str, -1);
    if ((glong)n_chars > chars) return;
    const char *p = g_doc->str + g_doc->len;
    for (guint i = 0; i < n_chars && p > g_doc->str; ++i) {
        p = g_utf8_prev_char(p);
    }
    g_string_truncate(g_doc, (gsize)(p - g_doc->str));
}

static void on_update_lookup(IBusInputContext *ic, IBusLookupTable *table, gboolean visible,
                             gpointer data) {
    (void)ic;
    (void)data;
    g_lookup_visible = visible && table;
    if (!visible || !table) return;
    g_lookup_candidates = ibus_lookup_table_get_number_of_candidates(table);
}

static void on_hide_lookup(IBusInputContext *ic, gpointer data) {
    (void)ic;
    (void)data;
    g_lookup_visible = FALSE;
}

/* Vòng 47: auxiliary text = dòng ghost preview ("chữ mờ gợi ý sẵn" R2-134). */
static void on_update_auxiliary(IBusInputContext *ic, IBusText *text, gboolean visible,
                                gpointer data) {
    (void)ic;
    (void)data;
    g_string_assign(g_aux, visible && text ? ibus_text_get_text(text) : "");
    g_aux_visible = visible && text && g_aux->len > 0;
}

static void on_hide_auxiliary(IBusInputContext *ic, gpointer data) {
    (void)ic;
    (void)data;
    g_aux_visible = FALSE;
}

static void on_commit(IBusInputContext *ic, IBusText *text, gpointer data) {
    (void)ic;
    (void)data;
    g_commits_this_key++;
    if (g_preedit_at_commit) g_string_assign(g_preedit_at_commit, g_preedit->str);
    g_string_append(g_doc, ibus_text_get_text(text));
}

static void app_handles(guint keyval);

static void on_forward_key(IBusInputContext *ic, guint keyval, guint keycode, guint state,
                           gpointer data) {
    (void)ic;
    (void)data;
    if (g_fwd_apply && !(state & IBUS_RELEASE_MASK)) app_handles(keyval);
    if (state & IBUS_RELEASE_MASK) g_fwd_release++;
    else g_fwd_press++;
    if (keycode == 0) g_fwd_zero_keycode++;
}

static void pump(void);
static int g_pump_rounds = 50;      /* mỗi vòng 2 ms */
static gint64 g_key_replied_us = 0; /* lúc bộ gõ trả lời phím nhấn gần nhất */

/* Gọi process_key_event và ghi nhận số commit/xoá của RIÊNG lần gọi này. */
static gboolean process_counted(IBusInputContext *ic, guint keyval, guint state) {
    g_commits_this_key = 0;
    g_deletes_this_key = 0;
    gboolean handled = ibus_input_context_process_key_event(ic, keyval, 0, state);
    if (!(state & IBUS_RELEASE_MASK)) g_key_replied_us = g_get_monotonic_time();
    pump();
    if (g_commits_this_key > g_max_commits_per_key) g_max_commits_per_key = g_commits_this_key;
    if (g_deletes_this_key > g_max_deletes_per_key) g_max_deletes_per_key = g_deletes_this_key;
    return handled;
}

static void on_preedit(IBusInputContext *ic, IBusText *text, guint cursor, gboolean visible,
                       gpointer data) {
    (void)ic;
    (void)cursor;
    (void)data;
    g_string_assign(g_preedit, visible ? ibus_text_get_text(text) : "");
}

static void on_hide_preedit(IBusInputContext *ic, gpointer data) {
    (void)ic;
    (void)data;
    g_string_truncate(g_preedit, 0);
}

static void pump(void) {
    for (int i = 0; i < g_pump_rounds; ++i) {
        while (g_main_context_iteration(NULL, FALSE)) {
        }
        g_usleep(2000);
    }
}

/* R2-155: dừng gõ `ms` mili giây (vòng chính của GLib chạy timer idle của engine). */
static void idle_for(int ms) {
    gint64 end = g_get_monotonic_time() + (gint64)ms * 1000;
    while (g_get_monotonic_time() < end) {
        while (g_main_context_iteration(NULL, FALSE)) {
        }
        g_usleep(5000);
    }
}

/* E132: chờ TỚI KHI danh sách Trợ lý hiện (ca DƯƠNG của idle 1 s) — tối thiểu `min_ms` (luật "không hiện trước khi
 * dừng gõ" kiểm riêng), tối đa `max_ms` (runner chậm / container RHEL bận làm timer GLib nhảy trễ). Ca ÂM ("vẫn ẩn")
 * giữ chờ cố định — không thể "chờ tới khi không hiện". */
static int idle_until_candidates(int min_ms, int max_ms, int need_visible) {
    idle_for(min_ms);
    gint64 end = g_get_monotonic_time() + (gint64)(max_ms - min_ms) * 1000;
    for (;;) {
        if (g_lookup_candidates > 0 && (!need_visible || g_lookup_visible)) return 1;
        if (g_get_monotonic_time() >= end) return 0;
        idle_for(20);
    }
}

static void app_handles(guint keyval) {
    /* App tự xử lý phím engine không nuốt. */
    if (keyval == IBUS_KEY_BackSpace) {
        if (g_doc->len) {
            const char *end = g_doc->str + g_doc->len;
            const char *prev = g_utf8_find_prev_char(g_doc->str, end);
            g_string_truncate(g_doc, prev ? (gsize)(prev - g_doc->str) : 0);
        }
    } else if (keyval == IBUS_KEY_Return) {
        g_string_append_c(g_doc, '\n');
    } else {
        gunichar c = ibus_keyval_to_unicode(keyval);
        if (c >= 0x20) g_string_append_unichar(g_doc, c);
    }
}

static gboolean is_modifier_key(guint keyval) {
    switch (keyval) {
    case IBUS_KEY_Control_L:
    case IBUS_KEY_Control_R:
    case IBUS_KEY_Shift_L:
    case IBUS_KEY_Shift_R:
    case IBUS_KEY_Alt_L:
    case IBUS_KEY_Alt_R:
    case IBUS_KEY_Super_L:
    case IBUS_KEY_Super_R:
        return TRUE;
    default:
        return FALSE;
    }
}

static void press(IBusInputContext *ic, guint keyval, guint state) {
    /* Client GTK đẩy surrounding text trước mỗi phím (xem push_surrounding). */
    push_surrounding(ic);
    gboolean handled = process_counted(ic, keyval, state);
    if (!handled && !is_modifier_key(keyval)) {
        if (g_preedit->len) {
            fprintf(stderr, "B2 vi phạm: app nhận phím khi preedit còn mở (%s)\n", g_preedit->str);
            exit(2);
        }
        app_handles(keyval);
    }
    (void)process_counted(ic, keyval, state | IBUS_RELEASE_MASK);
}

static void type(IBusInputContext *ic, const char *s) {
    for (const char *p = s; *p; ++p) {
        guint kv;
        switch (*p) {
        case '\n': kv = IBUS_KEY_Return; break;
        case '\b': kv = IBUS_KEY_BackSpace; break;
        case '\t': kv = IBUS_KEY_Tab; break;
        case ' ': kv = IBUS_KEY_space; break;
        default: kv = (guint)(unsigned char)*p; break;
        }
        press(ic, kv, (*p >= 'A' && *p <= 'Z') ? IBUS_SHIFT_MASK : 0);
    }
}

static int check(const char *label, const char *want) {
    GString *all = g_string_new(g_doc->str);
    g_string_append(all, g_preedit->str);
    int ok = strcmp(all->str, want) == 0;
    printf("%s %-28s want=\"%s\" got=\"%s\"\n", ok ? "PASS" : "FAIL", label, want, all->str);
    g_string_free(all, TRUE);
    return ok;
}

/* ~/.config/TextVN/<name> của phiên test (e2e-linux.sh đặt XDG_CONFIG_HOME tạm). */
static gchar *textvn_file(const char *name) {
    gchar *dir = g_build_filename(g_get_user_config_dir(), "TextVN", NULL);
    g_mkdir_with_parents(dir, 0700);
    gchar *path = g_build_filename(dir, name, NULL);
    g_free(dir);
    return path;
}

/* Ghi như bảng cài đặt (nguyên tử). Chờ chút để mtime chắc chắn khác lần trước. */
static void write_textvn_file(const char *name, const char *json) {
    gchar *path = textvn_file(name);
    g_usleep(20000);
    g_file_set_contents(path, json, -1, NULL);
    g_free(path);
}

static int state_says(gboolean enabled) {
    gchar *path = textvn_file("state.json");
    gchar *text = NULL;
    int ok = g_file_get_contents(path, &text, NULL, NULL) &&
             strstr(text, enabled ? "\"global_enabled\": true" : "\"global_enabled\": false");
    printf("%s state.json global_enabled=%s\n", ok ? "PASS" : "FAIL", enabled ? "true" : "false");
    g_free(text);
    g_free(path);
    return ok;
}

static void ctrl_tap(IBusInputContext *ic) {
    ibus_input_context_process_key_event(ic, IBUS_KEY_Control_L, 0, 0);
    pump();
    ibus_input_context_process_key_event(ic, IBUS_KEY_Control_L, 0, IBUS_RELEASE_MASK);
    pump();
}

static void ctrl_shift_tap(IBusInputContext *ic) {
    press(ic, IBUS_KEY_Control_L, 0);
    ibus_input_context_process_key_event(ic, IBUS_KEY_Shift_L, 0, IBUS_CONTROL_MASK);
    pump();
    ibus_input_context_process_key_event(ic, IBUS_KEY_Shift_L, 0,
                                         IBUS_CONTROL_MASK | IBUS_SHIFT_MASK | IBUS_RELEASE_MASK);
    pump();
}

/* Sang một ô nhập MỚI (document rỗng): đổi focus rồi reset — R2-171 chỉ giữ mốc đầu dòng cho
 * reset tới ngay sau Enter trong CÙNG ô (GtkTextView), không cho ô khác. */
static void clear(IBusInputContext *ic) {
    /* E233: con trỏ quay về dưới 250 ms sau Enter là do ô chat tự trả; người dùng sang ô khác thì chậm hơn. */
    if (g_str_has_suffix(g_doc->str, "\n"))
        g_usleep(300000);
    ibus_input_context_focus_out(ic);
    ibus_input_context_focus_in(ic);
    ibus_input_context_reset(ic);
    pump();
    g_string_truncate(g_doc, 0);
    g_string_truncate(g_preedit, 0);
}

/* Gõ "ban⏎", ô nhập reset ngay như GTK (`refocus`: bỏ rồi trả con trỏ như ô chat), gõ tiếp "tooi " ⇒ chữ đầu dòng phải
 * viết hoa. Bộ gõ chỉ coi là "ngay" khi dưới 250 ms; máy chậm (RISC-V giả lập qua QEMU) có lúc quá mốc đó, lần ấy chữ
 * thường mới là đúng nên không kết luận được, thử lại. Trong mốc mà sai ⇒ FAIL. */
static int check_right_after_enter(IBusInputContext *ic, const char *label, gboolean refocus) {
    const char *want = "ban\nTôi ";
    for (int attempt = 1; attempt <= 5; ++attempt) {
        type(ic, "ban");
        gint64 enter_us = g_get_monotonic_time();
        g_pump_rounds = 10;
        type(ic, "\n");
        if (refocus) {
            ibus_input_context_focus_out(ic);
            ibus_input_context_focus_in(ic);
        }
        ibus_input_context_reset(ic);
        type(ic, "t");
        g_pump_rounds = 50;
        int gap_ms = (int)((g_key_replied_us - enter_us) / 1000);
        type(ic, "ooi ");
        if (gap_ms < 250 || strcmp(g_doc->str, want) == 0) return check(label, want);
        printf("INFO %s: máy chậm, %d ms sau Enter, thử lại (%d/5)\n", label, gap_ms, attempt);
        clear(ic);
    }
    printf("SKIP %s: máy quá chậm để thử mốc 250 ms\n", label);
    return 1;
}

/* E238: ứng dụng xử lý `lead` chậm nên báo chữ cũ (`stale`), rồi gửi Reset ngay sau phím đầu của từ kế, trước khi thấy
 * preedit. Như Firefox trên X11: không ai chốt chữ đó, bộ gõ phải giữ từ đang soạn. */
static int check_late_reset(IBusInputContext *ic, const char *label, const char *lead, const char *stale,
                            const char *word, const char *want) {
    g_push_surrounding = TRUE;
    type(ic, lead);
    const guint32 n = (guint32)g_utf8_strlen(stale, -1);
    ibus_input_context_set_surrounding_text(ic, ibus_text_new_from_string(stale), n, n);
    ibus_input_context_process_key_event_async(ic, (guint32)word[0], 0, 0, -1, NULL, NULL, NULL);
    ibus_input_context_reset(ic);
    pump();
    type(ic, word + 1);
    g_push_surrounding = FALSE;
    return check(label, want);
}

/* E246: Chrome/Firefox chạy module GTK nhận lại phím Enter ở CUỐI hàng đợi, sau các phím `next` đã nằm sẵn. Bộ gõ phải giữ các
 * phím đó tới khi ứng dụng xử lý xong Enter: chưa có chữ nào đang soạn lúc Enter tới, và không phím nào mất hay đảo chỗ.
 * `refocus`: trang chat bỏ rồi trả con trỏ trong lúc bộ gõ đang giữ phím. Chỉ kết luận khi phím đầu tới kịp dưới 40 ms. */
static int check_keys_behind_enter(IBusInputContext *ic, const char *label, const char *next, const char *want,
                                   gboolean refocus) {
    for (int attempt = 1; attempt <= 5; ++attempt) {
        type(ic, "chaof banj");
        g_pump_rounds = 0;
        gint64 enter_us = g_get_monotonic_time();
        gboolean ok = !process_counted(ic, IBUS_KEY_Return, 0);
        int gap_ms = 0;
        for (const char *p = next; *p; ++p) {
            ok &= process_counted(ic, (guint)(unsigned char)*p, 0);
            if (p == next) gap_ms = (int)((g_key_replied_us - enter_us) / 1000);
        }
        g_pump_rounds = 5;
        pump();
        const int replied_ms = (int)((g_get_monotonic_time() - enter_us) / 1000);
        ok &= g_preedit->len == 0;
        app_handles(IBUS_KEY_Return);
        g_fwd_apply = TRUE;
        if (refocus) {
            ibus_input_context_focus_out(ic);
            idle_for(120);
            ibus_input_context_focus_in(ic);
        }
        idle_for(700);
        g_fwd_apply = FALSE;
        g_pump_rounds = 50;
        if (gap_ms < 40 && replied_ms < 80) {
            if (!ok) printf("FAIL %s: phím sau Enter hiện trước khi ứng dụng xử lý Enter\n", label);
            return check(label, want) && ok;
        }
        printf("INFO %s: máy chậm, %d/%d ms sau Enter, thử lại (%d/5)\n", label, gap_ms, replied_ms, attempt);
        clear(ic);
    }
    printf("SKIP %s: máy quá chậm để thử mốc 40 ms\n", label);
    return 1;
}

int main(void) {
    ibus_init();
    IBusBus *bus = ibus_bus_new();
    if (!ibus_bus_is_connected(bus)) {
        fprintf(stderr, "không kết nối được ibus-daemon\n");
        return 1;
    }
    g_doc = g_string_new("");
    g_preedit = g_string_new("");
    g_aux = g_string_new("");
    g_preedit_at_commit = g_string_new("");

    IBusInputContext *ic = ibus_bus_create_input_context(bus, "textvn-e2e");
    ibus_input_context_set_capabilities(ic, IBUS_CAP_PREEDIT_TEXT | IBUS_CAP_FOCUS |
                                               IBUS_CAP_AUXILIARY_TEXT);
    g_signal_connect(ic, "commit-text", G_CALLBACK(on_commit), NULL);
    g_signal_connect(ic, "update-preedit-text", G_CALLBACK(on_preedit), NULL);
    g_signal_connect(ic, "hide-preedit-text", G_CALLBACK(on_hide_preedit), NULL);
    g_signal_connect(ic, "delete-surrounding-text", G_CALLBACK(on_delete_surrounding), NULL);
    g_signal_connect(ic, "update-lookup-table", G_CALLBACK(on_update_lookup), NULL);
    g_signal_connect(ic, "hide-lookup-table", G_CALLBACK(on_hide_lookup), NULL);
    g_signal_connect(ic, "update-auxiliary-text", G_CALLBACK(on_update_auxiliary), NULL);
    g_signal_connect(ic, "hide-auxiliary-text", G_CALLBACK(on_hide_auxiliary), NULL);
    g_signal_connect(ic, "forward-key-event", G_CALLBACK(on_forward_key), NULL);
    ibus_input_context_focus_in(ic);

    /* Engine có thể chưa kịp đăng ký: thử lại tối đa ~3s.
     * E68: Fedora 41 (IBus 1.5.31) bật use-global-engine mặc định nên SetEngine trên IC
     * bị từ chối — ưu tiên ibus_bus_set_global_engine trước, fallback SetEngine trên IC. */
    IBusEngineDesc *desc = NULL;
    for (int i = 0; i < 60 && !desc; ++i) {
        ibus_bus_set_global_engine(bus, "textvn");
        pump();
        desc = ibus_input_context_get_engine(ic);
        if (!desc || g_strcmp0(ibus_engine_desc_get_name(desc), "textvn") != 0) {
            ibus_input_context_set_engine(ic, "textvn");
            pump();
            desc = ibus_input_context_get_engine(ic);
        }
        if (desc && g_strcmp0(ibus_engine_desc_get_name(desc), "textvn") != 0) desc = NULL;
    }
    if (!desc) {
        fprintf(stderr, "engine textvn không khởi động được qua ibus-daemon\n");
        return 1;
    }

    int ok = 1;
    type(ic, "dduocj ");
    ok &= check("telex dduocj+space", "được ");
    {
        /* R2-167 (ibus-bamboo#574): lúc commit "được" tới app, preedit "được" vẫn còn —
         * ẩn preedit trước commit làm Chrome/Messenger lặp từ cuối sau Enter. */
        int ordered = strcmp(g_preedit_at_commit->str, "được") == 0;
        printf("%s commit arrives before preedit is hidden (preedit at commit=\"%s\")\n",
               ordered ? "PASS" : "FAIL", g_preedit_at_commit->str);
        ok &= ordered;
    }
    clear(ic);
    type(ic, "Vieetj Nam");
    ok &= check("preedit giữ cả từ", "Việt Nam");
    ok &= strcmp(g_preedit->str, "Nam") == 0;
    clear(ic);
    type(ic, "chaof banj\n");
    ok &= check("Enter commit (B2)", "chào bạn\n");
    clear(ic);
    /* R2-171 (fcitx5-lotus#597): GtkTextView reset input context NGAY khi chèn dòng mới ⇒
     * chữ đầu dòng vẫn tự viết hoa; reset muộn (click chỗ khác sau Enter) thì không. */
    ok &= check_right_after_enter(ic, "R2-171 reset ngay sau Enter (GTK)", FALSE);
    clear(ic);
    type(ic, "ban\n");
    g_usleep(400000);
    ibus_input_context_reset(ic);
    pump();
    type(ic, "tooi ");
    ok &= check("R2-171 reset muộn sau Enter (click)", "ban\ntôi ");
    clear(ic);
    ok &= check_right_after_enter(ic, "E233 ô chat trả con trỏ ngay sau Enter", TRUE);
    clear(ic);
    ok &= check_keys_behind_enter(ic, "E246 một chữ chờ sau Enter", "d", "chào bạn\nD", FALSE);
    clear(ic);
    ok &= check_keys_behind_enter(ic, "E246 cả tin chờ sau Enter", "ddi hocj ", "chào bạn\nĐi học ", FALSE);
    clear(ic);
    ok &= check_keys_behind_enter(ic, "E246 ô chat trả con trỏ khi đang giữ phím", "ddi hocj ", "chào bạn\nĐi học ", TRUE);
    clear(ic);
    type(ic, "dduocj\b ");
    ok &= check("Backspace trong từ", "đượ "); /* R2-55: xoá ký tự cuối như UniKey */
    clear(ic);
    type(ic, "hello world ");
    ok &= check("tiếng Anh giữ nguyên", "hello world ");
    clear(ic);

    /* Focus-out giữa từ: phải commit, không mất chữ. */
    type(ic, "tieengs");
    ibus_input_context_focus_out(ic);
    pump();
    ok &= check("focus-out commit", "tiếng");
    ibus_input_context_focus_in(ic);
    pump();
    clear(ic);

    /* Client reset giữa từ (click chuột): commit đúng MỘT lần. */
    type(ic, "tieengs");
    ibus_input_context_reset(ic);
    pump();
    ok &= check("reset commit 1 lần", "tiếng");
    type(ic, " ");
    ok &= check("gõ tiếp sau reset", "tiếng ");
    clear(ic);

    ibus_input_context_set_capabilities(ic, IBUS_CAP_PREEDIT_TEXT | IBUS_CAP_FOCUS | IBUS_CAP_SURROUNDING_TEXT);
    pump();
    /* Phiên Wayland: compositor tự chốt chữ đang soạn khi reset nên bộ gõ phải quên từ, giữ lại là lặp chữ. Client giả ở
     * đây không chốt thay, vì vậy chữ đầu không hiện ra. */
    const char *wl_display = g_getenv("WAYLAND_DISPLAY");
    const gboolean wayland = (wl_display && *wl_display) || g_strcmp0(g_getenv("XDG_SESSION_TYPE"), "wayland") == 0;
    ok &= check_late_reset(ic, wayland ? "E238 Wayland, reset sau dấu cách" : "E238 reset muộn sau dấu cách", "ddi ", "đi",
                           "hocj ", wayland ? "đi ọc " : "đi học ");
    clear(ic);
    ok &= check_late_reset(ic, wayland ? "E238 Wayland, reset sau Enter" : "E238 reset muộn sau Enter", "chaof \n",
                           "chào ", "ddi ", wayland ? "chào \ndi " : "chào \nĐi ");
    clear(ic);
    /* N: ứng dụng đã theo kịp ⇒ reset thật (bấm chuột), từ cũ không được dính vào chữ gõ tiếp. */
    ok &= check_late_reset(ic, "E238 reset thật vẫn quên từ", "ddi ", "đi ", "hocj ", "đi ọc ");
    clear(ic);
    ibus_input_context_set_capabilities(ic, IBUS_CAP_PREEDIT_TEXT | IBUS_CAP_FOCUS |
                                               IBUS_CAP_AUXILIARY_TEXT);
    pump();

    /* Đổi sang bộ gõ khác giữa từ: chữ đang soạn phải còn, đúng một lần. */
    type(ic, "tieengs");
    ibus_input_context_set_engine(ic, "xkb:us::eng");
    pump();
    ok &= check("đổi engine giữa từ", "tiếng");
    ibus_input_context_set_engine(ic, "textvn");
    pump();
    clear(ic);

    /* Ctrl+Shift (nhấn rồi nhả) tắt tiếng Việt, bấm lại để bật; trạng thái được lưu
     * vào state.json (nhớ qua lần khởi động sau, bảng cài đặt đọc được). */
    ctrl_shift_tap(ic);
    type(ic, "as ");
    ok &= check("Ctrl+Shift → EN", "as ");
    ok &= state_says(FALSE);
    clear(ic);
    /* R2-107: chuyển cửa sổ (focus-out/in) KHÔNG được lật lại chế độ vừa chọn — bản
     * 0.2.30–0.2.31 gán chế độ = base cũ ở mỗi lần focus-in. */
    ibus_input_context_focus_out(ic);
    pump();
    ibus_input_context_focus_in(ic);
    pump();
    type(ic, "as ");
    ok &= check("EN giữ sau focus-out/in", "as ");
    clear(ic);
    ctrl_shift_tap(ic);
    type(ic, "as ");
    ok &= check("Ctrl+Shift → VN", "á ");
    ok &= state_says(TRUE);
    clear(ic);
    ibus_input_context_focus_out(ic);
    pump();
    ibus_input_context_focus_in(ic);
    pump();
    type(ic, "as ");
    ok &= check("VN giữ sau focus-out/in", "á ");
    clear(ic);

    /* Standalone Ctrl tap: chốt từ hợp lệ (tunx + Ctrl -> tũn) hoặc khôi phục (sort + Ctrl -> sort) */
    type(ic, "tunx");
    ctrl_tap(ic);
    type(ic, "s ");
    ok &= check("Ctrl tap chốt âm tiết (tunx + Ctrl -> tũns)", "tũns ");
    clear(ic);

    type(ic, "sort");
    ctrl_tap(ic);
    type(ic, " ");
    ok &= check("Ctrl tap giữ từ Anh hiện nguyên văn (sort + Ctrl -> sort)", "sort ");
    clear(ic);

    type(ic, "horp");
    ctrl_tap(ic);
    type(ic, " ");
    ok &= check("Ctrl tap khôi phục (horp -> hỏp + Ctrl -> horp)", "horp ");
    clear(ic);

    /* Bảng cài đặt đổi state.json khi IME đang chạy → theo ngay ở phím kế tiếp. */
    write_textvn_file("state.json", "{\"global_enabled\": false}");
    type(ic, "as ");
    ok &= check("state.json → EN", "as ");
    write_textvn_file("state.json", "{\"global_enabled\": true}");
    type(ic, "as ");
    ok &= check("state.json → VN", "as á ");
    clear(ic);

    /* Gõ tắt (Tab bung, Tab bị nuốt) — config.json do bảng cài đặt ghi. */
    write_textvn_file("config.json",
                      "{\"config_version\":1,\"auto_capitalize\":false,"
                      "\"macros\":[{\"trigger\":\"vn\",\"expand\":\"Việt Nam\"}]}");
    type(ic, "xin vn\t");
    ok &= check("gõ tắt khi bật VN", "xin Việt Nam");
    clear(ic);
    write_textvn_file("state.json", "{\"global_enabled\": false}");
    type(ic, "xin vn\t");
    ok &= check("tắt VN: không gõ tắt", "xin vn");
    clear(ic);
    write_textvn_file("config.json",
                      "{\"config_version\":1,\"auto_capitalize\":false,"
                      "\"allow_macro_when_vi_off\":true,"
                      "\"macros\":[{\"trigger\":\"vn\",\"expand\":\"Việt Nam\"}]}");
    type(ic, "xin vieetj vn\t");
    ok &= check("tắt VN + gõ tắt", "xin vieetj Việt Nam");
    clear(ic);
    /* E206 (CF-01): bản 125 byte này được ghi đúng lúc engine đang gộp hồ sơ học của lần rời ô trước —
     * release-candidate 50713410492 ARM64: rename của engine đè mất nó trong khe so→thay. Phải còn nguyên. */
    {
        gchar *cpath = textvn_file("config.json");
        gchar *ctext = NULL;
        int kept = g_file_get_contents(cpath, &ctext, NULL, NULL) &&
                   strstr(ctext, "\"allow_macro_when_vi_off\"");
        printf("%s E206 config.json giữ allow_macro_when_vi_off sau khi engine lưu hồ sơ học\n",
               kept ? "PASS" : "FAIL");
        ok &= kept;
        g_free(ctext);
        g_free(cpath);
    }
    type(ic, "hello world\n");
    ok &= check("tắt VN: chữ Anh nguyên vẹn", "hello world\n");
    clear(ic);
    write_textvn_file("state.json", "{\"global_enabled\": true}");
    write_textvn_file("config.json", "{\"config_version\":1}");
    type(ic, "as ");
    ok &= check("trở lại VN", "á ");
    clear(ic);

    /* Caps Lock bật (IBUS_LOCK_MASK): phím dấu hoa vẫn là phím dấu. */
    for (const char *p = "VIEETJ "; *p; ++p) {
        guint kv = *p == ' ' ? IBUS_KEY_space : (guint)(unsigned char)*p;
        press(ic, kv, IBUS_LOCK_MASK);
    }
    ok &= check("Caps Lock VIEETJ", "VIỆT ");
    clear(ic);
    /* Shift (không Caps Lock): chữ viết tắt giữ nguyên. */
    type(ic, "USA ");
    ok &= check("Shift USA giữ nguyên", "USA ");
    clear(ic);

    /* ---- Vòng 47: Text Prediction (gợi ý từ) — suggest.enabled + Tab + ghost ----
     *
     * suggest_vn (P6): từ đang gõ là tiền tố nghiêm ngặt của âm tiết/từ ghép
     * trong vn_freq3000/vn_compounds → Tab hoàn tất; ghost = peek_completion
     * hiện dòng auxiliary. Client phải bật IBUS_CAP_AUXILIARY_TEXT. */
    write_textvn_file("config.json",
                      "{\"config_version\":1,\"auto_capitalize\":false,"
                      "\"suggest\":{\"enabled\":true}}");
    clear(ic);

    /* Ghost preview: gõ prefix "phats" (phát) — dòng phụ hiện " triển". */
    type(ic, "phats");
    {
        int ghost_ok = g_aux_visible && strstr(g_aux->str, "triển") != NULL;
        printf("%s ghost preview aux='%.60s" "\n", ghost_ok ? "PASS" : "FAIL",
               g_aux->str);
        ok &= ghost_ok;
    }
    /* Tab hoàn tất: "phats" + Tab → "phát triển" commit vào document. */
    press(ic, IBUS_KEY_Tab, 0);
    ok &= check("suggest Tab phát→phát triển", "phát triển");
    clear(ic);
    /* E198: hai lần rời ô quanh lúc ghi cấu hình suggest ⇒ engine gộp hồ sơ học (đọc-gộp-ghi). Bản ghi
     * suggest phải còn — trước đây khe fsync của file tạm để rename đè mất (release.yml 48983954206 RHEL 9,
     * E146 lần 6: 71 byte suggest thành 496 byte không có "suggest"). */
    {
        gchar *cpath = textvn_file("config.json");
        gchar *ctext = NULL;
        int kept = g_file_get_contents(cpath, &ctext, NULL, NULL) && strstr(ctext, "\"suggest\"");
        printf("%s E198 config.json giữ suggest.enabled sau khi engine lưu hồ sơ học\n", kept ? "PASS" : "FAIL");
        ok &= kept;
        g_free(ctext);
        g_free(cpath);
    }

    /* Từ sai tiền tố không có ứng viên → Tab đi qua app (không nuốt). */
    type(ic, "zzzq");
    g_aux_visible = FALSE;
    press(ic, IBUS_KEY_Tab, 0);
    ok &= check("Tab không ứng viên đi qua", "zzzq");
    clear(ic);

    /* Space-complete nghiêm ngặt (suggest.trigger=tab_and_space): "an com" —
     * từ "com" chưa hoàn chỉnh + Space → "ăn cơm"? KHÔNG — space-complete chỉ
     * hoàn tất âm tiết đúng hoàn chỉnh khi TỪ đang gõ CHƯA phải từ đúng;
     * "com" đã là từ đúng → Space chỉ đóng từ (R2-120 nghiêm ngặt). */
    type(ic, "nghiu");
    {
        int ghost2 = g_aux_visible;
        printf("%s ghost after 'nghiu' (tồn tại ứng viên hay không — theo dữ liệu)" "\n",
               ghost2 ? "INFO" : "INFO");
    }
    clear(ic);
    write_textvn_file("config.json", "{\"config_version\":1}");

    /* Ô mật khẩu: không biến đổi. */
    ibus_input_context_set_content_type(ic, IBUS_INPUT_PURPOSE_PASSWORD, 0);
    pump();
    type(ic, "duocj");
    ok &= check("ô mật khẩu passthrough", "duocj");
    ibus_input_context_set_content_type(ic, IBUS_INPUT_PURPOSE_FREE_FORM, 0);
    pump();
    clear(ic);

    /* ---- Trợ lý ngữ pháp (AS-060 / P4-6) ----
     *
     * Bật: config.json assist.mode + state.json assist_enabled (kill-switch
     * D20). Client bật IBUS_CAP_SURROUNDING_TEXT + đẩy surrounding text trước
     * mỗi phím (như client GTK) — điều kiện cần để precondition D12 xác minh
     * được vùng text trước caret. */
    write_textvn_file("config.json",
                      "{\"config_version\":1,\"auto_capitalize\":false,"
                      "\"assist\":{\"mode\":\"autocorrect\",\"auto_fix\":\"safe\"}}");
    write_textvn_file("state.json", "{\"global_enabled\": true, \"assist_enabled\": true}");
    ibus_input_context_set_capabilities(ic, IBUS_CAP_PREEDIT_TEXT | IBUS_CAP_FOCUS |
                                               IBUS_CAP_SURROUNDING_TEXT |
                                               IBUS_CAP_AUXILIARY_TEXT |
                                               IBUS_CAP_LOOKUP_TABLE);
    g_push_surrounding = TRUE;
    pump();

    /* Mode 2 (autocorrect + safe): gõ "Tôi tôi đi học." → lặp từ phải được sửa
     * khi gõ "." (trigger kết thúc câu). */
    type(ic, "Tooi tooi ddi hocj.");
    /* Kết quả có 2 dạng hợp lệ:
     *   - đã sửa:      "Tôi đi học."   (precondition D12 xác minh được)
     *   - KHÔNG sửa:   "Tôi tôi đi học." (không xác minh được ⇒ fail-safe)
     * TUYỆT ĐỐI không được sinh text hỏng ("Tôi đi học..", "Tôi tôi đi học.."). */
    {
        const char *doc = g_doc->str;
        int fixed = (strcmp(doc, "Tôi đi học.") == 0);
        int untouched = (strcmp(doc, "Tôi tôi đi học.") == 0);
        printf("%s assist Mode 2 (autocorrect) doc=\"%s\" (%s)\n",
               (fixed || untouched) ? "PASS" : "FAIL", doc,
               fixed ? "đã tự sửa" : (untouched ? "fail-safe: không xác minh được" : "HỎNG"));
        ok &= (fixed || untouched);
    }
    clear(ic);

    /* Mode 1 (highlight): ở trigger kết thúc câu phải HIỆN candidate list của
     * IBus (D11: chỉ ở điểm hiển thị; D13: dùng candidate list sẵn có). */
    write_textvn_file("config.json",
                      "{\"config_version\":1,\"auto_capitalize\":false,"
                      "\"assist\":{\"mode\":\"highlight\"}}");
    g_lookup_candidates = 0;
    type(ic, "Tooi tooi ddi hocj.");
    /* R2-155: không hiện ngay tại phím trigger — chỉ khi dừng gõ ~1 s. */
    {
        int immediate = g_lookup_candidates > 0;
        printf("%s assist list is NOT shown at the trigger key (idle debounce)\n",
               !immediate ? "PASS" : "FAIL");
        ok &= !immediate;
    }
    ok &= idle_until_candidates(1100, 8000, 0);
    printf("%s assist Mode 1 (highlight) candidates after 1 s idle=%u\n",
           g_lookup_candidates > 0 ? "PASS" : "FAIL", g_lookup_candidates);
    /* E196: clear() vừa focus-out ⇒ engine gộp hồ sơ học vào config.json (đọc-gộp-ghi) đúng lúc test ghi
     * cấu hình highlight. Bản ghi của người dùng/bảng cài đặt phải còn nguyên (trước đây bị đè mất ⇒ không
     * có danh sách gợi ý, release.yml 48960587819 Ubuntu 26.04). */
    {
        gchar *cpath = textvn_file("config.json");
        gchar *ctext = NULL;
        int kept = g_file_get_contents(cpath, &ctext, NULL, NULL) && strstr(ctext, "\"highlight\"");
        printf("%s E196 config.json giữ assist.mode=highlight sau khi engine lưu hồ sơ học\n", kept ? "PASS" : "FAIL");
        ok &= kept;
        g_free(ctext);
        g_free(cpath);
    }
    clear(ic);

    /* R2-129: danh sách SỐNG — hiện ngay ở RANH GIỚI TỪ (chưa cần dấu chấm);
     * phím số trần vẫn là GÕ SỐ (không áp nhầm gợi ý); câu đã đúng ⇒ ẩn. */
    g_lookup_candidates = 0;
    g_lookup_visible = FALSE;
    type(ic, "Tooi tooi ddi ");
    {
        int shown = idle_until_candidates(1100, 8000, 1);
        printf("%s assist live list shows after 1 s idle at a word boundary (R2-129/R2-155)\n",
               shown ? "PASS" : "FAIL");
        ok &= shown;
        int brand = g_aux_visible && strcmp(g_aux->str, "TextVN") == 0;
        printf("%s BRAND-1 danh sách gợi ý có tên TextVN ở trên\n", brand ? "PASS" : "FAIL");
        ok &= brand;
    }
    type(ic, "1");
    ok &= check("live list: digit is typed", "Tôi tôi đi 1");
    {
        int hidden = !g_lookup_visible;
        printf("%s assist live list hides at once when typing resumes (R2-155)\n",
               hidden ? "PASS" : "FAIL");
        ok &= hidden;
        printf("%s BRAND-1 tên TextVN ẩn cùng danh sách\n", !g_aux_visible ? "PASS" : "FAIL");
        ok &= !g_aux_visible;
    }
    clear(ic);
    /* Gõ liên tục (mỗi phím cách < 1 s) thì danh sách không bao giờ hiện. */
    g_lookup_visible = FALSE;
    {
        const char *words[] = {"Tooi ", "tooi ", "ddi ", "hocj "};
        int seen = 0;
        for (int i = 0; i < 4; ++i) {
            type(ic, words[i]);
            idle_for(300);
            if (g_lookup_visible) seen = 1;
        }
        printf("%s assist list stays hidden while typing continuously (R2-155)\n",
               !seen ? "PASS" : "FAIL");
        ok &= !seen;
    }
    clear(ic);
    g_lookup_visible = FALSE;
    type(ic, "Tooi ddi hocj ");
    idle_for(1400);
    printf("%s assist live list stays hidden for a clean sentence (R2-129)\n",
           !g_lookup_visible ? "PASS" : "FAIL");
    ok &= !g_lookup_visible;
    clear(ic);
    /* Sau dấu phẩy cũng kích hoạt (dừng 1 s). */
    g_lookup_visible = FALSE;
    g_lookup_candidates = 0;
    type(ic, "Tooi tooi ddi hocj,");
    {
        int shown = idle_until_candidates(1100, 8000, 1);
        printf("%s assist list shows after a comma + 1 s idle (R2-155)\n", shown ? "PASS" : "FAIL");
        ok &= shown;
    }
    clear(ic);

    g_push_surrounding = FALSE;

    /* R2-166: Math template (Latex) dời con trỏ bằng phím Left engine gửi lại. */
    write_textvn_file("config.json",
                      "{\"config_version\":1,\"auto_capitalize\":false,"
                      "\"math\":{\"enabled\":true,\"output_mode\":\"Latex\"}}");
    pump();
    g_fwd_press = g_fwd_release = g_fwd_zero_keycode = 0; /* chỉ đếm phím Left của ca này */
    type(ic, "`/");
    {
        /* E122: phải THẬT SỰ có phím Left (press > 0) — trước đây 0 phím vẫn "cân" nên xanh giả khi session
         * bỏ `cursor_left`. */
        int balanced = g_fwd_press > 0 && g_fwd_press == g_fwd_release && g_fwd_zero_keycode == 0;
        printf("%s math cursor_left: forwarded Left press=%u release=%u zero-keycode=%u doc=\"%s%s\"\n",
               balanced ? "PASS" : "FAIL", g_fwd_press, g_fwd_release, g_fwd_zero_keycode,
               g_doc->str, g_preedit->str);
        ok &= balanced;
    }
    clear(ic);
    write_textvn_file("config.json", "{\"config_version\":1}");
    pump();

    /* R2-165: bất biến cả phiên — mỗi lần xử lý phím tối đa 1 commit + 1 xoá (E120: cả khi session điều
     * khiển mặc định — Mode 2 hẹn 0 ms phải áp trong lô của phím; config đổi phải tới session). */
    {
        int atomic = g_max_commits_per_key <= 1 && g_max_deletes_per_key <= 1;
        printf("%s per-key edits are atomic for text-input-v3 (max commits=%u deletes=%u)\n",
               atomic ? "PASS" : "FAIL", g_max_commits_per_key, g_max_deletes_per_key);
        ok &= atomic;
    }

    printf(ok ? "e2e_ibus: OK\n" : "e2e_ibus: FAILED\n");
    return ok ? 0 : 1;
}
