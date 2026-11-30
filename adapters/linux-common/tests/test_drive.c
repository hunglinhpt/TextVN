/* test_drive.c — SF-15: bộ thực thi lệnh session dùng chung IBus/Fcitx5 (lc_drive)
 * SPDX-License-Identifier: GPL-3.0-or-later
 *
 * Chạy session THẬT (libtextvn_ffi): gõ Telex qua lc_drive_key ⇒ callback nhận đúng preedit/commit theo
 * thứ tự session phát; phím ranh giới tới app (FORWARDED); phím đang soạn bị ăn (EATEN); lỗi ABI ⇒
 * ERROR và không gọi callback nào.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

#include "lc_drive.h"

typedef struct rec {
    char     commits[256];
    char     preedit[64];
    int      preedit_calls;
    int      calls;
    uint32_t deleted;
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
                            IME_CAP_PREEDIT | IME_CAP_SELECTION, &ops);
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

typedef struct timers {
    uint32_t id;
    uint32_t ms;
    int      started;
} timers;

static void on_timer(void *ctx, uint32_t id, uint32_t ms) {
    timers *t = (timers *)ctx;
    t->id = id;
    t->ms = ms;
    t->started++;
}

/* Mode 2 qua lc_drive: phím `.` hẹn TIMER_AUTOFIX; ở timer, mô hình chữ trước caret (cache rỗng + commit
 * từng từ + phím cách/dấu chấm đã forward) khớp D12 ⇒ xoá + gõ lại câu đã sửa. */
static void test_mode2_autofix_uses_doc_model(void) {
    static const char cfg[] =
        "{\"config_version\":1,\"auto_capitalize\":false,"
        "\"assist\":{\"mode\":\"autocorrect\",\"auto_fix\":\"safe\"}}";
    lc_drive d;
    assert(lc_drive_init(&d, lc_drive_caps(1, 1), cfg, sizeof(cfg) - 1) == 0);
    rec r;
    memset(&r, 0, sizeof(r));
    timers t;
    memset(&t, 0, sizeof(t));
    lc_drive_ops ops;
    memset(&ops, 0, sizeof(ops));
    ops.ctx = &r;
    ops.set_preedit = on_preedit;
    ops.commit = on_commit;
    ops.delete_before = on_delete;
    lc_drive_ops tops = ops;
    tops.ctx = &t;
    tops.set_preedit = NULL;
    tops.commit = NULL;
    tops.delete_before = NULL;
    tops.timer_start = on_timer;
    (void)lc_drive_focus_in(&d, "mousepad", 0, 0, IME_FIELD_BODY, IME_CAP_PREEDIT | IME_CAP_SELECTION,
                            &ops);
    lc_drive_client_surrounding(&d, "", 0); /* ô trống, client có surrounding */
    uint64_t now = 1000;
    (void)type_ascii(&d, &ops, "tooi tooi ddi hojc", &now);
    now += 50;
    uint32_t vk = 0, ch = 0;
    assert(ime_keysym_to_vk_ch('.', 0, &vk, &ch) == IME_OK);
    /* Key-down `.` với bảng callback chỉ ghi timer (ctx riêng) để bắt TIMER_START. */
    uint32_t res = lc_drive_key(&d, 1, vk, ch, 0, now, &tops);
    assert(!(res & LC_DRIVE_ERROR));
    assert(t.started >= 1 && t.id == 2u && t.ms == 0u); /* TIMER_AUTOFIX */
    /* "tôi tôi đi học." đã có trong mô hình: commit "học" ở `.` đi qua `tops` (không có callback commit)
     * nhưng mô hình vẫn ghi; `.` được forward nên mô hình tự thêm. */
    assert(d.doc_known);
    assert(d.doc_len > 0 && d.doc[d.doc_len - 1] == '.');
    (void)lc_drive_key(&d, 0, vk, 0, 0, now + 10, &ops);
    memset(&r, 0, sizeof(r));
    res = lc_drive_timer(&d, 2u, now + 20, &ops);
    assert(!(res & LC_DRIVE_ERROR));
    assert(r.deleted > 0);
    assert(strstr(r.commits, "\xc4\x91i h\xe1\xbb\x8d" "c") != NULL); /* "đi học" */
    assert(strstr(r.commits, "t\xc3\xb4i t\xc3\xb4i") == NULL);     /* không còn "tôi tôi" */
    assert(d.errors == 0);
    lc_drive_free(&d);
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

int main(void) {
    test_types_telex_word();
    test_mode2_autofix_uses_doc_model();
    test_error_paths();
    printf("test_drive: OK\n");
    return 0;
}
