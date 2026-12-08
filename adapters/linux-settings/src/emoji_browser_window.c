/* emoji_browser_window.c — EMOJI-6e (P0-11 §3): cửa sổ "Bảng Emoji đầy đủ" GTK (3 & 4).
 *
 * Một nguồn với Windows/macOS: toàn bộ logic (tìm, nhóm, MRU, chi tiết) ở C ABI
 * `ime_emoji_picker_*` (layout IME_EPK_LAYOUT_BROWSER = lưới 10×7 toàn nhóm) và
 * `ime_emoji_entry_detail` (shortcode + từ khoá VI/EN). File này chỉ vẽ GTK + chép clipboard.
 * Chuỗi UI (nhãn nhóm, usage, URL tài liệu) từ ui_strings_generated.h (sinh từ strings.toml). */
#include <gtk/gtk.h>
#include <string.h>

#include "textvn_ffi.h"
#include "ui_strings_generated.h"
#include "emoji_browser_window.h"

#define EB_COLS 10
#define EB_ROWS 7
#define EB_CATS 8

typedef struct {
    GtkWidget *window;
    GtkWidget *flow;       /* GtkFlowBox: lưới emoji */
    GtkWidget *tabs[EB_CATS]; /* nút nhóm */
    GtkWidget *search;     /* ô tìm */
    GtkWidget *detail;     /* khung chi tiết (label) */
    GtkWidget *status;     /* dòng trạng thái / footer */
    ime_emoji_picker *picker;
    ime_instance *inst;
    gchar query[IME_EPK_QUERY_MAX];
} EmojiBrowser;

/* Chép chuỗi C (NUL-terminated, UTF-8) vào đích — KHÔNG dùng static buffer (tránh đè nhau khi
 * một biểu thức gọi nhiều lần). Trả về độ dài byte đã chép (không tính NUL). */
static size_t eb_copy(char *dst, size_t dstcap, const uint8_t *buf, size_t cap) {
    size_t n = 0;
    while (n + 1 < dstcap && n < cap && buf[n] != 0) {
        dst[n] = (char)buf[n];
        ++n;
    }
    dst[n] = 0;
    return n;
}

static void eb_refresh(EmojiBrowser *eb);

static void eb_on_pick(GtkButton *b, gpointer ud) {
    EmojiBrowser *eb = ud;
    if (!eb->picker || !eb->inst) return;
    uint32_t saved_cat = 0;
    int32_t saved_scroll = 0;
    ime_emoji_view_v1 v;
    memset(&v, 0, sizeof v);
    v.abi_version = IME_EMOJI_PICKER_ABI_VERSION;
    if (ime_emoji_picker_view(eb->picker, &v) == IME_OK && v.open) {
        saved_cat = v.category;
        saved_scroll = (int32_t)(v.first_visible / EB_COLS);
    }

    uint32_t idx = GPOINTER_TO_UINT(g_object_get_data(G_OBJECT(b), "eb-idx"));
    uint8_t glyph[IME_EPK_TEXT_MAX];
    size_t n = 0;
    if (ime_emoji_picker_pick(eb->picker, eb->inst, idx, glyph, sizeof glyph, &n) == IME_EPK_COMMIT) {
        char g[IME_EPK_TEXT_MAX];
        eb_copy(g, sizeof g, glyph, n);
#if GTK_MAJOR_VERSION >= 4
        gdk_clipboard_set_text(gtk_widget_get_clipboard(eb->window), g);
#else
        GtkClipboard *cb = gtk_widget_get_clipboard(eb->window, GDK_SELECTION_CLIPBOARD);
        gtk_clipboard_set_text(cb, g, -1);
#endif
        char msg[160];
        tv_ui_fmt(msg, sizeof msg, TV_UI_EMOJI_COPIED, "glyph", g, "paste", "Ctrl+V", NULL);
        gtk_label_set_text(GTK_LABEL(eb->status), msg);
    }
    /* E174: pick đóng picker nên mở lại + khôi phục nhóm/tìm kiếm/cuộn để chọn tiếp nhiều lần. */
    ime_emoji_picker_open(eb->picker, eb->inst);
    if (eb->query[0] != '\0') {
        for (const gchar *p = eb->query; *p; p = g_utf8_next_char(p)) {
            gunichar ch = g_utf8_get_char(p);
            ime_emoji_picker_key(eb->picker, eb->inst, IME_EPK_KEY_CHAR, (uint32_t)ch, NULL, 0, NULL);
        }
    } else if (saved_cat != 0) {
        ime_emoji_picker_switch_category(eb->picker, eb->inst, saved_cat);
    }
    if (saved_scroll > 0) {
        ime_emoji_picker_scroll(eb->picker, saved_scroll);
    }
    eb_refresh(eb);
}

static void eb_refresh(EmojiBrowser *eb) {
    if (!eb->picker) return;
    ime_emoji_view_v1 v;
    memset(&v, 0, sizeof v);
    v.abi_version = IME_EMOJI_PICKER_ABI_VERSION;
    if (ime_emoji_picker_view(eb->picker, &v) != IME_OK || !v.open) return;

    /* Xoá con cũ của flow rồi đổ trang hiện (tối đa 70 mục = 10×7). */
#if GTK_MAJOR_VERSION >= 4
    while (gtk_flow_box_get_child_at_index(GTK_FLOW_BOX(eb->flow), 0) != NULL) {
        GtkWidget *old_child = GTK_WIDGET(gtk_flow_box_get_child_at_index(GTK_FLOW_BOX(eb->flow), 0));
        gtk_flow_box_remove(GTK_FLOW_BOX(eb->flow), old_child);
    }
#else
    GList *children = gtk_container_get_children(GTK_CONTAINER(eb->flow));
    for (GList *l = children; l; l = l->next) gtk_widget_destroy(GTK_WIDGET(l->data));
    g_list_free(children);
#endif

    for (uint32_t k = 0; k < v.count; ++k) {
        uint32_t idx = v.first_visible + k;
        char glyph[IME_EPK_TEXT_MAX];
        char short_[IME_EPK_TEXT_MAX];
        eb_copy(glyph, sizeof glyph, v.items[k].glyph, IME_EPK_TEXT_MAX);
        eb_copy(short_, sizeof short_, v.items[k].shortcode, IME_EPK_TEXT_MAX);
        GtkWidget *btn = gtk_button_new_with_label(glyph);
        gtk_widget_set_tooltip_text(btn, short_);
        g_object_set_data(G_OBJECT(btn), "eb-idx", GUINT_TO_POINTER(idx));
        g_signal_connect(btn, "clicked", G_CALLBACK(eb_on_pick), eb);
#if GTK_MAJOR_VERSION >= 4
        gtk_flow_box_insert(GTK_FLOW_BOX(eb->flow), btn, -1); /* GTK4 tự bọc FlowBoxChild */
#else
        GtkWidget *child = gtk_flow_box_child_new();
        gtk_container_add(GTK_CONTAINER(child), btn);
        gtk_flow_box_insert(GTK_FLOW_BOX(eb->flow), child, -1);
#endif
    }
#if GTK_MAJOR_VERSION < 4
    /* E174: GTK3 cần show_all cho nút mới tạo sau khi đổi nhóm/tìm/pick. */
    gtk_widget_show_all(eb->flow);
#endif

    /* Khung chi tiết mục đang chọn (nếu nằm trong trang hiện). */
    for (uint32_t k = 0; k < v.count; ++k) {
        if (v.first_visible + k == v.selected) {
            char g[IME_EPK_TEXT_MAX];
            eb_copy(g, sizeof g, v.items[k].glyph, IME_EPK_TEXT_MAX);
            ime_emoji_detail_v1 d;
            memset(&d, 0, sizeof d);
            d.abi_version = IME_EMOJI_PICKER_ABI_VERSION;
            if (ime_emoji_entry_detail(v.items[k].glyph, (size_t)strlen(g), &d) == IME_OK) {
                char sc[IME_EPK_TEXT_MAX], vi[IME_EPK_DETAIL_TEXT_MAX], en[IME_EPK_DETAIL_TEXT_MAX];
                char buf[3 * IME_EPK_DETAIL_TEXT_MAX];
                eb_copy(sc, sizeof sc, d.shortcode, IME_EPK_TEXT_MAX);
                eb_copy(vi, sizeof vi, d.vi, IME_EPK_DETAIL_TEXT_MAX);
                eb_copy(en, sizeof en, d.en, IME_EPK_DETAIL_TEXT_MAX);
                /* QA-106 (E150): dòng chú thích DƯỚI lưới, hết bề rộng — glyph + :shortcode: rồi
                 * VI · EN (bỏ khung 130 px bên phải: cắt chữ, tốn chỗ). */
                if (vi[0] && en[0])
                    g_snprintf(buf, sizeof buf, "%s   :%s:   %s  \u00b7  %s", g, sc, vi, en);
                else
                    g_snprintf(buf, sizeof buf, "%s   :%s:   %s", g, sc, vi[0] ? vi : en);
                gtk_label_set_text(GTK_LABEL(eb->detail), buf);
            }
            break;
        }
    }

    /* Trạng thái tab đang chọn. */
    for (int i = 0; i < EB_CATS; ++i) {
#if GTK_MAJOR_VERSION >= 4
        if ((uint32_t)i == v.category) gtk_widget_add_css_class(eb->tabs[i], "suggested-action");
        else gtk_widget_remove_css_class(eb->tabs[i], "suggested-action");
#else
        GtkStyleContext *ctx = gtk_widget_get_style_context(eb->tabs[i]);
        if ((uint32_t)i == v.category) gtk_style_context_add_class(ctx, "suggested-action");
        else gtk_style_context_remove_class(ctx, "suggested-action");
#endif
    }
}

static void eb_switch_category(GtkButton *b, gpointer ud) {
    EmojiBrowser *eb = ud;
    int cat = GPOINTER_TO_INT(g_object_get_data(G_OBJECT(b), "eb-cat"));
    if (eb->picker && eb->inst) ime_emoji_picker_switch_category(eb->picker, eb->inst, (uint32_t)cat);
    eb_refresh(eb);
}

static void eb_search_changed(GtkSearchEntry *entry, gpointer ud) {
    EmojiBrowser *eb = ud;
#if GTK_MAJOR_VERSION >= 4
    const gchar *text = gtk_editable_get_text(GTK_EDITABLE(entry));
#else
    const gchar *text = gtk_entry_get_text(GTK_ENTRY(entry));
#endif
    if (!eb->picker || !eb->inst) return;
    /* Đồng bộ ô tìm qua ABI: xoá theo số ký tự UTF-8 cũ rồi gõ lại (một nguồn với mọi adapter). */
    glong old_chars = g_utf8_strlen(eb->query, -1);
    for (glong k = 0; k < old_chars; ++k) {
        ime_emoji_picker_key(eb->picker, eb->inst, IME_EPK_KEY_BACKSPACE, 0, NULL, 0, NULL);
    }
    for (const gchar *p = text; *p; ) {
        gunichar ch = g_utf8_get_char(p);
        ime_emoji_picker_key(eb->picker, eb->inst, IME_EPK_KEY_CHAR, (uint32_t)ch, NULL, 0, NULL);
        p = g_utf8_next_char(p);
    }
    g_strlcpy(eb->query, text, sizeof eb->query);
    eb_refresh(eb);
}

#if GTK_MAJOR_VERSION >= 4
static gboolean eb_scroll(GtkEventControllerScroll *c, double dx, double dy, gpointer ud) {
    (void)c;
    (void)dx;
    EmojiBrowser *eb = ud;
    int32_t rows = dy < 0 ? -1 : 1;
    if (eb->picker) ime_emoji_picker_scroll(eb->picker, rows);
    eb_refresh(eb);
    return TRUE;
}
#else
static gboolean eb_scroll(GtkWidget *w, GdkEventScroll *ev, gpointer ud) {
    (void)w;
    EmojiBrowser *eb = ud;
    int32_t rows = 0;
    if (ev->direction == GDK_SCROLL_UP) rows = -1;
    else if (ev->direction == GDK_SCROLL_DOWN) rows = 1;
    else if (ev->direction == GDK_SCROLL_SMOOTH) {
        if (ev->delta_y < 0) rows = -1;
        else if (ev->delta_y > 0) rows = 1;
    }
    if (rows == 0) return FALSE;
    if (eb->picker) ime_emoji_picker_scroll(eb->picker, rows);
    eb_refresh(eb);
    return TRUE;
}
#endif

static void eb_on_destroy(GtkWidget *w, gpointer ud);

#if GTK_MAJOR_VERSION >= 4
static gboolean eb_on_close(GtkWindow *w, gpointer ud) {
    eb_on_destroy(GTK_WIDGET(w), ud);
    gtk_window_destroy(w);
    return TRUE; /* đã tự đóng */
}
#endif

static void eb_on_destroy(GtkWidget *w, gpointer ud) {
    (void)w;
    EmojiBrowser *eb = ud;
    if (eb->picker) ime_emoji_picker_free(eb->picker);
    if (eb->inst) ime_instance_free(eb->inst);
    g_free(eb);
}

void textvn_settings_show_emoji_browser(GtkApplication *app) {
    EmojiBrowser *eb = g_new0(EmojiBrowser, 1);
    if (ime_instance_new(NULL, 0, &eb->inst) != IME_OK) eb->inst = NULL;
    if (!eb->inst || ime_emoji_picker_new(IME_EPK_LAYOUT_BROWSER, &eb->picker) != IME_OK) {
        if (eb->inst) ime_instance_free(eb->inst);
        g_free(eb);
        return;
    }
    ime_emoji_picker_open(eb->picker, eb->inst);

#if GTK_MAJOR_VERSION >= 4
    eb->window = gtk_application_window_new(app);
    gtk_window_set_default_size(GTK_WINDOW(eb->window), 500, 500);
    gtk_window_set_title(GTK_WINDOW(eb->window), TV_UI_TITLE_EMOJI_BROWSER);
    GtkWidget *root = gtk_box_new(GTK_ORIENTATION_VERTICAL, 6);
    gtk_window_set_child(GTK_WINDOW(eb->window), root);
#else
    eb->window = gtk_window_new(GTK_WINDOW_TOPLEVEL);
    /* E174: gắn vào GtkApplication để vòng lặp ứng dụng không thoát ngay trên GTK3. */
    if (app) gtk_application_add_window(app, GTK_WINDOW(eb->window));
    gtk_window_set_default_size(GTK_WINDOW(eb->window), 500, 500);
    gtk_window_set_title(GTK_WINDOW(eb->window), TV_UI_TITLE_EMOJI_BROWSER);
    GtkWidget *root = gtk_box_new(GTK_ORIENTATION_VERTICAL, 6);
    gtk_container_add(GTK_CONTAINER(eb->window), root);
#endif
#if GTK_MAJOR_VERSION >= 4
    gtk_widget_set_margin_top(root, 8);
    gtk_widget_set_margin_bottom(root, 8);
    gtk_widget_set_margin_start(root, 8);
    gtk_widget_set_margin_end(root, 8);
#else
    gtk_container_set_border_width(GTK_CONTAINER(root), 8);
#endif

    /* Tabs 8 nhóm — nhãn/icon sinh từ strings.toml (giống hệt Windows/macOS). */
    GtkWidget *tabbar = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 4);
#if GTK_MAJOR_VERSION >= 4
    gtk_box_append(GTK_BOX(root), tabbar);
#else
    gtk_box_pack_start(GTK_BOX(root), tabbar, FALSE, FALSE, 0);
#endif
    static const char *icons[EB_CATS] = {
        TV_UI_EMOJI_CATEGORY_ICONS_0, TV_UI_EMOJI_CATEGORY_ICONS_1,
        TV_UI_EMOJI_CATEGORY_ICONS_2, TV_UI_EMOJI_CATEGORY_ICONS_3,
        TV_UI_EMOJI_CATEGORY_ICONS_4, TV_UI_EMOJI_CATEGORY_ICONS_5,
        TV_UI_EMOJI_CATEGORY_ICONS_6, TV_UI_EMOJI_CATEGORY_ICONS_7,
    };
    static const char *labels[EB_CATS] = {
        TV_UI_EMOJI_CATEGORY_LABELS_0, TV_UI_EMOJI_CATEGORY_LABELS_1,
        TV_UI_EMOJI_CATEGORY_LABELS_2, TV_UI_EMOJI_CATEGORY_LABELS_3,
        TV_UI_EMOJI_CATEGORY_LABELS_4, TV_UI_EMOJI_CATEGORY_LABELS_5,
        TV_UI_EMOJI_CATEGORY_LABELS_6, TV_UI_EMOJI_CATEGORY_LABELS_7,
    };
    for (int i = 0; i < EB_CATS; ++i) {
        eb->tabs[i] = gtk_button_new_with_label(icons[i]);
        gtk_widget_set_tooltip_text(eb->tabs[i], labels[i]);
        g_object_set_data(G_OBJECT(eb->tabs[i]), "eb-cat", GINT_TO_POINTER(i));
        g_signal_connect(eb->tabs[i], "clicked", G_CALLBACK(eb_switch_category), eb);
#if GTK_MAJOR_VERSION >= 4
        gtk_box_append(GTK_BOX(tabbar), eb->tabs[i]);
#else
        gtk_box_pack_start(GTK_BOX(tabbar), eb->tabs[i], TRUE, TRUE, 0);
#endif
    }

    /* Ô tìm. */
    eb->search = gtk_search_entry_new();
    g_signal_connect(eb->search, "search-changed", G_CALLBACK(eb_search_changed), eb);
#if GTK_MAJOR_VERSION >= 4
    gtk_box_append(GTK_BOX(root), eb->search);
#else
    gtk_box_pack_start(GTK_BOX(root), eb->search, FALSE, FALSE, 0);
#endif

    /* Thân: lưới hết bề rộng; dòng chú thích nằm dưới (QA-106). */
    GtkWidget *body = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 8);
#if GTK_MAJOR_VERSION >= 4
    gtk_box_append(GTK_BOX(root), body);
#else
    gtk_box_pack_start(GTK_BOX(root), body, TRUE, TRUE, 0);
#endif
#if GTK_MAJOR_VERSION >= 4
    GtkWidget *scroll = gtk_scrolled_window_new();
#else
    GtkWidget *scroll = gtk_scrolled_window_new(NULL, NULL);
#endif
    gtk_scrolled_window_set_policy(GTK_SCROLLED_WINDOW(scroll), GTK_POLICY_AUTOMATIC, GTK_POLICY_AUTOMATIC);
    eb->flow = gtk_flow_box_new();
    gtk_flow_box_set_selection_mode(GTK_FLOW_BOX(eb->flow), GTK_SELECTION_NONE);
    gtk_flow_box_set_max_children_per_line(GTK_FLOW_BOX(eb->flow), EB_COLS);
    gtk_flow_box_set_row_spacing(GTK_FLOW_BOX(eb->flow), 4);
    gtk_flow_box_set_column_spacing(GTK_FLOW_BOX(eb->flow), 4);
#if GTK_MAJOR_VERSION >= 4
    gtk_scrolled_window_set_child(GTK_SCROLLED_WINDOW(scroll), eb->flow);
    GtkEventController *sc = gtk_event_controller_scroll_new(GTK_EVENT_CONTROLLER_SCROLL_VERTICAL);
    g_signal_connect(sc, "scroll", G_CALLBACK(eb_scroll), eb);
    gtk_widget_add_controller(scroll, sc);
#else
    gtk_container_add(GTK_CONTAINER(scroll), eb->flow);
    g_signal_connect(scroll, "scroll-event", G_CALLBACK(eb_scroll), eb);
#endif
    gtk_widget_set_size_request(scroll, 460, 340);
    gtk_widget_set_hexpand(scroll, TRUE);
#if GTK_MAJOR_VERSION >= 4
    gtk_box_append(GTK_BOX(body), scroll);
#else
    gtk_box_pack_start(GTK_BOX(body), scroll, TRUE, TRUE, 0);
#endif
    eb->detail = gtk_label_new("");
    gtk_label_set_xalign(GTK_LABEL(eb->detail), 0.0f);
    gtk_label_set_ellipsize(GTK_LABEL(eb->detail), PANGO_ELLIPSIZE_END);
#if GTK_MAJOR_VERSION >= 4
    gtk_box_append(GTK_BOX(root), eb->detail);
#else
    gtk_box_pack_start(GTK_BOX(root), eb->detail, FALSE, FALSE, 0);
#endif

    /* Footer: usage + trạng thái + nút tài liệu. */
    GtkWidget *footer = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 8);
#if GTK_MAJOR_VERSION >= 4
    gtk_box_append(GTK_BOX(root), footer);
#else
    gtk_box_pack_start(GTK_BOX(root), footer, FALSE, FALSE, 0);
#endif
    GtkWidget *usage = gtk_label_new(TV_UI_EMOJI_BROWSER_USAGE);
    gtk_label_set_xalign(GTK_LABEL(usage), 0.0f);
#if GTK_MAJOR_VERSION >= 4
    gtk_box_append(GTK_BOX(footer), usage);
    eb->status = gtk_label_new("");
    gtk_box_append(GTK_BOX(footer), eb->status);
    GtkWidget *doc = gtk_link_button_new_with_label(TV_UI_URL_EMOJI_GUIDE, TV_UI_BTN_FULL_DOC);
    gtk_box_append(GTK_BOX(footer), doc);
#else
    gtk_box_pack_start(GTK_BOX(footer), usage, TRUE, TRUE, 0);
    eb->status = gtk_label_new("");
    gtk_box_pack_start(GTK_BOX(footer), eb->status, FALSE, FALSE, 0);
    GtkWidget *doc = gtk_link_button_new_with_label(TV_UI_URL_EMOJI_GUIDE, TV_UI_BTN_FULL_DOC);
    gtk_box_pack_end(GTK_BOX(footer), doc, FALSE, FALSE, 0);
#endif

#if GTK_MAJOR_VERSION >= 4
    g_signal_connect(eb->window, "close-request", G_CALLBACK(eb_on_close), eb);
#else
    g_signal_connect(eb->window, "destroy", G_CALLBACK(eb_on_destroy), eb);
#endif

    eb_refresh(eb);
#if GTK_MAJOR_VERSION >= 4
    gtk_window_present(GTK_WINDOW(eb->window));
#else
    gtk_widget_show_all(eb->window);
#endif
}
