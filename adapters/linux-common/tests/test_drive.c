/* test_drive.c — SF-15: bộ thực thi lệnh session dùng chung IBus/Fcitx5 (lc_drive)
 * SPDX-License-Identifier: GPL-3.0-or-later
 *
 * Chạy session THẬT (libtextvn_ffi): gõ Telex qua lc_drive_key ⇒ callback nhận đúng preedit/commit theo
 * thứ tự session phát; phím ranh giới tới app (FORWARDED); phím đang soạn bị ăn (EATEN); lỗi ABI ⇒
 * ERROR và không gọi callback nào.
 */

#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "lc_drive.h"

typedef struct rec {
    char     commits[256];
    char     preedit[64];
    int      preedit_calls;
    int      calls;
    uint32_t deleted;
    uint32_t timer_id;
    uint32_t timer_ms;
    int      timer_started;
} rec;

static void on_preedit(void *ctx, const char *s, size_t n, uint32_t cursor) {
    rec *r = (rec *)ctx;
    (void)cursor;
    r->calls++;
    r->preedit_calls++;
    if (n >= sizeof(r->preedit)) n = sizeof(r->preedit) - 1;
    memcpy(r->preedit, s, n);
    r->preedit[n] = '\0';
}

static void on_commit(void *ctx, const char *s, size_t n) {
    rec *r = (rec *)ctx;
    r->calls++;
    size_t used = strlen(r->commits);
    if (used + n >= sizeof(r->commits)) n = sizeof(r->commits) - 1 - used;
    memcpy(r->commits + used, s, n);
    r->commits[used + n] = '\0';
}

static void on_delete(void *ctx, uint32_t chars) {
    rec *r = (rec *)ctx;
    r->calls++;
    r->deleted += chars;
}

/* Gõ chuỗi ASCII (key-down + key-up); trả bit kết quả của key-down cuối. */
static uint32_t type_ascii(lc_drive *d, const lc_drive_ops *ops, const char *s, uint64_t *now) {
    uint32_t last = 0;
    for (; *s; s++) {
        uint32_t vk = 0, ch = 0;
        assert(ime_keysym_to_vk_ch((uint32_t)(unsigned char)*s, 0, &vk, &ch) == IME_OK);
        *now += 50;
        last = lc_drive_key(d, 1, vk, ch, 0, *now, ops);
        (void)lc_drive_key(d, 0, vk, 0, 0, *now + 10, ops);
    }
    return last;
}

static void test_types_telex_word(void) {
    static const char cfg[] = "{\"config_version\":1,\"auto_capitalize\":false}";
    lc_drive d;
    assert(lc_drive_init(&d, lc_drive_caps(1, 1), cfg, sizeof(cfg) - 1) == 0);
    rec r;
    memset(&r, 0, sizeof(r));
    lc_drive_ops ops;
    memset(&ops, 0, sizeof(ops));
    ops.ctx = &r;
    ops.set_preedit = on_preedit;
    ops.commit = on_commit;
    ops.delete_before = on_delete;
    (void)lc_drive_focus_in(&d, "org.gnome.TextEditor", 0, 0, IME_FIELD_BODY,
                            IME_CAP_PREEDIT | IME_CAP_SELECTION, 0, &ops);
    uint64_t now = 1000;
    /* Đang soạn: phím chữ bị ăn, preedit theo session. */
    uint32_t res = type_ascii(&d, &ops, "vieetj", &now);
    assert(res & LC_DRIVE_EATEN);
    assert(!(res & LC_DRIVE_ERROR));
    assert(strcmp(r.preedit, "vi\xe1\xbb\x87t") == 0); /* "việt" */
    assert(r.commits[0] == '\0');
    /* Space: chốt "việt", phím cách tới app (chính sách Linux). */
    res = type_ascii(&d, &ops, " ", &now);
    assert(res & LC_DRIVE_FORWARDED);
    assert(strcmp(r.commits, "vi\xe1\xbb\x87t") == 0);
    assert(r.preedit[0] == '\0'); /* preedit đã ẩn */
    assert(r.deleted == 0);
    assert(d.errors == 0);
    lc_drive_free(&d);
    assert(d.session == NULL);
}

static void on_timer(void *ctx, uint32_t id, uint32_t ms) {
    rec *r = (rec *)ctx;
    r->timer_id = id;
    r->timer_ms = ms;
    r->timer_started++;
}

/* Mode 2 qua lc_drive: mô hình chữ trước caret (cache rỗng + commit từng từ + phím cách đã forward) gửi
 * session TRƯỚC phím `.` ⇒ session (SF-20, forward bất đồng bộ) áp bản sửa NGAY trong lệnh của phím đó. */
static void test_mode2_autofix_uses_doc_model(void) {
    static const char cfg[] =
        "{\"config_version\":1,\"auto_capitalize\":false,"
        "\"assist\":{\"mode\":\"autocorrect\",\"auto_fix\":\"safe\"}}";
    lc_drive d;
    assert(lc_drive_init(&d, lc_drive_caps(1, 1), cfg, sizeof(cfg) - 1) == 0);
    rec r;
    memset(&r, 0, sizeof(r));
    lc_drive_ops ops;
    memset(&ops, 0, sizeof(ops));
    ops.ctx = &r;
    ops.set_preedit = on_preedit;
    ops.commit = on_commit;
    ops.delete_before = on_delete;
    ops.timer_start = on_timer;
    (void)lc_drive_focus_in(&d, "mousepad", 0, 0, IME_FIELD_BODY, IME_CAP_PREEDIT | IME_CAP_SELECTION,
                            0, &ops);
    lc_drive_client_surrounding(&d, "", 0, 0); /* ô trống, client có surrounding */
    uint64_t now = 1000;
    (void)type_ascii(&d, &ops, "tooi tooi ddi hojc", &now);
    now += 50;
    uint32_t vk = 0, ch = 0;
    assert(ime_keysym_to_vk_ch('.', 0, &vk, &ch) == IME_OK);
    uint32_t res = lc_drive_key(&d, 1, vk, ch, 0, now, &ops);
    assert(!(res & LC_DRIVE_ERROR));
    /* E118/E120 (SF-20): không hẹn TIMER_AUTOFIX — session gộp chốt "học" + `.` + xoá + gõ lại thành MỘT xoá
     * ("tôi tôi đi " đã có trong document = 11 ký tự) + MỘT commit, ăn phím (app không chèn `.` bất đồng bộ). */
    assert(!(r.timer_started && r.timer_id == LC_DRIVE_TIMER_AUTOFIX));
    assert(res & LC_DRIVE_EATEN);
    assert(!(res & LC_DRIVE_FORWARDED));
    assert(r.deleted == 11u);
    assert(strstr(r.commits, "\xc4\x91i h\xe1\xbb\x8d" "c.") != NULL); /* "đi học." */
    (void)lc_drive_key(&d, 0, vk, 0, 0, now + 10, &ops);
    /* Timer (nếu adapter chưa kịp huỷ) không sửa lần nữa. */
    memset(&r, 0, sizeof(r));
    res = lc_drive_timer(&d, LC_DRIVE_TIMER_AUTOFIX, now + 20, &ops);
    assert(!(res & LC_DRIVE_ERROR));
    assert(r.deleted == 0u && r.commits[0] == '\0');
    assert(d.errors == 0);
    lc_drive_free(&d);
}

/* E125: công tắc Trợ lý của khay tới session — tắt ⇒ phím `.` không tự sửa (đi thẳng app, không xoá); tắt rồi
 * bật lại ⇒ sửa như thường (đối chứng trên session mới: câu chưa sửa trước đó ở cùng session là ngữ cảnh khác). */
static void test_assist_kill_switch_e125(void) {
    static const char cfg[] =
        "{\"config_version\":1,\"auto_capitalize\":false,"
        "\"assist\":{\"mode\":\"autocorrect\",\"auto_fix\":\"safe\"}}";
    lc_drive d;
    assert(lc_drive_init(&d, lc_drive_caps(1, 1), cfg, sizeof(cfg) - 1) == 0);
    rec r;
    memset(&r, 0, sizeof(r));
    lc_drive_ops ops;
    memset(&ops, 0, sizeof(ops));
    ops.ctx = &r;
    ops.set_preedit = on_preedit;
    ops.commit = on_commit;
    ops.delete_before = on_delete;
    ops.timer_start = on_timer;
    assert(!(lc_drive_set_assist(&d, 0, &ops) & LC_DRIVE_ERROR));
    (void)lc_drive_focus_in(&d, "mousepad", 0, 0, IME_FIELD_BODY, IME_CAP_PREEDIT | IME_CAP_SELECTION,
                            0, &ops);
    lc_drive_client_surrounding(&d, "", 0, 0);
    uint64_t now = 1000;
    (void)type_ascii(&d, &ops, "tooi tooi ddi hojc", &now);
    uint32_t vk = 0, ch = 0;
    assert(ime_keysym_to_vk_ch('.', 0, &vk, &ch) == IME_OK);
    now += 50;
    uint32_t res = lc_drive_key(&d, 1, vk, ch, 0, now, &ops);
    (void)lc_drive_key(&d, 0, vk, 0, 0, now + 10, &ops);
    assert(!(res & LC_DRIVE_ERROR));
    assert(r.deleted == 0u);                  /* Trợ lý tắt ⇒ không sửa */
    assert(res & LC_DRIVE_FORWARDED);         /* `.` tới app như phím thường */
    assert(!(r.timer_started && r.timer_id == LC_DRIVE_TIMER_AUTOFIX));
    assert(d.errors == 0);
    lc_drive_free(&d);
    /* Tắt rồi bật lại ⇒ sửa như thường (đối chứng: cùng câu, cùng cấu hình). */
    assert(lc_drive_init(&d, lc_drive_caps(1, 1), cfg, sizeof(cfg) - 1) == 0);
    assert(!(lc_drive_set_assist(&d, 0, &ops) & LC_DRIVE_ERROR));
    assert(!(lc_drive_set_assist(&d, 1, &ops) & LC_DRIVE_ERROR));
    memset(&r, 0, sizeof(r));
    (void)lc_drive_focus_in(&d, "mousepad", 0, 0, IME_FIELD_BODY, IME_CAP_PREEDIT | IME_CAP_SELECTION,
                            0, &ops);
    lc_drive_client_surrounding(&d, "", 0, 0);
    (void)type_ascii(&d, &ops, "tooi tooi ddi hojc", &now);
    now += 50;
    res = lc_drive_key(&d, 1, vk, ch, 0, now, &ops);
    assert(r.deleted == 11u);
    assert(strstr(r.commits, "\xc4\x91i h\xe1\xbb\x8d" "c.") != NULL); /* "đi học." */
    assert(d.errors == 0);
    lc_drive_free(&d);
    /* Session tắt ⇒ an toàn. */
    lc_drive off;
    memset(&off, 0, sizeof(off));
    assert(lc_drive_set_assist(&off, 0, NULL) == LC_DRIVE_ERROR);
}

/* E227: gõ "xong. ", dừng tay, bấm chuột rồi gõ "an ". Qt/Chromium chỉ gửi surrounding mới, không báo reset. */
static const char *type_after_click(const char *before, int after, int push) {
    static const char cfg[] =
        "{\"config_version\":1,\"auto_capitalize\":true,\"suggest\":{\"enabled\":false}}";
    static rec r;
    lc_drive d;
    assert(lc_drive_init(&d, lc_drive_caps(1, 1), cfg, sizeof(cfg) - 1) == 0);
    memset(&r, 0, sizeof(r));
    lc_drive_ops ops;
    memset(&ops, 0, sizeof(ops));
    ops.ctx = &r;
    ops.set_preedit = on_preedit;
    ops.commit = on_commit;
    ops.delete_before = on_delete;
    (void)lc_drive_focus_in(&d, "kate", 0, 0, IME_FIELD_BODY, IME_CAP_PREEDIT | IME_CAP_SELECTION, 0, &ops);
    uint64_t now = 1000;
    (void)type_ascii(&d, &ops, "xong. ", &now);
    if (push) lc_drive_client_surrounding(&d, before, strlen(before), after);
    now += 1000;
    r.commits[0] = '\0';
    (void)type_ascii(&d, &ops, "an ", &now);
    assert(d.errors == 0);
    lc_drive_free(&d);
    return r.commits;
}

static void test_click_elsewhere_e227(void) {
    /* N: con trỏ đã về đầu dòng ⇒ không viết hoa theo câu cũ. */
    assert(strcmp(type_after_click("", 1, 1), "an") == 0);
    /* P: con trỏ đứng yên ⇒ đầu câu mới. */
    assert(strcmp(type_after_click("Xong. ", 0, 1), "An") == 0);
    /* B: client không gửi gì sau phím trước ⇒ không kết luận; chữ trước caret dài hơn bộ đệm vẫn đối chiếu đúng. */
    assert(strcmp(type_after_click("", 1, 0), "An") == 0);
    char longer[400];
    size_t n = 0;
    while (n + 3 < sizeof(longer) - 8) {
        memcpy(longer + n, "\xe1\xbb\x87", 3);
        n += 3;
    }
    memcpy(longer + n, " xong. ", 8);
    assert(strcmp(type_after_click(longer, 1, 1), "An") == 0);
}

/* E233: ô chat bỏ rồi trả con trỏ `gap` ms sau Enter; `secure` = trả vào ô mật khẩu. */
static const char *type_after_send(uint64_t gap, uint64_t clock, int secure) {
    static const char cfg[] =
        "{\"config_version\":1,\"auto_capitalize\":true,\"suggest\":{\"enabled\":false}}";
    static rec r;
    lc_drive d;
    assert(lc_drive_init(&d, lc_drive_caps(1, 1), cfg, sizeof(cfg) - 1) == 0);
    memset(&r, 0, sizeof(r));
    lc_drive_ops ops;
    memset(&ops, 0, sizeof(ops));
    ops.ctx = &r;
    ops.set_preedit = on_preedit;
    ops.commit = on_commit;
    ops.delete_before = on_delete;
    (void)lc_drive_focus_in(&d, "chrome", 0, 0, IME_FIELD_BODY, IME_CAP_PREEDIT | IME_CAP_SELECTION, 900, &ops);
    uint64_t now = 1000;
    (void)type_ascii(&d, &ops, "xong", &now);
    now += 10;
    (void)lc_drive_key(&d, 1, 0x0D, '\r', 0, now, &ops);
    (void)lc_drive_focus_out(&d, &ops);
    now += gap;
    (void)lc_drive_focus_in(&d, "chrome", secure, 0, IME_FIELD_BODY, IME_CAP_PREEDIT | IME_CAP_SELECTION,
                            clock ? now : 0, &ops);
    r.commits[0] = '\0';
    (void)type_ascii(&d, &ops, "an ", &now);
    assert(d.errors == 0);
    lc_drive_free(&d);
    return r.commits;
}

static void test_focus_back_e233(void) {
    assert(strcmp(type_after_send(30, 1, 0), "An") == 0);  /* P */
    assert(strcmp(type_after_send(249, 1, 0), "An") == 0); /* B */
    assert(strcmp(type_after_send(250, 1, 0), "an") == 0); /* B */
    assert(strcmp(type_after_send(30, 0, 0), "an") == 0);  /* N: không biết giờ */
    assert(strcmp(type_after_send(30, 1, 1), "An") != 0);  /* N: ô mật khẩu */
}

/* E238: gõ "ddi ", ứng dụng còn báo `seen`, gõ "h" rồi reset tới; trả 1 nếu từ đang soạn còn. */
static int kept_after_reset(const char *seen, uint32_t kind) {
    rec r;
    memset(&r, 0, sizeof(r));
    lc_drive_ops ops;
    memset(&ops, 0, sizeof(ops));
    ops.ctx = &r;
    ops.set_preedit = on_preedit;
    ops.commit = on_commit;
    static const char cfg[] = "{\"config_version\":1,\"auto_capitalize\":false}";
    lc_drive d;
    assert(lc_drive_init(&d, lc_drive_caps(1, 1), cfg, sizeof(cfg) - 1) == 0);
    uint64_t now = 1000;
    lc_drive_client_surrounding(&d, "", 0, 0);
    (void)type_ascii(&d, &ops, "ddi ", &now);
    lc_drive_client_surrounding(&d, seen, strlen(seen), 0);
    (void)type_ascii(&d, &ops, "h", &now);
    const uint32_t res = lc_drive_reset(&d, kind, now + 5, &ops);
    assert(d.errors == 0);
    lc_drive_free(&d);
    return (res & LC_DRIVE_KEPT) != 0;
}

static void test_late_reset_e238(void) {
    assert(kept_after_reset("đi", IME_SRESET_TOOLKIT_UNSEEN));   /* P: ứng dụng chưa chèn dấu cách */
    assert(!kept_after_reset("đi ", IME_SRESET_TOOLKIT_UNSEEN)); /* N: đã theo kịp */
    assert(!kept_after_reset("đi", IME_SRESET_TOOLKIT));         /* N: Wayland, compositor chốt thay */

    unsetenv("WAYLAND_DISPLAY");
    setenv("XDG_SESSION_TYPE", "x11", 1);
    assert(lc_toolkit_reset_kind() == IME_SRESET_TOOLKIT_UNSEEN);
    unsetenv("XDG_SESSION_TYPE");
    assert(lc_toolkit_reset_kind() == IME_SRESET_TOOLKIT_UNSEEN);
    setenv("XDG_SESSION_TYPE", "wayland", 1);
    assert(lc_toolkit_reset_kind() == IME_SRESET_TOOLKIT);
    unsetenv("XDG_SESSION_TYPE");
    setenv("WAYLAND_DISPLAY", "wayland-0", 1);
    assert(lc_toolkit_reset_kind() == IME_SRESET_TOOLKIT);
    setenv("WAYLAND_DISPLAY", "", 1); /* B: đặt nhưng rỗng */
    assert(lc_toolkit_reset_kind() == IME_SRESET_TOOLKIT_UNSEEN);
    unsetenv("WAYLAND_DISPLAY");
}

static void test_error_paths(void) {
    rec r;
    memset(&r, 0, sizeof(r));
    lc_drive_ops ops;
    memset(&ops, 0, sizeof(ops));
    ops.ctx = &r;
    ops.commit = on_commit;
    /* Session tắt ⇒ ERROR, không callback. */
    lc_drive off;
    memset(&off, 0, sizeof(off));
    assert(lc_drive_key(&off, 1, 0x41, 'a', 0, 1, &ops) == LC_DRIVE_ERROR);
    assert(lc_drive_event(NULL, NULL, &ops) == LC_DRIVE_ERROR);
    assert(r.calls == 0);
    /* Config hỏng không chặn (mặc định); ops NULL an toàn. */
    lc_drive d;
    assert(lc_drive_init(&d, lc_drive_caps(0, 0), "{", 1) == 0);
    assert(!(lc_drive_key(&d, 1, 0x41, 'a', 0, 5, NULL) & LC_DRIVE_ERROR));
    assert(lc_drive_reload_config(&d, NULL, 0) == -1);
    lc_drive_free(&d);
    lc_drive_free(&d); /* hai lần: no-op */
}

/* SF-23a: không còn công tắc môi trường chọn mã cũ (session luôn điều khiển). Năng lực client lúc chạy + đồng bộ
 * config (E120): an toàn với session tắt và bật. */
static void test_env_switch(void) {
    lc_drive off;
    memset(&off, 0, sizeof(off));
    lc_drive_set_client_caps(&off, 0, 0);
    lc_drive_style_persist(&off); /* session tắt ⇒ no-op */
    lc_drive_style_persist(NULL);
    lc_drive d;
    assert(lc_drive_init(&d, lc_drive_caps(1, 1), NULL, 0) == 0);
    lc_drive_set_client_caps(&d, 1, 0);
    /* E120: session theo mtime/size của config RIÊNG (không dựa giá trị trả về của lc_config_sync mã cũ). */
    lc_config_state cfg;
    memset(&cfg, 0, sizeof(cfg));
    lc_drive_sync_config(&d, &cfg); /* chưa nạp ⇒ bỏ qua */
    assert(!d.cfg_seen);
    cfg.loaded = 1;
    cfg.mtime_ns = 7;
    cfg.size = 9;
    lc_drive_sync_config(&d, &cfg);
    assert(d.cfg_seen && d.cfg_mtime_ns == 7 && d.cfg_size == 9);
    cfg.mtime_ns = 8;
    lc_drive_sync_config(&d, &cfg);
    assert(d.cfg_mtime_ns == 8);
    lc_drive_free(&d);
}

/* EMOJI-6c: gõ ':' trong ô thường ⇒ session phát IME_SCMD_EMOJI_INLINE_SHOW (17)
 * với chuỗi "glyph<US>shortcode" cách nhau '<RS>'; Esc ⇒ HIDE (18). */
static char     ei_text[512];
static size_t   ei_len;
static uint32_t ei_sel;
static int      ei_shows;
static int      ei_hides;

static void on_ei_show(void *ctx, const char *s, size_t n, uint32_t sel) {
    (void)ctx;
    ei_shows++;
    ei_sel = sel;
    if (n >= sizeof(ei_text)) n = sizeof(ei_text) - 1;
    memcpy(ei_text, s, n);
    ei_text[n] = '\0';
    ei_len = n;
}

static void on_ei_hide(void *ctx) {
    (void)ctx;
    ei_hides++;
}

static void test_emoji_inline_e6c(void) {
    static const char cfg[] = "{\"config_version\":1,\"auto_capitalize\":false}";
    lc_drive d;
    assert(lc_drive_init(&d, lc_drive_caps(1, 1), cfg, sizeof(cfg) - 1) == 0);
    rec r;
    memset(&r, 0, sizeof(r));
    ei_shows = ei_hides = 0;
    ei_text[0] = '\0';
    ei_len = 0;
    ei_sel = 999;
    lc_drive_ops ops;
    memset(&ops, 0, sizeof(ops));
    ops.ctx = &r;
    ops.set_preedit = on_preedit;
    ops.commit = on_commit;
    ops.emoji_inline_show = on_ei_show;
    ops.emoji_inline_hide = on_ei_hide;
    (void)lc_drive_focus_in(&d, "org.gnome.TextEditor", 0, 0, IME_FIELD_BODY,
                            IME_CAP_PREEDIT | IME_CAP_SELECTION, 0, &ops);
    uint64_t now = 1000;
    /* ':' mở bảng inline (mặc định suggest.emoji_inline = true). */
    (void)type_ascii(&d, &ops, ":", &now);
    assert(ei_shows >= 1);
    assert(ei_hides == 0);
    assert(ei_len > 0);
    assert(ei_sel == 0);
    /* Chuỗi đúng định dạng: có US (0x1F) trong mục, có RS (0x1E) giữa các mục. */
    assert(memchr(ei_text, 0x1F, ei_len) != NULL);
    /* Gõ thêm query vẫn refresh bảng (show thêm), chưa hide. */
    int shows_before = ei_shows;
    (void)type_ascii(&d, &ops, "sm", &now);
    assert(ei_shows >= shows_before);
    assert(ei_hides == 0);
    /* Esc đóng bảng ⇒ HIDE đúng 1 lần. */
    now += 50;
    (void)lc_drive_key(&d, 1, 0x1B, 27, 0, now, &ops);
    (void)lc_drive_key(&d, 0, 0x1B, 0, 0, now + 10, &ops);
    assert(ei_hides == 1);
    assert(d.errors == 0);
    lc_drive_free(&d);
}

/* EMOJI-6f: dòng cuối bảng ':' là "Mở bảng emoji đầy đủ" (shortcode RỖNG); chọn nó ⇒ op emoji_open_browser đúng 1 lần,
 * đóng bảng, KHÔNG commit emoji. */
static int ob_opens;
static int ob_commits;

static void on_ob_open(void *ctx) {
    (void)ctx;
    ob_opens++;
}

static void on_ob_commit(void *ctx, const char *s, size_t n) {
    (void)ctx;
    (void)s;
    (void)n;
    ob_commits++;
}

static void test_emoji_open_browser_e6f(void) {
    static const char cfg[] = "{\"config_version\":1,\"auto_capitalize\":false}";
    lc_drive d;
    assert(lc_drive_init(&d, lc_drive_caps(1, 1), cfg, sizeof(cfg) - 1) == 0);
    rec r;
    memset(&r, 0, sizeof(r));
    ei_shows = ei_hides = 0;
    ei_text[0] = '\0';
    ei_len = 0;
    ob_opens = ob_commits = 0;
    lc_drive_ops ops;
    memset(&ops, 0, sizeof(ops));
    ops.ctx = &r;
    ops.set_preedit = on_preedit;
    ops.commit = on_ob_commit;
    ops.emoji_inline_show = on_ei_show;
    ops.emoji_inline_hide = on_ei_hide;
    ops.emoji_open_browser = on_ob_open;
    (void)lc_drive_focus_in(&d, "org.gnome.TextEditor", 0, 0, IME_FIELD_BODY,
                            IME_CAP_PREEDIT | IME_CAP_SELECTION, 0, &ops);
    uint64_t now = 1000;
    (void)type_ascii(&d, &ops, ":", &now);
    assert(ei_shows >= 1 && ei_len > 0);
    /* Dòng cuối: shortcode rỗng ⇒ chuỗi kết thúc bằng US (0x1F) ngay sau glyph. */
    assert((unsigned char)ei_text[ei_len - 1] == 0x1F);
    uint32_t rows = 1;
    for (size_t i = 0; i < ei_len; i++) {
        if ((unsigned char)ei_text[i] == 0x1E) rows++;
    }
    assert(rows >= 2 && rows <= 9);
    ime_session_event_v1 ev;
    memset(&ev, 0, sizeof(ev));
    ev.abi_version = IME_SESSION_ABI_VERSION;
    ev.kind = IME_SEV_EMOJI_ACCEPT;
    ev.arg = rows - 1;
    ev.ch = rows - 1;
    ev.now_ms = now + 50;
    ob_commits = 0;
    (void)lc_drive_event(&d, &ev, &ops);
    assert(ob_opens == 1);
    assert(ob_commits == 0);
    assert(ei_hides >= 1);
    assert(d.errors == 0);
    lc_drive_free(&d);
}

int main(void) {
    test_types_telex_word();
    test_emoji_inline_e6c();
    test_emoji_open_browser_e6f();
    test_mode2_autofix_uses_doc_model();
    test_assist_kill_switch_e125();
    test_click_elsewhere_e227();
    test_focus_back_e233();
    test_late_reset_e238();
    test_error_paths();
    test_env_switch();
    printf("test_drive: OK\n");
    return 0;
}
