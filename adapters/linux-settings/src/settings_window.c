/* settings_window.c — Bảng điều khiển TextVN cho Linux (GTK4)
 * SPDX-License-Identifier: GPL-3.0-or-later
 *
 * Mỗi thao tác lưu NGAY (như bảng điều khiển Windows): IBus/Fcitx5 đọc lại config.json /
 * state.json theo mtime ở phím kế tiếp, không cần khởi động lại gì. Cửa sổ theo dõi thư
 * mục cấu hình nên Ctrl+Shift bấm lúc cửa sổ đang mở cũng hiện đúng trạng thái V/E.
 *
 * Chỉ dùng API có từ GTK 4.0 (không GtkAlertDialog 4.10) để chạy được trên Debian 12,
 * Ubuntu 22.04 trở lên.
 */

#include "settings_window.h"

#include <stdlib.h>
#include <string.h>

#include "textvn_settings.h"
#include "textvn_ffi.h"
#include "ui_strings_generated.h"

#ifndef TEXTVN_VERSION
#define TEXTVN_VERSION "dev"
#endif

typedef struct TvWin {
    GtkWidget *window;
    GtkWidget *dd_charset;
    GtkWidget *dd_method;
    GtkWidget *dd_assist_mode;
    GtkWidget *lbl_assist_hint; /* mô tả chế độ trợ lý đang chọn */
    GtkWidget *chk_enabled;
    GtkWidget *rad_new;
    GtkWidget *rad_old;
    GtkWidget *chk_restore;
    GtkWidget *chk_free;
    GtkWidget *chk_capitalize;
    GtkWidget *chk_quick;
    GtkWidget *chk_macro_off;
    GtkWidget *chk_suggest;
    GtkWidget *chk_emoji_inline; /* EMOJI-6a: suggest.emoji_inline */
    GtkWidget *chk_math; /* P11: Math & Science (\"math.enabled\") */
    GtkWidget *chk_style;        /* P7 tự học (bật mặc định từ 0.2.74) */
    GtkWidget *btn_style_clear;  /* xoá dữ liệu đã học */
    GtkWidget *lbl_style_stats;  /* "Đã học: … | Dream RSI: …" */

    GtkWidget *tabs_window;  /* cửa sổ gộp Gõ tắt & Từ điển (2 tab) */
    GtkWidget *tabs;         /* GtkNotebook bên trong tabs_window */
    GtkWidget *macro_view;
    GtkWidget *rad_tab;
    GtkWidget *words_view;
    /* C7 (audit): id của handler "destroy" tren tung cua so con. Cua so con giu con
     * tro TvWin lam user-data; khi cua so chinh bi huy, thu tu destroy khong dam bao
     * chay truoc khi TvWin duoc free -> UAF. Luu id de ngat handler trong tv_win_free. */
    gulong tabs_destroy_id;

    GFileMonitor *monitor;
    tv_paths paths;
    gboolean updating; /* đang đổ dữ liệu lên widget: không ghi ngược ra file */
} TvWin;

/* ---- Hộp thông báo (GTK 4.0) ---- */

static void show_message(GtkWindow *parent, const char *title, const char *body);

/* Esc đóng cửa sổ (như Windows). */
static void add_escape_closes(GtkWidget *window) {
    GtkEventController *sc = gtk_shortcut_controller_new();
    gtk_shortcut_controller_add_shortcut(
        GTK_SHORTCUT_CONTROLLER(sc),
        gtk_shortcut_new(gtk_keyval_trigger_new(GDK_KEY_Escape, 0),
                         gtk_named_action_new("window.close")));
    gtk_widget_add_controller(window, sc);
}

/* E69: Tìm binary `textvn` cùng gói (../../bin/textvn từ lib/textvn/, hoặc PATH). */
static char *find_textvn_cli_path(void) {
    char *self = g_file_read_link("/proc/self/exe", NULL);
    if (self) {
        char *dir = g_path_get_dirname(self);
        g_free(self);
        const char *rels[] = {"../../bin/textvn", "../bin/textvn", "textvn"};
        for (size_t i = 0; i < G_N_ELEMENTS(rels); ++i) {
            char *cand = g_build_filename(dir, rels[i], NULL);
            if (!g_file_test(cand, G_FILE_TEST_IS_DIR) &&
                g_file_test(cand, G_FILE_TEST_IS_EXECUTABLE)) {
                g_free(dir);
                return cand;
            }
            g_free(cand);
        }
        g_free(dir);
    }
    char *in_path = g_find_program_in_path("textvn");
    if (in_path) return in_path;
    return g_find_program_in_path("textvn-cli");
}

static gboolean s_diag_export_busy = FALSE;

typedef struct {
    gpointer parent; /* weak-referenced (gpointer tránh strict-aliasing UB với -O3 -Werror) */
    char    *title;
    char    *body;
    char    *zip_dir;
} DiagResultCtx;

static void on_open_diag_folder(GtkButton *b, gpointer user_data) {
    GtkWindow *parent = GTK_WINDOW(user_data);
    const char *dir = (const char *)g_object_get_data(G_OBJECT(b), "diag-dir");
    if (!dir || !*dir) return;
    GError *err = NULL;
    char *uri = g_filename_to_uri(dir, NULL, &err);
    if (uri) {
        if (!g_app_info_launch_default_for_uri(uri, NULL, &err)) {
            show_message(parent, TV_UI_ERR_OPEN_DIR_TITLE_LINUX, dir);
        }
        g_free(uri);
    } else {
        show_message(parent, TV_UI_ERR_OPEN_DIR_TITLE_LINUX, dir);
    }
    if (err) g_error_free(err);
}

static void on_help_link(GtkButton *b, gpointer user_data);

static void present_diag_result_dialog(GtkWindow *parent, const char *title, const char *body,
                                       const char *zip_dir) {
    GtkWidget *dlg = gtk_window_new();
    gtk_window_set_title(GTK_WINDOW(dlg), title);
    gtk_window_set_transient_for(GTK_WINDOW(dlg), parent);
    gtk_window_set_modal(GTK_WINDOW(dlg), TRUE);
    gtk_window_set_resizable(GTK_WINDOW(dlg), FALSE);
    gtk_window_set_destroy_with_parent(GTK_WINDOW(dlg), TRUE);
    add_escape_closes(dlg);

    GtkWidget *box = gtk_box_new(GTK_ORIENTATION_VERTICAL, 12);
    gtk_widget_set_margin_start(box, 18);
    gtk_widget_set_margin_end(box, 18);
    gtk_widget_set_margin_top(box, 18);
    gtk_widget_set_margin_bottom(box, 12);

    GtkWidget *label = gtk_label_new(body);
    gtk_label_set_wrap(GTK_LABEL(label), TRUE);
    gtk_label_set_max_width_chars(GTK_LABEL(label), 72);
    gtk_label_set_xalign(GTK_LABEL(label), 0.0f);
    gtk_label_set_selectable(GTK_LABEL(label), TRUE);
    gtk_box_append(GTK_BOX(box), label);

    GtkWidget *row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 8);
    gtk_widget_set_halign(row, GTK_ALIGN_END);
    if (zip_dir && *zip_dir) {
        GtkWidget *open_dir = gtk_button_new_with_label(TV_UI_BTN_OPEN_ZIP_DIR);
        gtk_widget_add_css_class(open_dir, "suggested-action");
        g_object_set_data_full(G_OBJECT(open_dir), "diag-dir", g_strdup(zip_dir), g_free);
        g_signal_connect(open_dir, "clicked", G_CALLBACK(on_open_diag_folder), GTK_WINDOW(dlg));
        gtk_box_append(GTK_BOX(row), open_dir);
    }
    GtkWidget *report = gtk_button_new_with_label(TV_UI_BTN_OPEN_REPORT_PAGE);
    g_object_set_data_full(G_OBJECT(report), "help-url", g_strdup(tv_issues_url), g_free);
    g_signal_connect(report, "clicked", G_CALLBACK(on_help_link), GTK_WINDOW(dlg));
    gtk_box_append(GTK_BOX(row), report);

    GtkWidget *ok = gtk_button_new_with_label(TV_UI_BTN_CLOSE);
    g_signal_connect_swapped(ok, "clicked", G_CALLBACK(gtk_window_destroy), dlg);
    gtk_box_append(GTK_BOX(row), ok);
    gtk_box_append(GTK_BOX(box), row);

    gtk_window_set_child(GTK_WINDOW(dlg), box);
    gtk_window_set_default_widget(GTK_WINDOW(dlg), ok);
    gtk_window_present(GTK_WINDOW(dlg));
}

static gboolean finish_diag_export_idle(gpointer data) {
    DiagResultCtx *ctx = (DiagResultCtx *)data;
    s_diag_export_busy = FALSE;
    if (ctx->parent) {
        gpointer win = ctx->parent;
        g_object_remove_weak_pointer(G_OBJECT(win), &ctx->parent);
        if (ctx->zip_dir && *ctx->zip_dir) {
            present_diag_result_dialog(GTK_WINDOW(win), ctx->title, ctx->body, ctx->zip_dir);
        } else {
            show_message(GTK_WINDOW(win), ctx->title, ctx->body);
        }
    }
    g_free(ctx->title);
    g_free(ctx->body);
    g_free(ctx->zip_dir);
    g_free(ctx);
    return G_SOURCE_REMOVE;
}

static gpointer diag_export_thread(gpointer data) {
    DiagResultCtx *ctx = (DiagResultCtx *)data;
    char *cli = find_textvn_cli_path();
    if (!cli) {
        ctx->title = g_strdup(TV_UI_DIAG_CLI_MISSING_TITLE_LINUX);
        ctx->body = g_strdup(TV_UI_DIAG_CLI_MISSING_BODY_LINUX);
        g_idle_add(finish_diag_export_idle, ctx);
        return NULL;
    }
    char *argv[] = {cli, "doctor", "--export", "auto", NULL};
    char *out_str = NULL;
    char *err_str = NULL;
    int status = 0;
    GError *gerr = NULL;
    gboolean ok = g_spawn_sync(NULL, argv, NULL, G_SPAWN_DEFAULT, NULL, NULL,
                               &out_str, &err_str, &status, &gerr);
    g_free(cli);
    if (!ok) {
        ctx->title = g_strdup(TV_UI_TITLE_DIAG_FAILED);
        char exec_msg[1024];
        tv_ui_fmt(exec_msg, sizeof(exec_msg), TV_UI_DIAG_EXEC_ERROR_LINUX, "err",
                  gerr ? gerr->message : TV_UI_DIAG_UNKNOWN_LINUX, NULL);
        ctx->body = g_strdup(exec_msg);
        if (gerr) g_error_free(gerr);
    } else {
        const char *saved = out_str ? strstr(out_str, TV_UI_DIAG_EXPORTED_PREFIX) : NULL;
        if (saved) {
            const char *eol = strchr(saved, '\n');
            char *line = eol ? g_strndup(saved, (gsize)(eol - saved)) : g_strdup(saved);
            /* Tách thư mục chứa tệp ZIP để nút [Mở thư mục tệp ZIP] mở thẳng cho người dùng. */
            const char *path_start = line + strlen(TV_UI_DIAG_EXPORTED_PREFIX);
            while (*path_start == ' ') path_start++;
            const char *paren = strstr(path_start, " (");
            char *zip_path = paren ? g_strndup(path_start, (gsize)(paren - path_start))
                                   : g_strdup(path_start);
            g_strstrip(zip_path);
            if (*zip_path) {
                ctx->zip_dir = g_path_get_dirname(zip_path);
            }
            g_free(zip_path);

            GString *msg = g_string_new("");
            char attach[512];
            tv_ui_fmt(attach, sizeof(attach), TV_UI_DIAG_ATTACH_REPORT, "url", tv_issues_url, NULL);
            g_string_append_printf(msg, "%s\n\n" TV_UI_DIAG_PRIVACY_NOTE "\n%s", line, attach);
            /* Trích tối đa 8 phát hiện chính ([LỖI]/[CẢNH BÁO]/→ Gợi ý:) để người dùng thấy ngay. */
            char **lines = g_strsplit(out_str, "\n", -1);
            int added = 0;
            for (int i = 0; lines && lines[i] && added < 8; i++) {
                char *tr = g_strstrip(lines[i]);
                if (g_str_has_prefix(tr, TV_UI_DIAG_TAG_ERROR) || g_str_has_prefix(tr, TV_UI_DIAG_TAG_WARNING) ||
                    g_str_has_prefix(tr, TV_UI_DIAG_TAG_HINT) || g_str_has_prefix(tr, "conflicts")) {
                    if (added == 0) {
                        g_string_append(msg, "\n\n" TV_UI_DIAG_HIGHLIGHTS_TITLE "\n");
                    }
                    g_string_append_printf(msg, "  %s\n", tr);
                    added++;
                }
            }
            g_strfreev(lines);
            ctx->title = g_strdup(TV_UI_TITLE_DIAG_RESULT);
            ctx->body = g_string_free(msg, FALSE);
            g_free(line);
        } else {
            ctx->title = g_strdup(TV_UI_TITLE_DIAG_FAILED);
            char fail_msg[4096];
            tv_ui_fmt(fail_msg, sizeof(fail_msg), TV_UI_DIAG_EXPORT_FAILED_LINUX, "err",
                      (err_str && *err_str) ? err_str : TV_UI_DIAG_NO_DETAIL_LINUX, NULL);
            ctx->body = g_strdup(fail_msg);
        }
    }
    g_free(out_str);
    g_free(err_str);
    g_idle_add(finish_diag_export_idle, ctx);
    return NULL;
}

static void on_export_diag(GtkButton *b, gpointer user_data) {
    (void)b;
    if (s_diag_export_busy) return;
    s_diag_export_busy = TRUE;
    DiagResultCtx *ctx = g_new0(DiagResultCtx, 1);
    ctx->parent = user_data;
    if (ctx->parent) {
        g_object_add_weak_pointer(G_OBJECT(ctx->parent), &ctx->parent);
    }
    GThread *th = g_thread_new("textvn-diag", diag_export_thread, ctx);
    g_thread_unref(th);
}

void textvn_settings_trigger_diag(GtkWidget *window) {
    if (!window) return;
    on_export_diag(NULL, (gpointer)window);
}

/* Cửa sổ "Hướng dẫn": nút [Thảo luận] mở Discussions, nút [Báo lỗi] mở issue tracker —
 * cùng cặp URL với Windows/macOS (param `url` nhận tv_discussions_url/tv_issues_url). */
static void on_help_link(GtkButton *b, gpointer user_data) {
    GtkWindow *parent = GTK_WINDOW(user_data);
    const char *url = (const char *)g_object_get_data(G_OBJECT(b), "help-url");
    if (!url) url = tv_discussions_url;
    GError *err = NULL;
    if (!g_app_info_launch_default_for_uri(url, NULL, &err)) {
        show_message(parent, TV_UI_ERR_OPEN_BROWSER_TITLE_LINUX, url);
    }
    if (err) g_error_free(err);
}

/* [Bật trong IBus/Fcitx5] — tương đương [Cài & bật TSF] của Windows: mở công cụ cài đặt bộ gõ của hệ thống
 * (ibus-setup / fcitx5-configtool, chọn theo $XMODIFIERS/$GTK_IM_MODULE) để người dùng thêm TextVN. */
static void on_setup_input_method(GtkButton *b, gpointer user_data) {
    (void)b;
    GtkWindow *parent = GTK_WINDOW(user_data);
    const char *im = g_getenv("XMODIFIERS");
    if (!im || !*im) im = g_getenv("GTK_IM_MODULE");
    char *tool = tv_pick_input_method_tool(g_getenv("PATH"), im);
    if (!tool) {
        show_message(parent, TV_UI_ERR_SETUP_TOOL_TITLE_LINUX, TV_UI_ERR_SETUP_TOOL_BODY_LINUX);
        return;
    }
    gchar *argv[] = {tool, NULL};
    GError *err = NULL;
    if (!g_spawn_async(NULL, argv, NULL, (GSpawnFlags)0, NULL, NULL, NULL, &err)) {
        show_message(parent, TV_UI_ERR_SETUP_TOOL_TITLE_LINUX, err ? err->message : tool);
    }
    if (err) g_error_free(err);
    free(tool);
}

static void present_info_dialog(GtkWindow *parent, const char *title, const char *body,
                                gboolean with_help_links) {
    GtkWidget *dlg = gtk_window_new();
    gtk_window_set_title(GTK_WINDOW(dlg), title);
    gtk_window_set_transient_for(GTK_WINDOW(dlg), parent);
    gtk_window_set_modal(GTK_WINDOW(dlg), TRUE);
    gtk_window_set_resizable(GTK_WINDOW(dlg), FALSE);
    gtk_window_set_destroy_with_parent(GTK_WINDOW(dlg), TRUE);
    add_escape_closes(dlg);

    GtkWidget *box = gtk_box_new(GTK_ORIENTATION_VERTICAL, 12);
    gtk_widget_set_margin_start(box, 18);
    gtk_widget_set_margin_end(box, 18);
    gtk_widget_set_margin_top(box, 18);
    gtk_widget_set_margin_bottom(box, 12);
    GtkWidget *label = gtk_label_new(body);
    gtk_label_set_wrap(GTK_LABEL(label), TRUE);
    /* UI-HELP-2 (chủ repo 2026-12-03): cửa sổ Hướng dẫn RỘNG thay vì cao — ~2 000 ký tự ở 70 ký tự/dòng thành
     * cột cao mất cân đối; hộp thông báo thường giữ 70. */
    gtk_label_set_max_width_chars(GTK_LABEL(label), with_help_links ? TV_HELP_MAX_WIDTH_CHARS : 70);
    gtk_label_set_xalign(GTK_LABEL(label), 0.0f);
    gtk_box_append(GTK_BOX(box), label);

    GtkWidget *ok = gtk_button_new_with_label(TV_UI_BTN_CLOSE);
    g_signal_connect_swapped(ok, "clicked", G_CALLBACK(gtk_window_destroy), dlg);
    if (with_help_links) {
        /* Hàng 1 nổi bật: nút [Chẩn đoán & xuất log] riêng biệt, dễ thấy cho người không rành kỹ thuật. */
        GtkWidget *diag_row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 8);
        GtkWidget *diag = gtk_button_new_with_label(TV_UI_BTN_DIAG);
        gtk_widget_add_css_class(diag, "suggested-action");
        gtk_widget_set_hexpand(diag, TRUE);
        gtk_widget_set_tooltip_text(
            diag,
            TV_UI_TIP_DIAG);
        g_signal_connect(diag, "clicked", G_CALLBACK(on_export_diag), parent ? (gpointer)parent : (gpointer)dlg);
        gtk_box_append(GTK_BOX(diag_row), diag);
        GtkWidget *setup = gtk_button_new_with_label(TV_UI_BTN_SETUP_LINUX);
        gtk_widget_set_tooltip_text(setup, TV_UI_TIP_SETUP_LINUX);
        g_signal_connect(setup, "clicked", G_CALLBACK(on_setup_input_method),
                         parent ? (gpointer)parent : (gpointer)dlg);
        gtk_box_append(GTK_BOX(diag_row), setup);
        gtk_box_append(GTK_BOX(box), diag_row);

        /* Hàng 2: liên kết tài liệu/hỗ trợ + Đóng (không nhồi 5 nút ngang gây tràn màn hình). */
        GtkWidget *row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 8);
        gtk_widget_set_halign(row, GTK_ALIGN_END);
        /* P11: nút Math & Science đứng ngay bên TRÁI nút Thảo luận. */
        GtkWidget *math = gtk_button_new_with_label(TV_UI_NAME_MATH_SCIENCE);
        gtk_widget_set_tooltip_text(math, TV_UI_TIP_MATH_GUIDE);
        g_object_set_data_full(G_OBJECT(math), "help-url", g_strdup(tv_math_guide_url), g_free);
        g_signal_connect(math, "clicked", G_CALLBACK(on_help_link), GTK_WINDOW(dlg));
        gtk_box_append(GTK_BOX(row), math);
        /* UI-HELP-2: tài liệu toàn bộ emoji + shortcode (sinh từ danh mục), ngay sau Math & Science. */
        GtkWidget *emoji = gtk_button_new_with_label("Emoji");
        gtk_widget_set_tooltip_text(emoji, TV_UI_TIP_EMOJI_GUIDE);
        g_object_set_data_full(G_OBJECT(emoji), "help-url", g_strdup(tv_emoji_guide_url), g_free);
        g_signal_connect(emoji, "clicked", G_CALLBACK(on_help_link), GTK_WINDOW(dlg));
        gtk_box_append(GTK_BOX(row), emoji);
        GtkWidget *discuss = gtk_button_new_with_label(TV_UI_BTN_DISCUSS);
        gtk_widget_set_tooltip_text(discuss, TV_UI_TIP_DISCUSS);
        g_object_set_data_full(G_OBJECT(discuss), "help-url", g_strdup(tv_discussions_url), g_free);
        g_signal_connect(discuss, "clicked", G_CALLBACK(on_help_link), GTK_WINDOW(dlg));
        GtkWidget *report = gtk_button_new_with_label(TV_UI_BTN_REPORT_BUG);
        gtk_widget_set_tooltip_text(report, TV_UI_TIP_REPORT);
        g_object_set_data_full(G_OBJECT(report), "help-url", g_strdup(tv_issues_url), g_free);
        g_signal_connect(report, "clicked", G_CALLBACK(on_help_link), GTK_WINDOW(dlg));
        gtk_box_append(GTK_BOX(row), discuss);
        gtk_box_append(GTK_BOX(row), report);
        gtk_box_append(GTK_BOX(row), ok);
        gtk_box_append(GTK_BOX(box), row);
    } else {
        gtk_widget_set_halign(ok, GTK_ALIGN_END);
        gtk_box_append(GTK_BOX(box), ok);
    }
    gtk_window_set_child(GTK_WINDOW(dlg), box);
    gtk_window_set_default_widget(GTK_WINDOW(dlg), ok);
    gtk_window_present(GTK_WINDOW(dlg));
}

static void show_message(GtkWindow *parent, const char *title, const char *body) {
    present_info_dialog(parent, title, body, FALSE);
}

static void save_failed(TvWin *w) {
    char body[1400];
    tv_ui_fmt(body, sizeof(body), TV_UI_ERR_SAVE_CONFIG_LINUX, "path", w->paths.config, NULL);
    show_message(GTK_WINDOW(w->window), "TextVN", body);
}

/* ---- Đổ dữ liệu lên widget ---- */

static void set_active(GtkWidget *chk, int value) {
    gtk_check_button_set_active(GTK_CHECK_BUTTON(chk), value ? TRUE : FALSE);
}

/* ENT-POLICY-1: mục bị chính sách quản trị toàn máy khoá ⇒ làm mờ + chú thích; luật khoá MỘT nguồn trong
 * Rust (`ime_policy_is_locked`, G22). Bộ gõ luôn áp chính sách khi nạp cấu hình; ở đây chỉ hiển thị. */
static void apply_policy_locks(TvWin *w) {
    struct {
        GtkWidget *widget;
        const char *key;
    } map[] = {
        {w->dd_method, "method"},
        {w->dd_charset, "output_charset"},
        {w->dd_assist_mode, "assist.mode"},
        {w->rad_new, "diacritic_style"},
        {w->rad_old, "diacritic_style"},
        {w->chk_restore, "auto_restore_english"},
        {w->chk_free, "free_marking"},
        {w->chk_capitalize, "auto_capitalize"},
        {w->chk_quick, "quick_telex"},
        {w->chk_macro_off, "allow_macro_when_vi_off"},
        {w->chk_suggest, "suggest.enabled"},
        {w->chk_emoji_inline, "suggest.emoji_inline"},
        {w->chk_math, "math.enabled"},
        {w->chk_style, "style_profile.enabled"},
    };
    gboolean any = FALSE;
    for (size_t i = 0; i < sizeof(map) / sizeof(map[0]); i++) {
        if (map[i].widget && ime_policy_is_locked(map[i].key) == 1) {
            gtk_widget_set_sensitive(map[i].widget, FALSE);
            gtk_widget_set_tooltip_text(map[i].widget, TV_UI_POLICY_LOCKED_TOOLTIP);
            any = TRUE;
        }
    }
    if (any) {
        gchar *lower = g_utf8_strdown(TV_UI_POLICY_LOCKED_TOOLTIP, -1);
        char title_buf[256];
        tv_ui_fmt(title_buf, sizeof(title_buf), TV_UI_TITLE_PANEL_LOCKED_LINUX, "lock", lower, NULL);
        gchar *title = g_strdup(title_buf);
        gtk_window_set_title(GTK_WINDOW(w->window), title);
        g_free(title);
        g_free(lower);
    }
}

static void populate(TvWin *w) {
    tv_snapshot s;
    tv_snapshot_load(&s, &w->paths);
    w->updating = TRUE;
    gtk_drop_down_set_selected(GTK_DROP_DOWN(w->dd_charset), (guint)s.charset);
    gtk_drop_down_set_selected(GTK_DROP_DOWN(w->dd_method), (guint)s.method);
    gtk_drop_down_set_selected(GTK_DROP_DOWN(w->dd_assist_mode), (guint)s.assist_mode);
    if (s.assist_mode >= 0 && s.assist_mode < TV_ASSIST_MODE_COUNT)
        gtk_label_set_text(GTK_LABEL(w->lbl_assist_hint), tv_assist_mode_hints[s.assist_mode]);
    set_active(w->chk_enabled, s.vi_enabled);
    set_active(s.new_diacritic ? w->rad_new : w->rad_old, 1);
    set_active(w->chk_restore, s.auto_restore_english);
    set_active(w->chk_free, s.free_marking);
    set_active(w->chk_capitalize, s.auto_capitalize);
    set_active(w->chk_quick, s.quick_telex);
    set_active(w->chk_macro_off, s.allow_macro_when_vi_off);
    set_active(w->chk_suggest, s.suggest_enabled);
    set_active(w->chk_emoji_inline, s.suggest_emoji_inline);
    set_active(w->chk_math, s.math_enabled);
    set_active(w->chk_style, s.style_profile_enabled);
    {
        /* Cùng định dạng với Windows (`style_stats_text`) và macOS. */
        char stats[320];
        char words[16], corrections[16], pct[16], chars[16], fixes[16];
        g_snprintf(words, sizeof(words), "%u", s.style_words);
        g_snprintf(corrections, sizeof(corrections), "%u", s.style_corrections);
        g_snprintf(pct, sizeof(pct), "%u", s.rsi_rate_pct);
        g_snprintf(chars, sizeof(chars), "%u", s.rsi_chars_saved);
        g_snprintf(fixes, sizeof(fixes), "%u", s.rsi_sel_fixes);
        size_t used = tv_ui_fmt(stats, sizeof(stats), TV_UI_RSI_LINE, "words", words,
                                "corrections", corrections, "pct", pct, "chars", chars, NULL);
        if (s.rsi_sel_fixes > 0) {
            tv_ui_fmt(stats + used, sizeof(stats) - used, TV_UI_RSI_SEL_SUFFIX, "fixes", fixes, NULL);
        }
        gtk_label_set_text(GTK_LABEL(w->lbl_style_stats), stats);
        gtk_widget_set_sensitive(w->btn_style_clear, s.style_words || s.style_corrections ||
                                                         s.rsi_chars_saved || s.rsi_rate_pct ||
                                                         s.rsi_sel_fixes);
    }
    apply_policy_locks(w);
    w->updating = FALSE;
}

/* ---- Thao tác người dùng → lưu ngay ---- */

static void on_dropdown(GtkDropDown *dd, GParamSpec *pspec, TvWin *w) {
    (void)pspec;
    if (w->updating) return;
    guint idx = gtk_drop_down_get_selected(dd);
    int rc;
    if (GTK_WIDGET(dd) == w->dd_charset) {
        if (idx >= TV_CHARSET_COUNT) return;
        rc = tv_config_set_str(&w->paths, "output_charset", tv_charset_values[idx]);
    } else if (GTK_WIDGET(dd) == w->dd_assist_mode) {
        if (idx >= TV_ASSIST_MODE_COUNT) return;
        rc = tv_config_set_assist_mode(&w->paths, (int)idx);
        gtk_label_set_text(GTK_LABEL(w->lbl_assist_hint), tv_assist_mode_hints[idx]);
    } else {
        if (idx >= TV_METHOD_COUNT) return;
        rc = tv_config_set_str(&w->paths, "method", tv_method_values[idx]);
    }
    if (rc != 0) save_failed(w);
}

static void on_check(GtkCheckButton *btn, TvWin *w) {
    if (w->updating) return;
    const gboolean on = gtk_check_button_get_active(btn);
    GtkWidget *wid = GTK_WIDGET(btn);
    int rc = 0;
    if (wid == w->chk_enabled) {
        rc = tv_state_set_enabled(&w->paths, on);
    } else if (wid == w->rad_new || wid == w->rad_old) {
        if (!on) return; /* nút radio vừa bị bỏ chọn — nút kia sẽ báo */
        rc = tv_config_set_str(&w->paths, "diacritic_style", wid == w->rad_new ? "new" : "old");
    } else {
        const char *key = g_object_get_data(G_OBJECT(btn), "tv-key");
        if (!key) return;
        rc = tv_config_set_bool(&w->paths, key, on);
    }
    if (rc != 0) save_failed(w);
}

/* Xác nhận xoá dữ liệu học (không hoàn tác) — mặc định "Không", như Windows. */
static void on_clear_confirmed(GtkButton *b, TvWin *w) {
    GtkWidget *dlg = GTK_WIDGET(g_object_get_data(G_OBJECT(b), "tv-dialog"));
    if (tv_config_clear_learned(&w->paths) != 0) save_failed(w);
    populate(w);
    if (dlg) gtk_window_destroy(GTK_WINDOW(dlg));
}

static void on_style_clear(GtkButton *b, TvWin *w) {
    (void)b;
    GtkWidget *dlg = gtk_window_new();
    gtk_window_set_title(GTK_WINDOW(dlg), TV_UI_CONFIRM_CLEAR_TITLE);
    gtk_window_set_transient_for(GTK_WINDOW(dlg), GTK_WINDOW(w->window));
    gtk_window_set_modal(GTK_WINDOW(dlg), TRUE);
    gtk_window_set_resizable(GTK_WINDOW(dlg), FALSE);
    gtk_window_set_destroy_with_parent(GTK_WINDOW(dlg), TRUE);
    GtkWidget *box = gtk_box_new(GTK_ORIENTATION_VERTICAL, 12);
    gtk_widget_set_margin_start(box, 18);
    gtk_widget_set_margin_end(box, 18);
    gtk_widget_set_margin_top(box, 18);
    gtk_widget_set_margin_bottom(box, 12);
    GtkWidget *label = gtk_label_new(
        TV_UI_CONFIRM_CLEAR_BODY);
    gtk_label_set_wrap(GTK_LABEL(label), TRUE);
    gtk_label_set_max_width_chars(GTK_LABEL(label), 70);
    gtk_label_set_xalign(GTK_LABEL(label), 0.0f);
    gtk_box_append(GTK_BOX(box), label);
    GtkWidget *row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 8);
    gtk_widget_set_halign(row, GTK_ALIGN_END);
    GtkWidget *no = gtk_button_new_with_label(TV_UI_BTN_NO);
    GtkWidget *yes = gtk_button_new_with_label(TV_UI_BTN_DELETE);
    g_object_set_data(G_OBJECT(yes), "tv-dialog", dlg);
    g_signal_connect_swapped(no, "clicked", G_CALLBACK(gtk_window_destroy), dlg);
    g_signal_connect(yes, "clicked", G_CALLBACK(on_clear_confirmed), w);
    gtk_box_append(GTK_BOX(row), no);
    gtk_box_append(GTK_BOX(row), yes);
    gtk_box_append(GTK_BOX(box), row);
    gtk_window_set_child(GTK_WINDOW(dlg), box);
    gtk_window_set_default_widget(GTK_WINDOW(dlg), no);
    add_escape_closes(dlg);
    gtk_window_present(GTK_WINDOW(dlg));
}

static void on_default(GtkButton *b, TvWin *w) {
    (void)b;
    if (tv_config_reset_defaults(&w->paths) != 0) save_failed(w);
    populate(w);
}

static void on_help(GtkButton *b, TvWin *w) {
    (void)b;
    present_info_dialog(GTK_WINDOW(w->window), TV_UI_TITLE_HELP, tv_help_text, TRUE);
}

static void on_about(GtkButton *b, TvWin *w) {
    (void)b;
    char body[1024];
    g_snprintf(body, sizeof(body), "TextVN %s\n%s", TEXTVN_VERSION, tv_about_text);
    show_message(GTK_WINDOW(w->window), TV_UI_TITLE_ABOUT, body);
}

static void on_close(GtkButton *b, TvWin *w) {
    (void)b;
    gtk_window_close(GTK_WINDOW(w->window));
}

/* ---- Cửa sổ Gõ tắt & Từ điển (gộp 2 tab — đồng nhất Windows/macOS) ---- */

static void on_tabs_destroy(GtkWidget *win, TvWin *w) {
    (void)win;
    w->tabs_window = NULL;
    w->tabs = NULL;
    w->macro_view = NULL;
    w->rad_tab = NULL;
    w->words_view = NULL;
}

/* Lưu cả hai bảng; TRUE nếu cả hai đều ổn. */
static gboolean tabs_save_all(TvWin *w) {
    GtkTextBuffer *mbuf = gtk_text_view_get_buffer(GTK_TEXT_VIEW(w->macro_view));
    GtkTextIter start, end;
    gtk_text_buffer_get_bounds(mbuf, &start, &end);
    char *text = gtk_text_buffer_get_text(mbuf, &start, &end, FALSE);
    const gboolean space = !gtk_check_button_get_active(GTK_CHECK_BUTTON(w->rad_tab));
    uint32_t line = 0;
    const char *msg = NULL;
    int rc = tv_macros_save(&w->paths, text, space, &line, &msg);
    g_free(text);
    if (rc > 0) {
        /* Bôi đen dòng sai để sửa ngay. */
        GtkTextIter ls, le;
        if (line > 0) {
            gtk_text_buffer_get_iter_at_line(mbuf, &ls, (int)line - 1);
            le = ls;
            if (!gtk_text_iter_ends_line(&le)) gtk_text_iter_forward_to_line_end(&le);
            gtk_text_buffer_select_range(mbuf, &ls, &le);
            gtk_text_view_scroll_to_iter(GTK_TEXT_VIEW(w->macro_view), &ls, 0.1, FALSE, 0, 0);
        }
        char body[512];
        char line_buf[16];
        g_snprintf(line_buf, sizeof(line_buf), "%u", line);
        tv_ui_fmt(body, sizeof(body), TV_UI_MACRO_INVALID_BODY_LINUX, "line", line_buf, "msg",
                  msg ? msg : TV_UI_MACRO_INVALID_FALLBACK_LINUX, NULL);
        show_message(GTK_WINDOW(w->tabs_window), TV_UI_MACRO_INVALID_TITLE_LINUX, body);
        if (w->tabs) gtk_notebook_set_current_page(GTK_NOTEBOOK(w->tabs), 0);
        gtk_widget_grab_focus(w->macro_view);
        return FALSE;
    }
    if (rc < 0) {
        save_failed(w);
        return FALSE;
    }
    GtkTextBuffer *wbuf = gtk_text_view_get_buffer(GTK_TEXT_VIEW(w->words_view));
    gtk_text_buffer_get_bounds(wbuf, &start, &end);
    char *wtext = gtk_text_buffer_get_text(wbuf, &start, &end, FALSE);
    int wrc = tv_english_words_save(&w->paths, wtext);
    g_free(wtext);
    if (wrc != 0) {
        show_message(GTK_WINDOW(w->tabs_window), TV_UI_WORDS_SAVE_FAILED_TITLE_LINUX,
                     TV_UI_WORDS_SAVE_FAILED_BODY_LINUX);
        if (w->tabs) gtk_notebook_set_current_page(GTK_NOTEBOOK(w->tabs), 1);
        return FALSE;
    }
    return TRUE;
}

static void on_tabs_save(GtkButton *b, TvWin *w) {
    (void)b;
    if (tabs_save_all(w)) gtk_window_destroy(GTK_WINDOW(w->tabs_window));
}

static void on_tabs_cancel(GtkButton *b, TvWin *w) {
    (void)b;
    gtk_window_destroy(GTK_WINDOW(w->tabs_window));
}

static void tabs_page_margins(GtkWidget *page) {
    gtk_widget_set_margin_start(page, 12);
    gtk_widget_set_margin_end(page, 12);
    gtk_widget_set_margin_top(page, 12);
    gtk_widget_set_margin_bottom(page, 12);
}

static GtkWidget *build_macro_page(TvWin *w) {
    int space = 0;
    char *text = tv_macros_load(&w->paths, &space);

    GtkWidget *page = gtk_box_new(GTK_ORIENTATION_VERTICAL, 8);
    tabs_page_margins(page);

    GtkWidget *hint = gtk_label_new(
        TV_UI_HINT_MACROS);
    gtk_label_set_xalign(GTK_LABEL(hint), 0.0f);
    gtk_box_append(GTK_BOX(page), hint);

    GtkWidget *scroll = gtk_scrolled_window_new();
    gtk_widget_set_vexpand(scroll, TRUE);
    gtk_scrolled_window_set_has_frame(GTK_SCROLLED_WINDOW(scroll), TRUE);
    w->macro_view = gtk_text_view_new();
    gtk_text_view_set_monospace(GTK_TEXT_VIEW(w->macro_view), TRUE);
    gtk_text_buffer_set_text(gtk_text_view_get_buffer(GTK_TEXT_VIEW(w->macro_view)),
                             text ? text : "", -1);
    ime_settings_string_free(text);
    gtk_scrolled_window_set_child(GTK_SCROLLED_WINDOW(scroll), w->macro_view);
    gtk_box_append(GTK_BOX(page), scroll);

    GtkWidget *row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 8);
    gtk_box_append(GTK_BOX(row), gtk_label_new(TV_UI_LBL_MACRO_END_KEY));
    w->rad_tab = gtk_check_button_new_with_label("Tab");
    GtkWidget *rad_space = gtk_check_button_new_with_label("Space");
    gtk_check_button_set_group(GTK_CHECK_BUTTON(rad_space), GTK_CHECK_BUTTON(w->rad_tab));
    gtk_check_button_set_active(GTK_CHECK_BUTTON(space ? rad_space : w->rad_tab), TRUE);
    gtk_box_append(GTK_BOX(row), w->rad_tab);
    gtk_box_append(GTK_BOX(row), rad_space);
    gtk_box_append(GTK_BOX(page), row);
    return page;
}

static GtkWidget *build_words_page(TvWin *w) {
    char *text = tv_english_words_load(&w->paths);

    GtkWidget *page = gtk_box_new(GTK_ORIENTATION_VERTICAL, 8);
    tabs_page_margins(page);

    GtkWidget *hint = gtk_label_new(
        TV_UI_HINT_ENGLISH_WORDS);
    gtk_label_set_xalign(GTK_LABEL(hint), 0.0f);
    gtk_box_append(GTK_BOX(page), hint);

    GtkWidget *scroll = gtk_scrolled_window_new();
    gtk_widget_set_vexpand(scroll, TRUE);
    gtk_scrolled_window_set_has_frame(GTK_SCROLLED_WINDOW(scroll), TRUE);
    w->words_view = gtk_text_view_new();
    gtk_text_view_set_monospace(GTK_TEXT_VIEW(w->words_view), TRUE);
    gtk_text_buffer_set_text(gtk_text_view_get_buffer(GTK_TEXT_VIEW(w->words_view)),
                             text ? text : "", -1);
    ime_settings_string_free(text);
    gtk_scrolled_window_set_child(GTK_SCROLLED_WINDOW(scroll), w->words_view);
    gtk_box_append(GTK_BOX(page), scroll);
    return page;
}

static void on_words_tabs(GtkButton *b, TvWin *w) {
    (void)b;
    if (w->tabs_window) {
        gtk_window_present(GTK_WINDOW(w->tabs_window));
        return;
    }

    GtkWidget *win = gtk_window_new();
    w->tabs_window = win;
    gtk_window_set_title(GTK_WINDOW(win), TV_UI_WORDS_WINDOW_TITLE);
    gtk_window_set_transient_for(GTK_WINDOW(win), GTK_WINDOW(w->window));
    gtk_window_set_modal(GTK_WINDOW(win), TRUE);
    gtk_window_set_destroy_with_parent(GTK_WINDOW(win), TRUE);
    gtk_window_set_default_size(GTK_WINDOW(win), 640, 480);
    w->tabs_destroy_id = g_signal_connect(win, "destroy", G_CALLBACK(on_tabs_destroy), w);
    add_escape_closes(win);

    GtkWidget *outer = gtk_box_new(GTK_ORIENTATION_VERTICAL, 0);

    GtkWidget *nb = gtk_notebook_new();
    w->tabs = nb;
    gtk_widget_set_vexpand(nb, TRUE);
    gtk_notebook_append_page(GTK_NOTEBOOK(nb), build_macro_page(w), gtk_label_new(TV_UI_TAB_MACROS));
    gtk_notebook_append_page(GTK_NOTEBOOK(nb), build_words_page(w), gtk_label_new(TV_UI_TAB_ENGLISH_WORDS));
    gtk_box_append(GTK_BOX(outer), nb);

    GtkWidget *row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 8);
    gtk_widget_set_margin_start(row, 12);
    gtk_widget_set_margin_end(row, 12);
    gtk_widget_set_margin_top(row, 8);
    gtk_widget_set_margin_bottom(row, 12);
    GtkWidget *spacer = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 0);
    gtk_widget_set_hexpand(spacer, TRUE);
    gtk_box_append(GTK_BOX(row), spacer);
    GtkWidget *cancel = gtk_button_new_with_label(TV_UI_BTN_CANCEL);
    g_signal_connect(cancel, "clicked", G_CALLBACK(on_tabs_cancel), w);
    gtk_widget_add_css_class(cancel, "flat");
    gtk_box_append(GTK_BOX(row), cancel);
    GtkWidget *save = gtk_button_new_with_label(TV_UI_BTN_SAVE);
    g_signal_connect(save, "clicked", G_CALLBACK(on_tabs_save), w);
    gtk_widget_add_css_class(save, "suggested-action");
    gtk_box_append(GTK_BOX(row), save);
    gtk_box_append(GTK_BOX(outer), row);

    gtk_window_set_child(GTK_WINDOW(win), outer);
    gtk_window_present(GTK_WINDOW(win));
    gtk_widget_grab_focus(w->macro_view);
}

/* ---- Theo dõi config.json / state.json ---- */

static gboolean is_settings_file(GFile *f) {
    if (!f) return FALSE;
    char *name = g_file_get_basename(f);
    gboolean hit = name && (strcmp(name, "config.json") == 0 || strcmp(name, "state.json") == 0);
    g_free(name);
    return hit;
}

static void on_dir_changed(GFileMonitor *m, GFile *file, GFile *other, GFileMonitorEvent ev,
                           TvWin *w) {
    (void)m;
    switch (ev) {
    case G_FILE_MONITOR_EVENT_CHANGES_DONE_HINT:
    case G_FILE_MONITOR_EVENT_CREATED:
    case G_FILE_MONITOR_EVENT_RENAMED:
    case G_FILE_MONITOR_EVENT_MOVED_IN:
        if (is_settings_file(file) || is_settings_file(other)) populate(w);
        break;
    default:
        break;
    }
}

static void watch_config_dir(TvWin *w) {
    char *dir = g_path_get_dirname(w->paths.config);
    g_mkdir_with_parents(dir, 0700);
    GFile *d = g_file_new_for_path(dir);
    w->monitor = g_file_monitor_directory(d, G_FILE_MONITOR_WATCH_MOVES, NULL, NULL);
    if (w->monitor) g_signal_connect(w->monitor, "changed", G_CALLBACK(on_dir_changed), w);
    g_object_unref(d);
    g_free(dir);
}

static void tv_win_free(gpointer data) {
    TvWin *w = data;
    /* C7 (audit): cua so con (Tu dien EN / Go tat) giu con tro w va ghi vao w khi
     * "destroy" phat ra. Ngat handler + huy cua so con TRUOC khi free TvWin de
     * khong con callback nao cham vao vung nho da giai phong. */
    if (w->tabs_window) {
        if (w->tabs_destroy_id) {
            g_signal_handler_disconnect(w->tabs_window, w->tabs_destroy_id);
            w->tabs_destroy_id = 0;
        }
        gtk_window_destroy(GTK_WINDOW(w->tabs_window));
        w->tabs_window = NULL;
    }
    if (w->monitor) {
        g_signal_handlers_disconnect_by_data(w->monitor, w);
        g_file_monitor_cancel(w->monitor);
        g_object_unref(w->monitor);
    }
    g_free(w);
}

/* ---- Dựng cửa sổ ---- */

static GtkWidget *framed_grid(GtkWidget *parent_box, const char *title) {
    GtkWidget *frame = gtk_frame_new(title);
    GtkWidget *grid = gtk_grid_new();
    gtk_grid_set_row_spacing(GTK_GRID(grid), 8);
    gtk_grid_set_column_spacing(GTK_GRID(grid), 24);
    gtk_grid_set_column_homogeneous(GTK_GRID(grid), TRUE);
    gtk_widget_set_margin_start(grid, 12);
    gtk_widget_set_margin_end(grid, 12);
    gtk_widget_set_margin_top(grid, 8);
    gtk_widget_set_margin_bottom(grid, 10);
    gtk_frame_set_child(GTK_FRAME(frame), grid);
    gtk_box_append(GTK_BOX(parent_box), frame);
    return grid;
}

static GtkWidget *option(TvWin *w, GtkWidget *grid, const char *label, const char *key, int col,
                         int row) {
    GtkWidget *chk = gtk_check_button_new_with_label(label);
    if (key) g_object_set_data(G_OBJECT(chk), "tv-key", (gpointer)key);
    g_signal_connect(chk, "toggled", G_CALLBACK(on_check), w);
    gtk_grid_attach(GTK_GRID(grid), chk, col, row, 1, 1);
    return chk;
}

static GtkWidget *labeled_dropdown(TvWin *w, GtkWidget *grid, const char *label,
                                   const char *const *items, int col, int row) {
    GtkWidget *box = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 8);
    GtkWidget *l = gtk_label_new(label);
    gtk_label_set_xalign(GTK_LABEL(l), 0.0f);
    gtk_box_append(GTK_BOX(box), l);
    GtkWidget *dd = gtk_drop_down_new_from_strings(items);
    gtk_widget_set_hexpand(dd, TRUE);
    gtk_box_append(GTK_BOX(box), dd);
    g_signal_connect(dd, "notify::selected", G_CALLBACK(on_dropdown), w);
    gtk_grid_attach(GTK_GRID(grid), box, col, row, 1, 1);
    return dd;
}

/* Nút có biểu tượng + gợi ý (tooltip) — parity Windows/macOS (R2-156). */
static GtkWidget *button(GtkWidget *row, const char *icon, const char *label, const char *hint,
                         GCallback cb, TvWin *w) {
    GtkWidget *b = gtk_button_new();
    GtkWidget *box = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 6);
    gtk_box_append(GTK_BOX(box), gtk_image_new_from_icon_name(icon));
    gtk_box_append(GTK_BOX(box), gtk_label_new(label));
    gtk_button_set_child(GTK_BUTTON(b), box);
    gtk_widget_set_tooltip_text(b, hint);
    g_signal_connect(b, "clicked", cb, w);
    gtk_box_append(GTK_BOX(row), b);
    return b;
}

GtkWidget *textvn_settings_window_create(GtkApplication *app, const char *custom_config_path) {
    GtkWindow *existing = gtk_application_get_active_window(app);
    if (existing) return GTK_WIDGET(existing);

    TvWin *w = g_new0(TvWin, 1);
    if (tv_paths_resolve(&w->paths, custom_config_path) != 0) {
        g_free(w);
        return NULL;
    }

    w->window = gtk_application_window_new(app);
    gtk_window_set_title(GTK_WINDOW(w->window), TV_UI_TITLE_SETTINGS);
    gtk_window_set_icon_name(GTK_WINDOW(w->window), "textvn_v");
    gtk_window_set_resizable(GTK_WINDOW(w->window), FALSE);
    g_object_set_data_full(G_OBJECT(w->window), "tv-win", w, tv_win_free);
    add_escape_closes(w->window);

    GtkWidget *main_box = gtk_box_new(GTK_ORIENTATION_VERTICAL, 10);
    gtk_widget_set_margin_start(main_box, 12);
    gtk_widget_set_margin_end(main_box, 12);
    gtk_widget_set_margin_top(main_box, 12);
    gtk_widget_set_margin_bottom(main_box, 12);
    gtk_window_set_child(GTK_WINDOW(w->window), main_box);

    /* 1. Điều khiển */
    GtkWidget *g1 = framed_grid(main_box, TV_UI_GRP_CONTROL);
    w->dd_charset = labeled_dropdown(w, g1, TV_UI_LBL_CHARSET, tv_charset_labels, 0, 0);
    w->dd_method = labeled_dropdown(w, g1, TV_UI_LBL_METHOD, tv_method_labels, 1, 0);
    GtkWidget *hk = gtk_label_new(TV_UI_LBL_SWITCH_KEY "   " TV_UI_VAL_SWITCH_KEY);
    gtk_label_set_xalign(GTK_LABEL(hk), 0.0f);
    gtk_grid_attach(GTK_GRID(g1), hk, 0, 1, 2, 1);

    /* 2. Tùy chọn gõ — cùng vị trí với Windows */
    GtkWidget *g2 = framed_grid(main_box, TV_UI_GRP_TYPING);
    w->chk_enabled = option(w, g2, TV_UI_CHK_VIETNAMESE, NULL, 0, 0);
    w->rad_new = option(w, g2, TV_UI_RADIO_DIACRITIC_NEW, NULL, 1, 0);
    w->chk_restore = option(w, g2, TV_UI_CHK_AUTO_RESTORE_ENGLISH, "auto_restore_english", 0, 1);
    w->rad_old = option(w, g2, TV_UI_RADIO_DIACRITIC_OLD, NULL, 1, 1);
    gtk_check_button_set_group(GTK_CHECK_BUTTON(w->rad_old), GTK_CHECK_BUTTON(w->rad_new));
    w->chk_free = option(w, g2, TV_UI_CHK_FREE_MARKING, "free_marking", 0, 2);
    w->chk_capitalize = option(w, g2, TV_UI_CHK_AUTO_CAPITALIZE, "auto_capitalize", 1, 2);
    w->chk_quick = option(w, g2, TV_UI_CHK_QUICK_TELEX, "quick_telex", 0, 3);
    w->chk_macro_off =
        option(w, g2, TV_UI_CHK_MACRO_VI_OFF, "allow_macro_when_vi_off", 1, 3);
    /* P6 (parity Windows/macOS): dự đoán văn bản — opt-in, mặc định TẮT.
     * Thiếu toggle này trên Linux làm dự đoán KHÔNG THỂ bật (bug 0.2.49). */
    w->chk_suggest =
        option(w, g2, TV_UI_CHK_SUGGEST, "suggest.enabled", 0, 4);
    /* P11: Math & Science — cột phải cùng hàng với "Gợi ý hoàn tất từ" (parity Windows). */
    w->chk_math = option(w, g2, TV_UI_NAME_MATH_SCIENCE, "math.enabled", 1, 4);
    /* EMOJI-6a: gợi ý emoji inline khi gõ ':' — nhãn chung 3 OS (strings.toml), mặc định BẬT. */
    w->chk_emoji_inline =
        option(w, g2, TV_UI_CHK_EMOJI_INLINE, "suggest.emoji_inline", 0, 5);

    /* 3. Trợ lý ngữ pháp (AS-060) — cùng nhãn/thứ tự với Windows & macOS */
    GtkWidget *g3 = framed_grid(main_box, TV_UI_GRP_ASSIST);
    /* Một lựa chọn duy nhất Chế độ (0.2.75): chế độ tự sửa luôn chỉ sửa lỗi chắc chắn —
     * không còn ô thứ hai gây nhầm. Dòng mô tả dưới ô giải thích chế độ đang chọn. */
    w->dd_assist_mode = labeled_dropdown(w, g3, TV_UI_LBL_MODE, tv_assist_mode_labels, 0, 0);
    {
        /* Ô Chế độ chiếm cả hai cột (không còn ô thứ hai bên phải). */
        GtkWidget *mode_row = gtk_widget_get_parent(w->dd_assist_mode);
        g_object_ref(mode_row);
        gtk_grid_remove(GTK_GRID(g3), mode_row);
        gtk_grid_attach(GTK_GRID(g3), mode_row, 0, 0, 2, 1);
        g_object_unref(mode_row);
    }
    w->lbl_assist_hint = gtk_label_new("");
    gtk_label_set_xalign(GTK_LABEL(w->lbl_assist_hint), 0.0f);
    gtk_label_set_ellipsize(GTK_LABEL(w->lbl_assist_hint), PANGO_ELLIPSIZE_END); /* một dòng */
    gtk_widget_add_css_class(w->lbl_assist_hint, "dim-label");
    gtk_grid_attach(GTK_GRID(g3), w->lbl_assist_hint, 0, 1, 2, 1);
    /* Tự học (P7) + Dream RSI (P10) — cùng nhãn/thứ tự với Windows & macOS. Công tắt ghi qua
     * khoá `style_profile.enabled` (SettingsDoc tự đánh dấu `decided`). */
    w->chk_style = option(w, g3, TV_UI_CHK_STYLE_PROFILE,
                          "style_profile.enabled", 0, 2);
    {
        GtkWidget *clear_row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 0);
        gtk_widget_set_halign(clear_row, GTK_ALIGN_END);
        w->btn_style_clear = button(clear_row, "edit-clear-symbolic", TV_UI_BTN_STYLE_CLEAR,
                                    TV_UI_TIP_CLEAR_LEARNED,
                                    G_CALLBACK(on_style_clear), w);
        gtk_grid_attach(GTK_GRID(g3), clear_row, 1, 2, 1, 1);
    }
    w->lbl_style_stats = gtk_label_new("");
    gtk_label_set_xalign(GTK_LABEL(w->lbl_style_stats), 0.0f);
    gtk_grid_attach(GTK_GRID(g3), w->lbl_style_stats, 0, 3, 2, 1);

    /* 4. Hàng nút: thông tin/công cụ (trái) · thao tác (phải) */
    GtkWidget *row = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 8);
    gtk_widget_set_margin_top(row, 4);
    button(row, "help-browser-symbolic", TV_UI_BTN_HELP,
           TV_UI_TIP_HELP, G_CALLBACK(on_help), w);
    button(row, "dialog-information-symbolic", TV_UI_BTN_ABOUT,
           TV_UI_TIP_ABOUT, G_CALLBACK(on_about), w);
    button(row, "input-keyboard-symbolic", TV_UI_BTN_WORDS,
           TV_UI_BTN_WORDS_HINT,
           G_CALLBACK(on_words_tabs), w);
    GtkWidget *spacer = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 0);
    gtk_widget_set_hexpand(spacer, TRUE);
    gtk_box_append(GTK_BOX(row), spacer);
    button(row, "edit-undo-symbolic", TV_UI_BTN_DEFAULTS,
           TV_UI_TIP_DEFAULTS, G_CALLBACK(on_default), w);
    GtkWidget *close = button(row, "window-close-symbolic", TV_UI_BTN_CLOSE,
                              TV_UI_TIP_CLOSE_LINUX,
                              G_CALLBACK(on_close), w);
    gtk_window_set_default_widget(GTK_WINDOW(w->window), close);
    gtk_box_append(GTK_BOX(main_box), row);

    populate(w);
    watch_config_dir(w);

    tv_snapshot s;
    tv_snapshot_load(&s, &w->paths);
    if (s.config_was_corrupt) {
        show_message(GTK_WINDOW(w->window), "TextVN", TV_UI_CONFIG_CORRUPT_BODY_LINUX);
    }
    return w->window;
}
