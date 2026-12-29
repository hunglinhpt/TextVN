/* key_gate.c — E246, xem lc_key_gate.h
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
#include "lc_key_gate.h"

#include <string.h>

/* Phím dồn trong hàng đợi của ứng dụng tới cách nhau vài ms; người gõ nhanh thật cách nhau từ khoảng 40 ms. Sau dấu cách, gõ
 * gối phím có thể sát hơn nên khoảng xét hẹp hơn. Cùng mức với `replay.rs` của Windows cho Enter. */
#define ENTER_START_MS 40u  /* hygiene-session: os (nhịp gửi lại phím của module GTK) */
#define ENTER_HOLD_MS  80u  /* hygiene-session: os (nhịp gửi lại phím của module GTK) */
#define KEY_START_MS   15u  /* hygiene-session: os (nhịp gửi lại phím của module GTK) */
#define KEY_HOLD_MS    40u  /* hygiene-session: os (nhịp gửi lại phím của module GTK) */
#define HOLD_MAX_MS      300u /* hygiene-session: os (nhịp trang chat bỏ rồi trả con trỏ) */
#define FOCUS_POLL_MS    10u  /* hygiene-session: os (nhịp trang chat bỏ rồi trả con trỏ) */
#define FOCUS_SETTLE_MS  30u  /* hygiene-session: os (nhịp lắng hậu-focus của Firefox/GTK trước khi gửi preedit — E264) */
#define ENTER_ACK_MAX_MS 180u /* hygiene-session: os (trần chờ xác nhận Enter từ Firefox/GTK — lớn hơn +133 ms và nhỏ hơn RESET_AFTER_ENTER_MS 250 ms — E264 #530) */

#define SYM_RETURN   0xff0du
#define SYM_KP_ENTER 0xff8du

static uint64_t since(const lc_key_gate *g, uint64_t now_ms) {
    return now_ms > g->forwarded_ms ? now_ms - g->forwarded_ms : 0;
}

void lc_key_gate_clear(lc_key_gate *g) {
    if (g) memset(g, 0, sizeof(*g));
}

void lc_key_gate_forwarded(lc_key_gate *g, uint32_t sym, uint64_t now_ms) {
    if (!g) return;
    g->forwarded = 1;
    g->forwarded_ms = now_ms;
    g->enter = sym == SYM_RETURN || sym == SYM_KP_ENTER;
    g->wait_enter_ack = 0;
    g->saw_unfocused = 0;
    g->focus_settled = 0;
    g->focus_return_ms = 0;
}

void lc_key_gate_expect_enter_ack(lc_key_gate *g) {
    if (!g || !g->enter) return;
    g->wait_enter_ack = 1;
}

void lc_key_gate_note_enter_ack(lc_key_gate *g) {
    if (!g) return;
    g->wait_enter_ack = 0;
}

void lc_key_gate_note_focus(lc_key_gate *g, int focused, uint64_t now_ms) {
    if (!g) return;
    if (!focused) {
        /* E264 (#530): FocusOut chính là tín hiệu trang chat đã xử lý Enter và blur;
         * chuyển sang theo dõi nhịp lắng hậu-focus (saw_unfocused). */
        g->wait_enter_ack = 0;
        g->saw_unfocused = 1;
        g->focus_settled = 0;
    } else if (g->saw_unfocused && !g->focus_settled) {
        g->focus_settled = 1;
        g->focus_return_ms = now_ms;
    }
}

int lc_key_gate_should_hold(const lc_key_gate *g, int opens_word, uint64_t now_ms) {
    if (!g) return 0;
    if (g->count > 0) return 1; /* phím trước còn đang giữ: mọi phím sau xếp hàng theo */
    if (!opens_word || !g->forwarded) return 0;
    return since(g, now_ms) < (g->enter ? ENTER_START_MS : KEY_START_MS);
}

int lc_key_gate_push(lc_key_gate *g, lc_gate_key key) {
    if (!g || g->count >= LC_KEY_GATE_MAX) return 0;
    g->keys[(g->head + g->count) % LC_KEY_GATE_MAX] = key;
    g->count++;
    return 1;
}

uint32_t lc_key_gate_wait_ms(const lc_key_gate *g, int focused, uint64_t now_ms) {
    if (!g || g->count == 0) return 0;
    const uint64_t passed = since(g, now_ms);
    const uint32_t hold = g->enter ? ENTER_HOLD_MS : KEY_HOLD_MS;
    if (passed < hold) return (uint32_t)(hold - passed);
    if (passed >= HOLD_MAX_MS) return 0;
    if (!focused) return FOCUS_POLL_MS;
    if (g->enter && g->wait_enter_ack && passed < ENTER_ACK_MAX_MS) return FOCUS_POLL_MS;
    if (g->saw_unfocused) {
        /* E264: sau khi ô chat bỏ rồi trả con trỏ (refocus), chờ thêm nhịp lắng để Firefox/GTK xong
         * Reset()/SetContentType() hậu-focus trước khi mở preedit đầu từ; không vượt trần HOLD_MAX_MS. */
        const uint64_t settled = (g->focus_settled && now_ms > g->focus_return_ms)
                                     ? (now_ms - g->focus_return_ms)
                                     : 0;
        if (settled < FOCUS_SETTLE_MS) {
            const uint64_t need = FOCUS_SETTLE_MS - settled;
            const uint64_t cap = HOLD_MAX_MS - passed;
            return (uint32_t)(need < cap ? need : cap);
        }
    }
    return 0;
}

int lc_key_gate_pop(lc_key_gate *g, lc_gate_key *out) {
    if (!g || !out || g->count == 0) return 0;
    *out = g->keys[g->head];
    g->head = (g->head + 1u) % LC_KEY_GATE_MAX;
    g->count--;
    return 1;
}

lc_gate_action lc_key_gate_fire_action(const lc_key_gate *g, int focused, int secure, uint64_t now_ms) {
    if (!g || g->count == 0) return LC_GATE_NONE;
    if (lc_key_gate_wait_ms(g, focused, now_ms) != 0) return LC_GATE_WAIT;
    if (!focused || secure) return LC_GATE_DROP;
    return LC_GATE_DRAIN;
}

lc_gate_action lc_key_gate_deactivate_action(const lc_key_gate *g, int switching, int focused, int secure) {
    if (!g || g->count == 0) return LC_GATE_NONE;
    if (secure) return LC_GATE_DROP;
    if (!switching) return LC_GATE_WAIT;
    return focused ? LC_GATE_FLUSH : LC_GATE_DROP;
}
