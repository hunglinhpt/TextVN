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

int main(void) {
    holds_and_keeps_order();
    leaves_normal_typing_alone();
    boundaries();
    puts("test_key_gate: OK");
    return 0;
}
