/* test_compose.c — tiện ích dùng chung IBus/Fcitx5 CÒN SỐNG sau SF-23a-2 (`lc_compose.h`)
 * SPDX-License-Identifier: GPL-3.0-or-later
 *
 * SF-23a-2 gỡ mô hình preedit C cũ (luồng gõ do `textvn_session` quyết qua `lc_drive.h`) nhưng GIỮ các tiện ích mà
 * engine.c / engine.cpp vẫn gọi mỗi ngày: nạp config.json (`lc_config_sync`), state.json chung với khay
 * (`lc_state_*`), hotkey + cắt vùng bôi đen chuyển mã (R2-139), nhãn chữ mờ có cổng (R2-134/136), phím của danh sách
 * gợi ý sống (R2-129), tìm binary cài đặt, VK của modifier. Bản SF-23a-2 đầu tiên xoá cả test của các hàm còn sống
 * này (review 2026-12-01) ⇒ khôi phục tại đây, chỉ phần còn sống, chạy với engine Rust THẬT (libtextvn_ffi).
 */

#define _POSIX_C_SOURCE 200809L

#include "lc_compose.h"
#include "ui_strings_generated.h" /* E106: TV_UI_ASSIST_IDLE_MS_DEFAULT */

#include <assert.h>
#include <fcntl.h> /* E146: AT_FDCWD + utimensat */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

static ime_instance *engine_with(const char *cfg) {
    ime_instance *inst = NULL;
    int32_t rc = ime_instance_new((const uint8_t *)cfg, strlen(cfg), &inst);
    assert(rc == IME_OK && inst);
    return inst;
}

static void write_file(const char *path, const char *text) {
    FILE *f = fopen(path, "wb");
    assert(f && fwrite(text, 1, strlen(text), f) == strlen(text));
    fclose(f);
}

/* E106 + D16: `lc_config_sync` nạp config.json vào engine + trạng thái adapter (chỉ khi file đổi; file hỏng ⇒ giữ
 * config cũ — P0-3 §1.3). */
static void test_config_sync(void) {
    char path[] = "/tmp/textvn_cfg_XXXXXX";
    int fd = mkstemp(path);
    assert(fd >= 0);
    close(fd);
    write_file(path, "{\"config_version\":1,\"method\":\"vni\",\"auto_capitalize\":false}");

    ime_instance *inst = engine_with("{\"config_version\":1,\"auto_capitalize\":false}");
    lc_config_state st;
    memset(&st, 0, sizeof(st));
    /* D16: chưa nạp config ⇒ auto_capitalize hiệu lực = mặc định schema (1). */
    assert(lc_assist_auto_capitalize_enabled(&st) == 1);
    assert(lc_config_sync(inst, &st, path) == 1);
    assert(lc_config_sync(inst, &st, path) == 0 && "không đổi → không nạp lại");
    assert(st.loaded == 1);
    assert(st.auto_capitalize == 0);
    assert(lc_assist_auto_capitalize_enabled(&st) == 0);
    assert(st.allow_macro_when_vi_off == 0);
    /* E106: thiếu khoá ⇒ mặc định CHUNG của schema/UI (1 s) — không phải 0, không cứng riêng ở C. */
    assert(st.assist_idle_ms == TV_UI_ASSIST_IDLE_MS_DEFAULT);
    assert(lc_config_sync(inst, &st, "/nonexistent/config.json") == 0);
    assert(lc_config_sync(NULL, &st, path) == 0);

    /* Đổi file (kích thước khác) ⇒ nạp lại; khoá thiếu ⇒ mặc định schema. */
    write_file(path, "{\"config_version\":1,\"method\":\"vni\",\"allow_macro_when_vi_off\":true,"
                     "\"math\":{\"enabled\":true},\"assist\":{\"mode\":\"autocorrect\",\"display\":{\"idle_ms\":300}}}");
    assert(lc_config_sync(inst, &st, path) == 1);
    assert(st.allow_macro_when_vi_off == 1);
    assert(st.math_enabled == 1);
    assert(st.auto_capitalize == 1 && "thiếu khoá ⇒ mặc định schema = bật (D16)");
    assert(st.assist_mode == LC_ASSIST_MODE_AUTOCORRECT);
    /* E106: bộ gõ đọc `assist.display.idle_ms` (trước đây cứng 1 s, bỏ qua cài đặt). */
    assert(st.assist_idle_ms == 300);

    /* E146 (biên): ghi nguyên tử (tệp tạm + rename) cùng KÍCH THƯỚC và ép cùng MTIME với lần trước — đồng
     * hồ thô của kernel có thể cho hai lần ghi liên tiếp cùng mtime. Inode mới ⇒ vẫn phải nạp lại. */
    {
        struct stat before;
        assert(stat(path, &before) == 0);
        char tmp[sizeof(path) + 8];
        snprintf(tmp, sizeof(tmp), "%s.tmp", path);
        /* Cùng độ dài với nội dung hiện tại: chỉ đổi giá trị `idle_ms` 300 → 400. */
        write_file(tmp, "{\"config_version\":1,\"method\":\"vni\",\"allow_macro_when_vi_off\":true,"
                        "\"math\":{\"enabled\":true},\"assist\":{\"mode\":\"autocorrect\",\"display\":{\"idle_ms\":400}}}");
        struct timespec times[2] = {before.st_atim, before.st_mtim};
        assert(utimensat(AT_FDCWD, tmp, times, 0) == 0);
        assert(rename(tmp, path) == 0);
        struct stat after;
        assert(stat(path, &after) == 0);
        assert(after.st_size == before.st_size && "biên: cùng kích thước");
        assert(after.st_mtim.tv_sec == before.st_mtim.tv_sec && after.st_mtim.tv_nsec == before.st_mtim.tv_nsec);
        assert(lc_config_sync(inst, &st, path) == 1 && "E146: inode mới ⇒ nạp lại dù trùng mtime + kích thước");
        assert(st.assist_idle_ms == 400);
        assert(lc_config_sync(inst, &st, path) == 0 && "âm: không đổi gì ⇒ không nạp lại");
    }

    /* Config hỏng: engine giữ config cũ → cờ cũng giữ nguyên. */
    write_file(path, "{oops");
    assert(lc_config_sync(inst, &st, path) == 1);
    assert(st.allow_macro_when_vi_off == 1);
    assert(st.auto_capitalize == 1);
    assert(st.assist_idle_ms == 400 && "giữ giá trị của lần nạp hợp lệ gần nhất (ca E146 đặt 400)");
    ime_instance_free(inst);
    unlink(path);
}

/* state.json chung với khay: bật/tắt tiếng Việt — đọc mặc định khi chưa có file, ghi tạo cả thư mục cha, đồng bộ chỉ
 * khi file đổi, giữ khoá khác (`apps{}` của khay Windows / người dùng). */
static void test_state_file(void) {
    char dir[] = "/tmp/textvn_state_XXXXXX";
    assert(mkdtemp(dir));
    char path[256];
    snprintf(path, sizeof(path), "%s/sub/state.json", dir);

    assert(lc_state_read_enabled(path, 1) == 1 && "chưa có file → mặc định");
    assert(lc_state_read_enabled(path, 0) == 0);
    lc_config_state st;
    memset(&st, 0, sizeof(st));
    int enabled = 1;
    assert(lc_state_sync(&st, path, &enabled) == 0);

    assert(lc_state_write_enabled(path, 0) == 0 && "tạo cả thư mục cha");
    assert(lc_state_read_enabled(path, 1) == 0);
    assert(lc_state_sync(&st, path, &enabled) == 1 && enabled == 0);
    assert(lc_state_sync(&st, path, &enabled) == 0);

    write_file(path, "{\"global_enabled\":false,\"apps\":{\"x\":true}}");
    assert(lc_state_write_enabled(path, 1) == 0);
    FILE *f = fopen(path, "rb");
    char buf[512] = {0};
    assert(f && fread(buf, 1, sizeof(buf) - 1, f) > 0);
    fclose(f);
    assert(strstr(buf, "\"apps\"") && strstr(buf, "\"global_enabled\": true"));
    assert(lc_state_sync(&st, path, &enabled) == 1 && enabled == 1);

    char cmd[300];
    snprintf(cmd, sizeof(cmd), "rm -rf %s", dir);
    assert(system(cmd) == 0);
}

/* E125: công tắc Trợ lý của khay nằm trong state.json (`assist_enabled`). */
static void test_assist_state_file(void) {
    char dir[] = "/tmp/textvn_state_assist_XXXXXX";
    assert(mkdtemp(dir));
    char path[300];
    snprintf(path, sizeof(path), "%s/state.json", dir);

    assert(lc_state_read_assist_enabled(path, 0) == 0);
    assert(lc_state_read_assist_enabled(path, 1) == 1);
    lc_config_state st;
    memset(&st, 0, sizeof(st));
    int assist_en = 0;
    assert(lc_state_sync_assist(&st, path, &assist_en) == 0);

    assert(lc_state_write_assist_enabled(path, 1) == 0);
    assert(lc_state_read_assist_enabled(path, 0) == 1);
    assert(lc_state_sync_assist(&st, path, &assist_en) == 1 && assist_en == 1);
    assert(lc_state_write_assist_enabled(path, 0) == 0);
    assert(lc_state_read_assist_enabled(path, 1) == 0);
    /* Hai khoá cùng tệp không ghi đè nhau. */
    assert(lc_state_write_enabled(path, 0) == 0);
    assert(lc_state_read_assist_enabled(path, 1) == 0);
    assert(lc_state_read_enabled(path, 1) == 0);

    char cmd[300];
    snprintf(cmd, sizeof(cmd), "rm -rf %s", dir);
    assert(system(cmd) == 0);
}

/* R2-139: Ctrl+Shift+F9 = chuyển mã vùng bôi đen; Ctrl+F9 / Shift+F9 (Recall) và Ctrl+Shift+Space (toggle) KHÔNG. */
static void test_transcode_hotkey(void) {
    assert(lc_is_transcode_hotkey(0xffc6u, 1, 0, 1, 0) == 1); /* Ctrl+Shift+F9 */
    assert(lc_is_transcode_hotkey(0xffc6u, 1, 1, 1, 0) == 0); /* + Alt */
    assert(lc_is_transcode_hotkey(0xffc6u, 1, 0, 1, 1) == 0); /* + Super */
    assert(lc_is_transcode_hotkey(0xffc6u, 1, 0, 0, 0) == 0); /* Ctrl+F9 (Recall) */
    assert(lc_is_transcode_hotkey(0xffc6u, 0, 0, 1, 0) == 0); /* Shift+F9 (Recall) */
    assert(lc_is_transcode_hotkey(0xffc6u, 0, 0, 0, 0) == 0); /* F9 trần */
    assert(lc_is_transcode_hotkey(0xffc7u, 1, 0, 1, 0) == 0); /* F10 ≠ F9 */
    assert(lc_is_transcode_hotkey(0x20u, 1, 0, 1, 0) == 0);   /* Ctrl+Shift+Space = toggle */
}

/* SEL-4a: Ctrl+Shift+F7 = kiểm tra & sửa toàn vùng bôi đen; mọi phím/tổ hợp khác KHÔNG. */
static void test_selection_check_hotkey(void) {
    assert(lc_is_selection_check_hotkey(0xffc4u, 1, 0, 1, 0) == 1); /* Ctrl+Shift+F7 */
    assert(lc_is_selection_check_hotkey(0xffc4u, 1, 1, 1, 0) == 0); /* + Alt */
    assert(lc_is_selection_check_hotkey(0xffc4u, 1, 0, 1, 1) == 0); /* + Super */
    assert(lc_is_selection_check_hotkey(0xffc4u, 1, 0, 0, 0) == 0); /* Ctrl+F7 */
    assert(lc_is_selection_check_hotkey(0xffc4u, 0, 0, 1, 0) == 0); /* Shift+F7 */
    assert(lc_is_selection_check_hotkey(0xffc4u, 0, 0, 0, 0) == 0); /* F7 trần */
    assert(lc_is_selection_check_hotkey(0xffc6u, 1, 0, 1, 0) == 0); /* F9 ≠ F7 */
}

/* SEL-4a QA-PNB: lc_document_fix_selection qua SEL-1 C ABI (dương > 300B, âm sạch/URL/fence, biên fragment_start). */
static void test_document_fix_selection_pnb(void) {
    ime_instance *inst = engine_with("{\"config_version\":1}");
    char *fixed = NULL;
    size_t fixed_len = 999;

    /* Dương: đoạn dài > 300 byte nhiều lỗi, giữ emoji/CRLF/URL. */
    const char *doc =
        "\xf0\x9f\x9a\x80 T\xc3\xb4i t\xc3\xb4i \xc4\x91i h\xe1\xbb\x8d" "c r\xe1\xba\xa5t vui m\xe1\xbb\x97i ng\xc3\xa0y .\r\n"
        "xem b\xc3\xa1o c\xc3\xa1o t\xe1\xba\xa1i https://example.com/a.b nh\xc3\xa9 .\r\n"
        "h\xc3\xb4m nay tr\xe1\xbb\x9di \xc4\x91\xe1\xba\xb9p l\xe1\xba\xafm v\xc3\xa0 ch\xc3\xbang t\xc3\xb4i c\xc5\xa9ng r\xe1\xba\xa5t vui khi g\xe1\xba\xb7p nhau t\xe1\xba\xa1i th\xc6\xb0 vi\xe1\xbb\x87n .\r\n"
        "c\xc3\xa1" "c b\xe1\xba\xa1n c\xe1\xba\xa7n ki\xe1\xbb\x83m tra k\xe1\xbb\xb9 ng\xe1\xbb\xaf ph\xc3\xa1p  v\xc3\xa0 ch\xc3\xadnh t\xe1\xba\xa3 tr\xc6\xb0\xe1\xbb\x9b" "c khi g\xe1\xbb\xad"
        "i b\xe1\xba\xa3n cu\xe1\xbb\x91i c\xc3\xb9ng !\r\n"
        "C\xe1\xba\xa3m \xc6\xa1n m\xe1\xbb\x8di ng\xc6\xb0\xe1\xbb\x9di r\xe1\xba\xa5t nhi\xe1\xbb\x81u.";
    assert(strlen(doc) > 300u);
    assert(lc_document_fix_selection(inst, doc, strlen(doc), 0, &fixed, &fixed_len) == 1);
    assert(fixed != NULL && fixed_len == strlen(fixed));
    assert(strstr(fixed, "\xf0\x9f\x9a\x80 T\xc3\xb4i \xc4\x91i h\xe1\xbb\x8d" "c") != NULL);
    assert(strstr(fixed, "https://example.com/a.b") != NULL);
    assert(strstr(fixed, "H\xc3\xb4m nay tr\xe1\xbb\x9di") != NULL);
    assert(strstr(fixed, "ph\xc3\xa1p v\xc3\xa0") != NULL);
    free(fixed);
    fixed = NULL;

    /* Âm: văn bản sạch + URL + fenced code + tham số NULL/rỗng ⇒ 0, out_utf8 = NULL. */
    const char *clean = "T\xc3\xb4i \xc4\x91i h\xe1\xbb\x8d" "c t\xe1\xba\xa1i https://example.com/a.b.\n```\ntoi toi .\n```\n";
    assert(lc_document_fix_selection(inst, clean, strlen(clean), 0, &fixed, &fixed_len) == 0);
    assert(fixed == NULL && fixed_len == 0);
    assert(lc_document_fix_selection(inst, "", 0, 0, &fixed, &fixed_len) == 0);
    assert(lc_document_fix_selection(inst, NULL, 5, 0, &fixed, &fixed_len) == 0);

    /* Âm (D7): gợi ý mơ hồ (dấu phẩy cuối câu) không tự áp khi chưa có bảng xem trước. */
    const char *ambig = "T\xc3\xb4i \xc4\x91i h\xe1\xbb\x8d" "c,";
    assert(lc_document_fix_selection(inst, ambig, strlen(ambig), 0, &fixed, &fixed_len) == 0);
    assert(fixed == NULL);

    /* Biên: fragment_start bỏ viết hoa đầu đoạn có khoảng trắng dẫn đầu. */
    const char *frag = "  \xc4\x91i h\xe1\xbb\x8d" "c vui.";
    assert(lc_document_fix_selection(inst, frag, strlen(frag), 0, &fixed, &fixed_len) == 0);
    assert(fixed == NULL);

    /* Biên: NULL inst vẫn chạy được với từ điển dựng sẵn. */
    const char *repeat = "t\xc3\xb4i t\xc3\xb4i \xc4\x91i h\xe1\xbb\x8d" "c .";
    assert(lc_document_fix_selection(NULL, repeat, strlen(repeat), 1, &fixed, &fixed_len) == 1);
    assert(strcmp(fixed, "t\xc3\xb4i \xc4\x91i h\xe1\xbb\x8d" "c.") == 0);
    free(fixed);
    fixed = NULL;

    /* SEL-5b (G19a) — bản _counted trả số lỗi thực áp cho Dream RSI sel_fixes.
     * Dương: "tôi tôi đi học ." ⇒ 2 lỗi an toàn (lặp từ + dấu cách trước dấu chấm). */
    uint64_t fixes = 999;
    assert(lc_document_fix_selection_counted(NULL, repeat, strlen(repeat), 1, &fixed, &fixed_len,
                                             &fixes) == 1);
    assert(fixes == 2);
    free(fixed);
    fixed = NULL;
    /* Âm: sạch / mơ hồ ⇒ 0 lỗi; out_fixes NULL được. */
    fixes = 999;
    assert(lc_document_fix_selection_counted(inst, clean, strlen(clean), 0, &fixed, &fixed_len,
                                             &fixes) == 0);
    assert(fixes == 0 && fixed == NULL);
    fixes = 999;
    assert(lc_document_fix_selection_counted(inst, ambig, strlen(ambig), 0, &fixed, &fixed_len,
                                             &fixes) == 0);
    assert(fixes == 0);
    assert(lc_document_fix_selection_counted(NULL, repeat, strlen(repeat), 1, &fixed, &fixed_len,
                                             NULL) == 1);
    free(fixed);

    ime_instance_free(inst);
}

/* R2-139: cắt vùng bôi đen theo ranh giới UTF-8; không bao giờ xoá chữ SAU caret; dữ liệu lệch ⇒ fail-safe. */
static void test_transcode_selection_slice(void) {
    lc_selection_info info;

    const char *ascii = "Tieng Viet";
    assert(lc_selection_slice(ascii, 10, 6, 64000, &info) == 1);
    assert(info.start_byte == 6 && info.byte_len == 4 && info.char_len == 4);
    assert(info.del_offset == -4); /* 6 − 10 */

    const char *utf8 = "Di h\xe1\xbb\x99" "c."; /* "Di học." */
    assert(lc_selection_slice(utf8, 7, 4, 64000, &info) == 1);
    assert(info.start_byte == 4 && info.byte_len == 5 && info.char_len == 3);
    assert(info.del_offset == -3);

    /* Chọn ngược (anchor > cursor): start = cursor ⇒ del_offset == 0; luôn ∈ {0, −char_len}. */
    assert(lc_selection_slice(ascii, 6, 10, 64000, &info) == 1);
    assert(info.start_byte == 6 && info.char_len == 4 && info.del_offset == 0);
    assert(info.del_offset == 0 || info.del_offset == -(long)info.char_len);

    assert(lc_selection_slice(ascii, 5, 5, 64000, &info) == 0);  /* không có selection */
    assert(lc_selection_slice(ascii, 10, 0, 3, &info) == 0);     /* vượt trần */
    assert(lc_selection_slice(ascii, 99, 6, 64000, &info) == 0); /* cursor ngoài text */
    assert(lc_selection_slice("ab\xc3", 3, 1, 64000, &info) == 0); /* UTF-8 lỗi */
    assert(lc_selection_slice(NULL, 1, 0, 64000, &info) == 0);
}

/* R2-131/R2-134/R2-136 + SF-4: chữ mờ hiện kèm nhãn Tab; mọi cổng do session đặt (bảng Trợ lý, ô mật khẩu,
 * terminal) ⇒ ẩn; chữ rỗng/khoảng trắng hoặc bộ đệm không đủ ⇒ không vẽ. */
static void test_preview_label_gated(void) {
    char out[256];
    assert(lc_preview_label_gated(" phan mem", 0u, out, sizeof(out)) == 1);
    assert(strcmp(out, "\xe2\x87\xa5 phan mem") == 0);
    assert(lc_preview_label_gated("   ", 0u, out, sizeof(out)) == 0);
    char tiny[4];
    assert(lc_preview_label_gated("phan mem", 0u, tiny, sizeof(tiny)) == 0);
    assert(lc_preview_label_gated("phan mem", IME_GHOST_ASSIST_VISIBLE, out, sizeof(out)) == 0);
    assert(lc_preview_label_gated("phan mem", IME_GHOST_SECURE | IME_GHOST_TERMINAL, out, sizeof(out)) == 0);
    assert(lc_preview_label_gated(NULL, 0u, out, sizeof(out)) == 0);
}

/* R2-129: phím khi danh sách gợi ý SỐNG đang hiện — không chiếm phím gõ; Alt+1..3 áp, Esc đóng, phím khác bỏ. */
static void test_assist_live_key(void) {
    assert(lc_assist_live_key('a', 0, 0, 0) == LC_LIVE_KEEP);
    assert(lc_assist_live_key('1', 0, 0, 0) == LC_LIVE_KEEP); /* số trần = gõ số */
    assert(lc_assist_live_key(' ', 0, 0, 0) == LC_LIVE_KEEP);
    assert(lc_assist_live_key('.', 0, 0, 0) == LC_LIVE_KEEP);
    assert(lc_assist_live_key(0xff08, 0, 0, 0) == LC_LIVE_KEEP);     /* BackSpace */
    assert(lc_assist_live_key(0x01001ea1, 0, 0, 0) == LC_LIVE_KEEP); /* ạ (XKB vn) */
    assert(lc_assist_live_key(0xff1b, 0, 0, 0) == LC_LIVE_CLOSE);    /* Escape */
    assert(lc_assist_live_key('1', 0, 1, 0) == LC_LIVE_APPLY_1);
    assert(lc_assist_live_key('3', 0, 1, 0) == LC_LIVE_APPLY_1 + 2);
    assert(lc_assist_live_key('4', 0, 1, 0) == LC_LIVE_DISMISS);
    assert(lc_assist_live_key(0xff0d, 0, 0, 0) == LC_LIVE_DISMISS); /* Return */
    assert(lc_assist_live_key(0xff09, 0, 0, 0) == LC_LIVE_DISMISS); /* Tab */
    assert(lc_assist_live_key(0xff52, 0, 0, 0) == LC_LIVE_DISMISS); /* Up */
    assert(lc_assist_live_key('c', 1, 0, 0) == LC_LIVE_DISMISS);    /* Ctrl+C */
}

/* VK canonical của phím modifier mà adapter đưa session (phím chuyển Ctrl+Shift, Ctrl tap). */
static void test_modifier_vk(void) {
    assert(lc_modifier_vk(LC_MOD_KEY_CTRL) == LC_VK_CONTROL);
    assert(lc_modifier_vk(LC_MOD_KEY_SHIFT) == LC_VK_SHIFT);
    assert(lc_modifier_vk(LC_MOD_KEY_OTHER_MODIFIER) == LC_VK_MENU);
    assert(lc_modifier_vk(LC_MOD_NONE) == 0);
}

/* Nút Cài đặt của khay/menu tìm `textvn-settings` cạnh binary rồi theo PATH (phải thực thi được). */
static void test_find_settings_binary(void) {
    char dir[] = "/tmp/textvn_bin_XXXXXX";
    assert(mkdtemp(dir));
    char bin[300], out[512];
    snprintf(bin, sizeof(bin), "%s/textvn-settings", dir);
    write_file(bin, "#!/bin/sh\n");
    assert(lc_find_settings_binary(out, sizeof(out), dir) != 0 || strcmp(out, bin) != 0);
    assert(chmod(bin, 0755) == 0);
    assert(lc_find_settings_binary(out, sizeof(out), dir) == 0 && strcmp(out, bin) == 0);

    const char *old = getenv("PATH");
    char saved[4096];
    snprintf(saved, sizeof(saved), "%s", old ? old : "");
    char newpath[4400];
    snprintf(newpath, sizeof(newpath), ".:%s:%s", dir, saved);
    setenv("PATH", newpath, 1);
    assert(lc_find_settings_binary(out, sizeof(out), NULL) == 0 && strcmp(out, bin) == 0);
    setenv("PATH", saved, 1);

    unlink(bin);
    rmdir(dir);
}

/* Biên + âm: trần vùng bôi đen đúng bằng giới hạn, config đúng 256 KiB / vượt 1 byte / rỗng, state.json hỏng. */
static void test_boundaries(void) {
    lc_selection_info info;
    /* "Viet" = 4 ký tự: trần 4 ⇒ cắt được, trần 3 ⇒ từ chối (không cắt cụt). */
    assert(lc_selection_slice("Tieng Viet", 10, 6, 4, &info) == 1 && info.char_len == 4);
    assert(lc_selection_slice("Tieng Viet", 10, 6, 3, &info) == 0);
    /* Một ký tự (biên dưới) + ký tự 4 byte (emoji) cắt đúng ranh giới. */
    assert(lc_selection_slice("a", 1, 0, 64000, &info) == 1 && info.byte_len == 1);
    assert(lc_selection_slice("x\xf0\x9f\x98\x80", 2, 1, 64000, &info) == 1);
    assert(info.start_byte == 1 && info.byte_len == 4 && info.char_len == 1);

    char path[] = "/tmp/textvn_cfg_big_XXXXXX";
    int fd = mkstemp(path);
    assert(fd >= 0);
    close(fd);
    ime_instance *inst = engine_with("{\"config_version\":1}");
    lc_config_state st;
    memset(&st, 0, sizeof(st));
    const size_t cap = 256u * 1024u;
    const char *head = "{\"config_version\":1,\"allow_macro_when_vi_off\":true}";
    char *big = (char *)malloc(cap + 2);
    assert(big);
    /* Đúng 256 KiB (JSON hợp lệ + khoảng trắng đệm) ⇒ nạp. */
    memset(big, ' ', cap);
    memcpy(big, head, strlen(head));
    big[cap] = '\0';
    write_file(path, big);
    assert(lc_config_sync(inst, &st, path) == 1 && st.allow_macro_when_vi_off == 1);
    /* Vượt 1 byte ⇒ không đọc (chặn file khổng lồ), trạng thái giữ nguyên. */
    big[cap] = ' ';
    big[cap + 1] = '\0';
    write_file(path, big);
    assert(lc_config_sync(inst, &st, path) == 0 && st.allow_macro_when_vi_off == 1);
    /* Rỗng ⇒ không đọc. */
    write_file(path, "");
    assert(lc_config_sync(inst, &st, path) == 0 && st.allow_macro_when_vi_off == 1);
    free(big);
    ime_instance_free(inst);
    unlink(path);

    /* state.json hỏng / sai kiểu ⇒ đọc theo mặc định (không đoán bừa). */
    char sp[] = "/tmp/textvn_state_bad_XXXXXX";
    fd = mkstemp(sp);
    assert(fd >= 0);
    close(fd);
    write_file(sp, "{garbage");
    assert(lc_state_read_enabled(sp, 1) == 1 && lc_state_read_enabled(sp, 0) == 0);
    assert(lc_state_read_assist_enabled(sp, 1) == 1 && lc_state_read_assist_enabled(sp, 0) == 0);
    write_file(sp, "{\"global_enabled\":\"yes\",\"assist_enabled\":7}");
    assert(lc_state_read_enabled(sp, 1) == 1 && lc_state_read_enabled(sp, 0) == 0);
    assert(lc_state_read_assist_enabled(sp, 1) == 1 && lc_state_read_assist_enabled(sp, 0) == 0);
    assert(lc_state_read_enabled(NULL, 1) == 1 || lc_state_read_enabled(NULL, 1) == 0); /* không crash */
    unlink(sp);
}

int main(void) {
    test_boundaries();
    test_config_sync();
    test_state_file();
    test_assist_state_file();
    test_transcode_hotkey();
    test_selection_check_hotkey();
    test_document_fix_selection_pnb();
    test_transcode_selection_slice();
    test_preview_label_gated();
    test_assist_live_key();
    test_modifier_vk();
    test_find_settings_binary();
    printf("test_compose: OK\n");
    return 0;
}
