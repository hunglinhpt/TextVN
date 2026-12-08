/* gtk_compat.h — lớp tương thích GTK4 ↔ GTK3 MỎNG cho cửa sổ Cài đặt Linux (U-8, ADR-016).
 *
 * `settings_window.c` là MỘT nguồn duy nhất cho cả hai bản; mọi chỗ GTK4 và GTK3 khác API nằm ở đây
 * dưới dạng hàm `tvg_*`. Thêm tính năng cho cửa sổ ⇒ sửa MỘT tệp; chỉ thêm vào tệp này khi cần một
 * lời gọi GTK mới mà hai bản khác nhau. Chỉ dùng API có từ GTK 4.0 / GTK 3.16 (không GtkAlertDialog 4.10).
 * Hàm là `static inline` nên bản không dùng không cảnh báo (-Wall -Wextra -Werror). */
#ifndef TEXTVN_GTK_COMPAT_H
#define TEXTVN_GTK_COMPAT_H

#include <gtk/gtk.h>

#if GTK_MAJOR_VERSION >= 4
#define TVG_GTK4 1
#else
#define TVG_GTK4 0
#include <gdk/gdkkeysyms.h>
#endif

/* ---- Cửa sổ ---- */

static inline GtkWidget *tvg_window_new(void) {
#if TVG_GTK4
    return gtk_window_new();
#else
    return gtk_window_new(GTK_WINDOW_TOPLEVEL);
#endif
}

static inline void tvg_window_set_child(GtkWidget *win, GtkWidget *child) {
#if TVG_GTK4
    gtk_window_set_child(GTK_WINDOW(win), child);
#else
    gtk_container_add(GTK_CONTAINER(win), child);
#endif
}

/* Hiện cửa sổ: GTK3 phải `show_all` (không có "hiện mặc định" như GTK4). */
static inline void tvg_window_show(GtkWidget *win) {
#if !TVG_GTK4
    gtk_widget_show_all(win);
#endif
    gtk_window_present(GTK_WINDOW(win));
}

/* GTK3: widget con của trang notebook cũng cần `show_all` sau khi dựng; GTK4: không cần. */
static inline void tvg_show_all(GtkWidget *w) {
#if TVG_GTK4
    (void)w;
#else
    gtk_widget_show_all(w);
#endif
}

static inline void tvg_window_destroy(GtkWidget *win) {
#if TVG_GTK4
    gtk_window_destroy(GTK_WINDOW(win));
#else
    gtk_widget_destroy(win);
#endif
}

/* Gọi từ `g_signal_connect_swapped(nút, "clicked", ..., cửa_sổ)`. GTK truyền (target, emitter). */
static inline void tvg_destroy_swapped(GtkWidget *win, gpointer unused) {
    (void)unused;
    tvg_window_destroy(win);
}

static inline void tvg_window_set_default(GtkWidget *win, GtkWidget *w) {
#if TVG_GTK4
    gtk_window_set_default_widget(GTK_WINDOW(win), w);
#else
    gtk_widget_set_can_default(w, TRUE);
    gtk_window_set_default(GTK_WINDOW(win), w);
#endif
}

#if !TVG_GTK4
static inline gboolean tvg_on_key_press_close(GtkWidget *widget, GdkEventKey *event, gpointer user_data) {
    (void)user_data;
    if (event->keyval == GDK_KEY_Escape &&
        (event->state & gtk_accelerator_get_default_mod_mask()) == 0) {
        gtk_window_close(GTK_WINDOW(widget));
        return TRUE;
    }
    return FALSE;
}
#endif

/* Esc đóng cửa sổ (như Windows). */
static inline void tvg_add_escape_closes(GtkWidget *window) {
#if TVG_GTK4
    GtkEventController *sc = gtk_shortcut_controller_new();
    gtk_shortcut_controller_add_shortcut(
        GTK_SHORTCUT_CONTROLLER(sc),
        gtk_shortcut_new(gtk_keyval_trigger_new(GDK_KEY_Escape, 0),
                         gtk_named_action_new("window.close")));
    gtk_widget_add_controller(window, sc);
#else
    g_signal_connect(window, "key-press-event", G_CALLBACK(tvg_on_key_press_close), NULL);
#endif
}

/* ---- Bố cục ---- */

static inline void tvg_label_set_wrap(GtkWidget *label, gboolean wrap) {
#if TVG_GTK4
    gtk_label_set_wrap(GTK_LABEL(label), wrap);
#else
    gtk_label_set_line_wrap(GTK_LABEL(label), wrap);
#endif
}

static inline void tvg_box_append(GtkWidget *box, GtkWidget *child) {
#if TVG_GTK4
    gtk_box_append(GTK_BOX(box), child);
#else
    gtk_box_pack_start(GTK_BOX(box), child, FALSE, FALSE, 0);
#endif
}

/* Con giãn theo chiều của hộp. GTK4: đã đặt `hexpand`/`vexpand` ở chỗ gọi; GTK3: đóng gói `expand`. */
static inline void tvg_box_append_expand(GtkWidget *box, GtkWidget *child) {
#if TVG_GTK4
    gtk_box_append(GTK_BOX(box), child);
#else
    gtk_box_pack_start(GTK_BOX(box), child, TRUE, TRUE, 0);
#endif
}

static inline void tvg_add_css_class(GtkWidget *w, const char *cls) {
#if TVG_GTK4
    gtk_widget_add_css_class(w, cls);
#else
    gtk_style_context_add_class(gtk_widget_get_style_context(w), cls);
#endif
}

static inline void tvg_frame_set_child(GtkWidget *frame, GtkWidget *child) {
#if TVG_GTK4
    gtk_frame_set_child(GTK_FRAME(frame), child);
#else
    gtk_container_add(GTK_CONTAINER(frame), child);
#endif
}

static inline void tvg_button_set_child(GtkWidget *button, GtkWidget *child) {
#if TVG_GTK4
    gtk_button_set_child(GTK_BUTTON(button), child);
#else
    gtk_container_add(GTK_CONTAINER(button), child);
#endif
}

static inline GtkWidget *tvg_image_new_icon(const char *icon) {
#if TVG_GTK4
    return gtk_image_new_from_icon_name(icon);
#else
    return gtk_image_new_from_icon_name(icon, GTK_ICON_SIZE_BUTTON);
#endif
}

/* Khung cuộn có viền. */
static inline GtkWidget *tvg_scrolled_new_framed(void) {
#if TVG_GTK4
    GtkWidget *s = gtk_scrolled_window_new();
    gtk_scrolled_window_set_has_frame(GTK_SCROLLED_WINDOW(s), TRUE);
#else
    GtkWidget *s = gtk_scrolled_window_new(NULL, NULL);
    gtk_scrolled_window_set_shadow_type(GTK_SCROLLED_WINDOW(s), GTK_SHADOW_IN);
#endif
    return s;
}

static inline void tvg_scrolled_set_child(GtkWidget *scroll, GtkWidget *child) {
#if TVG_GTK4
    gtk_scrolled_window_set_child(GTK_SCROLLED_WINDOW(scroll), child);
#else
    gtk_container_add(GTK_CONTAINER(scroll), child);
#endif
}

/* ---- Ô chọn / nút radio ---- */

static inline GtkWidget *tvg_check_new(const char *label) {
    return gtk_check_button_new_with_label(label);
}

/* Nút radio; `peer` = nút đầu của nhóm (NULL nếu đây là nút đầu). */
static inline GtkWidget *tvg_radio_new(const char *label, GtkWidget *peer) {
#if TVG_GTK4
    GtkWidget *r = gtk_check_button_new_with_label(label);
    if (peer) gtk_check_button_set_group(GTK_CHECK_BUTTON(r), GTK_CHECK_BUTTON(peer));
    return r;
#else
    return peer ? gtk_radio_button_new_with_label_from_widget(GTK_RADIO_BUTTON(peer), label)
                : gtk_radio_button_new_with_label(NULL, label);
#endif
}

static inline gboolean tvg_toggle_get(GtkWidget *w) {
#if TVG_GTK4
    return gtk_check_button_get_active(GTK_CHECK_BUTTON(w));
#else
    return gtk_toggle_button_get_active(GTK_TOGGLE_BUTTON(w));
#endif
}

static inline void tvg_toggle_set(GtkWidget *w, gboolean on) {
#if TVG_GTK4
    gtk_check_button_set_active(GTK_CHECK_BUTTON(w), on);
#else
    gtk_toggle_button_set_active(GTK_TOGGLE_BUTTON(w), on);
#endif
}

/* ---- Ô chọn thả xuống (GtkDropDown ↔ GtkComboBoxText) ---- */

static inline GtkWidget *tvg_dropdown_new(const char *const *items) {
#if TVG_GTK4
    return gtk_drop_down_new_from_strings(items);
#else
    GtkWidget *cb = gtk_combo_box_text_new();
    for (int i = 0; items[i] != NULL; ++i) {
        gtk_combo_box_text_append_text(GTK_COMBO_BOX_TEXT(cb), items[i]);
    }
    return cb;
#endif
}

/* Chỉ số đang chọn; -1 nếu chưa chọn. */
static inline int tvg_dropdown_get(GtkWidget *dd) {
#if TVG_GTK4
    guint i = gtk_drop_down_get_selected(GTK_DROP_DOWN(dd));
    return i == GTK_INVALID_LIST_POSITION ? -1 : (int)i;
#else
    return gtk_combo_box_get_active(GTK_COMBO_BOX(dd));
#endif
}

static inline void tvg_dropdown_set(GtkWidget *dd, int idx) {
#if TVG_GTK4
    gtk_drop_down_set_selected(GTK_DROP_DOWN(dd), (guint)idx);
#else
    gtk_combo_box_set_active(GTK_COMBO_BOX(dd), idx);
#endif
}

typedef void (*TvgDropdownFn)(GtkWidget *dd, gpointer user_data);

typedef struct {
    TvgDropdownFn fn;
    gpointer user_data;
} TvgDropdownCtx;

static inline void tvg_dropdown_ctx_free(gpointer data, GClosure *closure) {
    (void)closure;
    g_free(data);
}

#if TVG_GTK4
static inline void tvg_dropdown_trampoline(GObject *obj, GParamSpec *pspec, gpointer data) {
    (void)pspec;
    TvgDropdownCtx *c = (TvgDropdownCtx *)data;
    c->fn(GTK_WIDGET(obj), c->user_data);
}
#else
static inline void tvg_dropdown_trampoline(GtkComboBox *obj, gpointer data) {
    TvgDropdownCtx *c = (TvgDropdownCtx *)data;
    c->fn(GTK_WIDGET(obj), c->user_data);
}
#endif

/* Gọi `fn(dd, user_data)` mỗi khi người dùng (hoặc mã) đổi mục chọn. */
static inline void tvg_dropdown_connect(GtkWidget *dd, TvgDropdownFn fn, gpointer user_data) {
    TvgDropdownCtx *c = g_new0(TvgDropdownCtx, 1);
    c->fn = fn;
    c->user_data = user_data;
#if TVG_GTK4
    g_signal_connect_data(dd, "notify::selected", G_CALLBACK(tvg_dropdown_trampoline), c,
                          tvg_dropdown_ctx_free, 0);
#else
    g_signal_connect_data(dd, "changed", G_CALLBACK(tvg_dropdown_trampoline), c,
                          tvg_dropdown_ctx_free, 0);
#endif
}

#endif /* TEXTVN_GTK_COMPAT_H */
