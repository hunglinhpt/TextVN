/* test_key_gate.c — E246: P/N/B của cửa giữ phím
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
#include "lc_key_gate.h"

#include <assert.h>
#include <stdio.h>

#define ENTER 0xff0du
#define SPACE 0x20u

static lc_gate_key key(uint32_t sym) {
    lc_gate_key k = {sym, sym + 1u, sym + 2u};
    return k;
}

/* P: chữ tới sát sau Enter / dấu cách được giữ, phím sau xếp hàng, giao đúng thứ tự và đủ mã phím. */
static void holds_and_keeps_order(void) {
    lc_key_gate g;
    lc_key_gate_clear(&g);
    lc_key_gate_forwarded(&g, ENTER, 1000);
    assert(lc_key_gate_should_hold(&g, 1, 1002));
    assert(lc_key_gate_push(&g, key('d')));
    assert(lc_key_gate_should_hold(&g, 0, 1003)); /* dấu cách, Enter, phím tắt sau đó cũng không được vượt */
    assert(lc_key_gate_push(&g, key(SPACE)));
    assert(lc_key_gate_push(&g, key(ENTER)));
    assert(lc_key_gate_wait_ms(&g, 1, 1003) == 77);
    assert(lc_key_gate_wait_ms(&g, 1, 1080) == 0);
    lc_gate_key k;
    assert(lc_key_gate_pop(&g, &k) && k.sym == 'd' && k.code == 'd' + 1u && k.state == 'd' + 2u);
    assert(lc_key_gate_pop(&g, &k) && k.sym == SPACE);
    /* Dấu cách vừa giao lại được trả cho ứng dụng ⇒ phím còn lại chờ tiếp một nhịp. */
    lc_key_gate_forwarded(&g, SPACE, 1080);
    assert(lc_key_gate_wait_ms(&g, 1, 1080) == 40);
    assert(lc_key_gate_pop(&g, &k) && k.sym == ENTER);
    assert(!lc_key_gate_pop(&g, &k));
}

/* N: gõ bình thường, chế độ tiếng Anh, phím không mở từ, chưa trả phím nào ⇒ không giữ. */
static void leaves_normal_typing_alone(void) {
    lc_key_gate g;
    lc_key_gate_clear(&g);
    assert(!lc_key_gate_should_hold(&g, 1, 0));
    lc_key_gate_forwarded(&g, ENTER, 1000);
    assert(!lc_key_gate_should_hold(&g, 0, 1001));
    assert(!lc_key_gate_should_hold(&g, 1, 1060));
    lc_key_gate_forwarded(&g, SPACE, 2000);
    assert(!lc_key_gate_should_hold(&g, 1, 2030)); /* gõ gối phím sau dấu cách */
    assert(lc_key_gate_wait_ms(&g, 1, 2000) == 0); /* không giữ gì ⇒ không hẹn giờ */
    lc_key_gate_clear(NULL);
    assert(!lc_key_gate_should_hold(NULL, 1, 0) && !lc_key_gate_push(NULL, key('a')));
}

/* B: đúng mốc, mất con trỏ, đồng hồ lùi, hàng đợi đầy và quay vòng. */
static void boundaries(void) {
    lc_key_gate g;
    lc_gate_key k;
    lc_key_gate_clear(&g);
    lc_key_gate_forwarded(&g, 0xff8du, 1000); /* Enter bàn phím số */
    assert(lc_key_gate_should_hold(&g, 1, 1039) && !lc_key_gate_should_hold(&g, 1, 1040));
    assert(lc_key_gate_should_hold(&g, 1, 990));
    assert(lc_key_gate_push(&g, key('a')));
    assert(lc_key_gate_wait_ms(&g, 1, 1079) == 1);
    /* Trang chat bỏ con trỏ sau khi gửi: chờ tới 300 ms rồi thôi. */
    assert(lc_key_gate_wait_ms(&g, 0, 1080) == 10);
    assert(lc_key_gate_wait_ms(&g, 0, 1299) == 10);
    assert(lc_key_gate_wait_ms(&g, 0, 1300) == 0);
    assert(lc_key_gate_pop(&g, &k));
    lc_key_gate_forwarded(&g, SPACE, 3000);
    assert(lc_key_gate_should_hold(&g, 1, 3014) && !lc_key_gate_should_hold(&g, 1, 3015));
    for (uint32_t i = 0; i < LC_KEY_GATE_MAX; ++i) assert(lc_key_gate_push(&g, key(i)));
    assert(!lc_key_gate_push(&g, key(999)));
    for (uint32_t i = 0; i < LC_KEY_GATE_MAX; ++i) assert(lc_key_gate_pop(&g, &k) && k.sym == i);
    assert(!lc_key_gate_pop(&g, &k));
}

/* E253 P/N/B: hành động thống nhất khi timer nổ (gồm ngữ cảnh giả IBus gate_outs lẻ) và khi đổi bộ gõ / mất focus. */
static void e253_fire_and_deactivate_actions(void) {
    lc_key_gate g;
    lc_key_gate_clear(&g);

    /* B: hàng đợi rỗng hoặc NULL ⇒ LC_GATE_NONE. */
    assert(lc_key_gate_fire_action(NULL, 1, 0, 1000) == LC_GATE_NONE);
    assert(lc_key_gate_fire_action(&g, 1, 0, 1000) == LC_GATE_NONE);
    assert(lc_key_gate_deactivate_action(NULL, 1, 1, 0) == LC_GATE_NONE);
    assert(lc_key_gate_deactivate_action(&g, 1, 1, 0) == LC_GATE_NONE);

    lc_key_gate_forwarded(&g, ENTER, 1000);
    assert(lc_key_gate_push(&g, key('a')));

    /* P1 (fire): chưa hết nhịp giữ ⇒ WAIT; hết nhịp + có ô nhận + không mật khẩu ⇒ DRAIN. */
    assert(lc_key_gate_fire_action(&g, 1, 0, 1079) == LC_GATE_WAIT);
    assert(lc_key_gate_fire_action(&g, 1, 0, 1080) == LC_GATE_DRAIN);

    /* P2 (fire — E253 IBus gate_outs lẻ): mất ô nhận thật (focused == 0) chờ tới 300 ms rồi DROP, KHÔNG DRAIN. */
    assert(lc_key_gate_fire_action(&g, 0, 0, 1080) == LC_GATE_WAIT);
    assert(lc_key_gate_fire_action(&g, 0, 0, 1299) == LC_GATE_WAIT);
    assert(lc_key_gate_fire_action(&g, 0, 0, 1300) == LC_GATE_DROP);

    /* N1 (fire): chuyển sang ô mật khẩu ⇒ hết nhịp phải DROP, không giao chữ. */
    assert(lc_key_gate_fire_action(&g, 1, 1, 1080) == LC_GATE_DROP);

    /* P3 (deactivate — E253 Fcitx5/IBus B2): đổi bộ gõ khi còn ô nhận thường ⇒ FLUSH (giao hết, không mất chữ). */
    assert(lc_key_gate_deactivate_action(&g, 1, 1, 0) == LC_GATE_FLUSH);

    /* N2 (deactivate): đổi bộ gõ ở ô mật khẩu hoặc khi không có ô nhận ⇒ DROP. */
    assert(lc_key_gate_deactivate_action(&g, 1, 1, 1) == LC_GATE_DROP);
    assert(lc_key_gate_deactivate_action(&g, 1, 0, 0) == LC_GATE_DROP);
    assert(lc_key_gate_deactivate_action(&g, 1, 0, 1) == LC_GATE_DROP);

    /* B2 (deactivate — giữ E246): chỉ focus-out tạm thời ở ô thường ⇒ WAIT; ô mật khẩu ⇒ DROP. */
    assert(lc_key_gate_deactivate_action(&g, 0, 0, 0) == LC_GATE_WAIT);
    assert(lc_key_gate_deactivate_action(&g, 0, 1, 0) == LC_GATE_WAIT);
    assert(lc_key_gate_deactivate_action(&g, 0, 0, 1) == LC_GATE_DROP);
}

/* E264 (#530) P/N/B: nhịp lắng hậu-focus khi ô chat refocus trễ (Firefox đứng hình lúc Enter). */
static void e264_focus_settle_after_refocus_pnb(void) {
    lc_key_gate g;
    lc_key_gate_clear(&g);

    /* P1 (máy chậm): blur lúc +50 ms, focus quay lại lúc +95 ms (sau mốc 80 ms) ⇒ phải chờ thêm đủ 30 ms lắng (+125 ms). */
    lc_key_gate_forwarded(&g, ENTER, 1000);
    assert(lc_key_gate_push(&g, key('d')));
    lc_key_gate_note_focus(&g, 0, 1050);
    assert(lc_key_gate_wait_ms(&g, 0, 1080) == 10);
    lc_key_gate_note_focus(&g, 1, 1095);
    assert(lc_key_gate_wait_ms(&g, 1, 1100) == 25);
    assert(lc_key_gate_fire_action(&g, 1, 0, 1100) == LC_GATE_WAIT);
    assert(lc_key_gate_wait_ms(&g, 1, 1124) == 1);
    assert(lc_key_gate_wait_ms(&g, 1, 1125) == 0);
    assert(lc_key_gate_fire_action(&g, 1, 0, 1125) == LC_GATE_DRAIN);

    /* P2 (blur xảy ra TRƯỚC khi phím 'd' tới trong cửa sổ 40 ms): mốc mất focus vẫn được nhớ. */
    lc_key_gate_clear(&g);
    lc_key_gate_forwarded(&g, ENTER, 2000);
    lc_key_gate_note_focus(&g, 0, 2005);
    assert(lc_key_gate_should_hold(&g, 1, 2015));
    assert(lc_key_gate_push(&g, key('d')));
    lc_key_gate_note_focus(&g, 1, 2090);
    assert(lc_key_gate_wait_ms(&g, 1, 2090) == 30);
    assert(lc_key_gate_wait_ms(&g, 1, 2120) == 0);

    /* N1 (máy nhanh, refocus sớm +35 ms): tới mốc 80 ms đã lắng 45 ms ≥ 30 ms ⇒ giao ngay ở 80 ms, không thêm trễ. */
    lc_key_gate_clear(&g);
    lc_key_gate_forwarded(&g, ENTER, 3000);
    assert(lc_key_gate_push(&g, key('d')));
    lc_key_gate_note_focus(&g, 0, 3005);
    lc_key_gate_note_focus(&g, 1, 3035);
    assert(lc_key_gate_wait_ms(&g, 1, 3080) == 0);
    assert(lc_key_gate_fire_action(&g, 1, 0, 3080) == LC_GATE_DRAIN);

    /* N2 (không blur): không thêm nhịp lắng; giao ngay ở 80 ms. */
    lc_key_gate_clear(&g);
    lc_key_gate_forwarded(&g, ENTER, 4000);
    assert(lc_key_gate_push(&g, key('d')));
    lc_key_gate_note_focus(&g, 1, 4075);
    assert(lc_key_gate_wait_ms(&g, 1, 4080) == 0);

    /* B1 (focus quay lại sát trần 300 ms): bị kẹp tại 300 ms, rồi DRAIN (không vượt trần, không mất phím). */
    lc_key_gate_clear(&g);
    lc_key_gate_forwarded(&g, ENTER, 5000);
    assert(lc_key_gate_push(&g, key('d')));
    lc_key_gate_note_focus(&g, 0, 5050);
    lc_key_gate_note_focus(&g, 1, 5285);
    assert(lc_key_gate_wait_ms(&g, 1, 5285) == 15);
    assert(lc_key_gate_wait_ms(&g, 1, 5300) == 0);
    assert(lc_key_gate_fire_action(&g, 1, 0, 5300) == LC_GATE_DRAIN);

    /* B2 (blur lần hai trước khi hết lắng + NULL an toàn + đồng hồ lùi): làm mới mốc lắng. */
    lc_key_gate_clear(&g);
    lc_key_gate_forwarded(&g, ENTER, 6000);
    assert(lc_key_gate_push(&g, key('d')));
    lc_key_gate_note_focus(&g, 0, 6050);
    lc_key_gate_note_focus(&g, 1, 6090);
    lc_key_gate_note_focus(&g, 0, 6100);
    lc_key_gate_note_focus(&g, 1, 6110);
    assert(lc_key_gate_wait_ms(&g, 1, 6105) == 30); /* đồng hồ lùi */
    assert(lc_key_gate_wait_ms(&g, 1, 6139) == 1);
    assert(lc_key_gate_wait_ms(&g, 1, 6140) == 0);
    lc_key_gate_note_focus(NULL, 1, 6140);
}

/* E264 (#530 D-Bus trace 52450604323) P/N/B: Firefox chậm gửi FocusOut ở +133 ms (> ENTER_HOLD_MS 80 ms)
 * ⇒ cửa giữ phải chờ xác nhận Enter (surrounding rỗng/\n hoặc FocusOut, trần 220 ms) thay vì xả ở 80 ms. */
static void e264_waits_for_enter_ack_before_focus_out_pnb(void) {
    lc_key_gate g;
    lc_key_gate_clear(&g);

    /* P1 (đúng trace D-Bus 52450604323): Enter +0 ms, 'd' +1 ms, FocusOut +133 ms, FocusIn +138 ms.
     * Ở +80 ms và +130 ms Firefox chưa báo gì ⇒ phải tiếp tục chờ; sau FocusIn +138 ms chờ đủ 30 ms (+168 ms) rồi DRAIN. */
    lc_key_gate_forwarded(&g, ENTER, 1000);
    lc_key_gate_expect_enter_ack(&g);
    assert(lc_key_gate_push(&g, key('d')));
    assert(lc_key_gate_wait_ms(&g, 1, 1080) == 10);
    assert(lc_key_gate_fire_action(&g, 1, 0, 1080) == LC_GATE_WAIT);
    assert(lc_key_gate_wait_ms(&g, 1, 1130) == 10);
    lc_key_gate_note_focus(&g, 0, 1133);
    assert(lc_key_gate_wait_ms(&g, 0, 1135) == 10);
    lc_key_gate_note_focus(&g, 1, 1138);
    assert(lc_key_gate_wait_ms(&g, 1, 1140) == 28);
    assert(lc_key_gate_wait_ms(&g, 1, 1168) == 0);
    assert(lc_key_gate_fire_action(&g, 1, 0, 1168) == LC_GATE_DRAIN);

    /* P2 (trang plain nhanh: surrounding rỗng báo về ở +15 ms): tới mốc 80 ms đã có ack ⇒ giao ngay ở 80 ms. */
    lc_key_gate_clear(&g);
    lc_key_gate_forwarded(&g, ENTER, 2000);
    lc_key_gate_expect_enter_ack(&g);
    assert(lc_key_gate_push(&g, key('d')));
    lc_key_gate_note_enter_ack(&g);
    assert(lc_key_gate_wait_ms(&g, 1, 2080) == 0);
    assert(lc_key_gate_fire_action(&g, 1, 0, 2080) == LC_GATE_DRAIN);

    /* N1 (Space không phải Enter): expect_enter_ack không có tác dụng, giao ngay ở 40 ms. */
    lc_key_gate_clear(&g);
    lc_key_gate_forwarded(&g, SPACE, 3000);
    lc_key_gate_expect_enter_ack(&g);
    assert(lc_key_gate_push(&g, key('a')));
    assert(lc_key_gate_wait_ms(&g, 1, 3040) == 0);

    /* B1 (ứng dụng có surrounding nhưng không bao giờ đổi text sau Enter): dừng chờ ack ở 220 ms rồi DRAIN, không mất phím. */
    lc_key_gate_clear(&g);
    lc_key_gate_forwarded(&g, ENTER, 4000);
    lc_key_gate_expect_enter_ack(&g);
    assert(lc_key_gate_push(&g, key('d')));
    assert(lc_key_gate_wait_ms(&g, 1, 4219) == 10);
    assert(lc_key_gate_wait_ms(&g, 1, 4220) == 0);
    assert(lc_key_gate_fire_action(&g, 1, 0, 4220) == LC_GATE_DRAIN);
    lc_key_gate_expect_enter_ack(NULL);
    lc_key_gate_note_enter_ack(NULL);
}

int main(void) {
    holds_and_keeps_order();
    leaves_normal_typing_alone();
    boundaries();
    e253_fire_and_deactivate_actions();
    e264_focus_settle_after_refocus_pnb();
    e264_waits_for_enter_ack_before_focus_out_pnb();
    puts("test_key_gate: OK");
    return 0;
}
