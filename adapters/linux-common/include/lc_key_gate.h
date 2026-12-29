/* lc_key_gate.h — E246: chữ gõ sát sau một phím trả cho ứng dụng phải tới SAU phím đó
 * SPDX-License-Identifier: GPL-3.0-or-later
 *
 * Module IBus/Fcitx5 trong ứng dụng GTK (Chrome, Edge, Firefox…) hỏi bộ gõ không đồng bộ: phím bộ gõ không nhận (Enter, dấu
 * cách) được module gửi LẠI vào CUỐI hàng đợi phím của ứng dụng, còn chữ đang soạn đi đường riêng và tới ngay. Ứng dụng vừa
 * chậm thì phím kế đã nằm sẵn trong hàng đợi, nên chữ của nó tới trước Enter: hai tin dính làm một, hoặc mất dấu cách.
 *
 * Cửa này giữ phím mở đầu từ tới sát sau phím vừa trả, đủ lâu để ứng dụng nhận xong phím đó, rồi giao lại đúng thứ tự. Đây là
 * cách bù cho toolkit Linux, không phải nghiệp vụ gõ (session vẫn quyết mọi phím khi được giao). Dùng chung IBus và Fcitx5
 * (G22). G8: hàng đợi chỉ sống trong bộ nhớ, không bao giờ log.
 */
#ifndef TEXTVN_LC_KEY_GATE_H
#define TEXTVN_LC_KEY_GATE_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Số phím giữ tối đa. Đầy ⇒ `lc_key_gate_push` trả 0, adapter giao hết ngay (không mất phím). */
#define LC_KEY_GATE_MAX 128u

/* Phím như toolkit đưa tới (keysym, keycode, cờ phím bổ trợ của chính toolkit đó). */
typedef struct lc_gate_key {
    uint32_t sym;
    uint32_t code;
    uint32_t state;
} lc_gate_key;

typedef struct lc_key_gate {
    uint64_t    forwarded_ms;    /* lúc trả phím gần nhất cho ứng dụng */
    int         forwarded;       /* đã từng trả phím nào chưa */
    int         enter;           /* phím đó là Enter */
    int         wait_enter_ack;  /* E264 (#530): chờ client xác nhận đã xử lý Enter (surrounding rỗng/\n hoặc FocusOut) */
    int         saw_unfocused;   /* E264: đã mất focus (hoặc vào ngữ cảnh giả) sau lần forward gần nhất */
    int         focus_settled;   /* E264: đã ghi mốc focus_return_ms khi con trỏ quay lại ô thật */
    uint64_t    focus_return_ms; /* E264: mốc con trỏ quay lại ô thật sau khi mất focus */
    uint32_t    head;
    uint32_t    count;
    lc_gate_key keys[LC_KEY_GATE_MAX];
} lc_key_gate;

void lc_key_gate_clear(lc_key_gate *g);
/* Vừa trả một phím nhấn (không phải phím bổ trợ) cho ứng dụng. `sym` = keysym X11. */
void lc_key_gate_forwarded(lc_key_gate *g, uint32_t sym, uint64_t now_ms);
/* E264 (#530): client hỗ trợ surrounding text vừa nhận Enter ⇒ giữ thêm tới khi client báo đã xử lý Enter
 * (surrounding rỗng/`\n` hoặc FocusOut, tối đa ENTER_ACK_MAX_MS) để không xả trước FocusOut khi Firefox chậm. */
void lc_key_gate_expect_enter_ack(lc_key_gate *g);
/* E264 (#530): client đã báo surrounding text rỗng hoặc kết thúc bằng '\n' ⇒ đã xử lý xong Enter. */
void lc_key_gate_note_enter_ack(lc_key_gate *g);
/* E264: báo thay đổi trạng thái focus thật (0 = mất focus / ngữ cảnh giả, 1 = quay lại ô thật).
 * Khi quay lại sau khi mất focus, cửa giữ thêm nhịp lắng ngắn để Firefox/GTK hoàn tất Reset() hậu-focus
 * trước khi mở preedit đầu từ (vẫn tôn trọng trần HOLD_MAX_MS). */
void lc_key_gate_note_focus(lc_key_gate *g, int focused, uint64_t now_ms);
/* 1 = phải giữ phím nhấn này. `opens_word` = phím sẽ mở một từ đang soạn (chữ, đang bật tiếng Việt, không Ctrl/Alt/Super). */
int lc_key_gate_should_hold(const lc_key_gate *g, int opens_word, uint64_t now_ms);
/* Trả 0 khi đầy. */
int lc_key_gate_push(lc_key_gate *g, lc_gate_key key);
/* Còn phải chờ bao nhiêu ms mới được giao phím giữ; 0 = giao được, hoặc đã chờ hết mức. Trang chat bỏ con trỏ ngay sau khi gửi
 * rồi trả lại: đang mất con trỏ thì chờ thêm. Hết mức mà `focused` vẫn 0 ⇒ adapter bỏ các phím đó, không ô nào nhận chúng. */
uint32_t lc_key_gate_wait_ms(const lc_key_gate *g, int focused, uint64_t now_ms);
/* E253: hành động thống nhất cho IBus và Fcitx5 khi timer nổ hoặc khi đổi bộ gõ (G22). */
typedef enum lc_gate_action {
    LC_GATE_NONE  = 0, /* hàng đợi rỗng */
    LC_GATE_WAIT  = 1, /* giữ nguyên hàng đợi và chờ tiếp */
    LC_GATE_DRAIN = 2, /* giao một nhịp (dừng sau phím trả cho ứng dụng) */
    LC_GATE_FLUSH = 3, /* giao hết ngay trước khi đổi bộ gõ để không mất chữ (B2) */
    LC_GATE_DROP  = 4  /* xoá bỏ (không có ô nhận thật hoặc ô mật khẩu) */
} lc_gate_action;

/* Lấy phím giữ lâu nhất. Trả 0 khi hết. */
int lc_key_gate_pop(lc_key_gate *g, lc_gate_key *out);
/* E253: quyết định khi timer nổ. `focused` = 0 khi mất con trỏ hoặc đang gắn ngữ cảnh giả (IBus gate_outs lẻ). */
lc_gate_action lc_key_gate_fire_action(const lc_key_gate *g, int focused, int secure, uint64_t now_ms);
/* E253: quyết định khi bộ gõ tắt/đổi (`switching = 1`) hoặc chỉ mất con trỏ (`switching = 0`). */
lc_gate_action lc_key_gate_deactivate_action(const lc_key_gate *g, int switching, int focused, int secure);

#ifdef __cplusplus
}
#endif

#endif /* TEXTVN_LC_KEY_GATE_H */
