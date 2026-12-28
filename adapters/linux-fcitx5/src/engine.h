/* engine.h — Engine Fcitx5 của TextVN
 * SPDX-License-Identifier: GPL-3.0-or-later
 *
 * Addon loại InputMethod: chính object này là InputMethodEngine (không có API
 * "registerInputMethod" trong Fcitx5 — entry lấy từ inputmethod/textvn.conf).
 * Mô hình preedit dùng chung: lc_compose.h.
 */

#ifndef TEXTVN_FCITX5_ENGINE_H
#define TEXTVN_FCITX5_ENGINE_H

#include <fcitx-utils/event.h>
#include <fcitx/action.h>
#include <fcitx/addonfactory.h>
#include <fcitx/addonmanager.h>
#include <fcitx/inputcontext.h>
#include <fcitx/inputcontextproperty.h>
#include <fcitx/inputmethodengine.h>
#include <fcitx/instance.h>

#include <cstdint>
#include <functional>
#include <memory>
#include <string>

#include "lc_compose.h"
#include "lc_drive.h"
#include "lc_edit_batch.h"
#include "lc_emoji.h"
#include "lc_key_gate.h"
#include "linux_common.h"
#include "textvn_ffi.h"

namespace textvn {

class TextVNEngine;

/* State per InputContext: engine riêng + preedit + config đã nạp. */
/* SF-15b: số khe timer session (id 1 = dừng gõ, 2 = tự sửa Mode 2; id ≥ khe ⇒ bỏ qua). */
#define TEXTVN_FCITX5_DRIVE_TIMERS 8

class TextVNState : public fcitx::InputContextProperty {
public:
    explicit TextVNState(fcitx::InputContext *ic);
    ~TextVNState() override;
    TextVNState(const TextVNState &) = delete;
    TextVNState &operator=(const TextVNState &) = delete;

    fcitx::InputContext *ic;
    ime_instance *inst = nullptr; /* chỉ cho nhánh riêng adapter: Bảng Emoji, chuyển mã vùng bôi đen */
    lc_config_state config{};
    int terminalApp = -1;     /* -1 = chưa tra ic->program() (không đổi trong đời input context) */
    /* P12: Bộ chọn Emoji nhẹ qua Fcitx5 CommonCandidateList (X11 + Wayland) */
    lc_emoji_picker emoji{};
    /* R2-165: chỉnh sửa document của phím đang xử lý (tối đa 1 xoá + 1 commit). */
    lc_edit_batch edits{};
    /* R2-167: preedit chỉ được xoá SAU commit đã gom (commit trước, xoá preedit sau). */
    bool clearPreeditAfterCommit = false;
    /* SF-15b / SF-23a: session điều khiển mọi phím — `drive.session` NULL ⇒ phím đi thẳng (fail-open). */
    lc_drive drive{};
    lc_drive_ops driveOps{};
    bool driveTried = false;
    void *driveEngine = nullptr; /* TextVNEngine* cho callback lc_drive */
    std::unique_ptr<fcitx::EventSourceTime> driveTimer[TEXTVN_FCITX5_DRIVE_TIMERS];
    std::unique_ptr<fcitx::EventSourceTime> driveRetired; /* nguồn timer vừa chạy xong */
    /* E246: chữ tới sát sau phím vừa trả cho ứng dụng thì giữ lại một nhịp (lc_key_gate.h). */
    lc_key_gate gate{};
    std::unique_ptr<fcitx::EventSourceTime> gateTimer;
    bool drivePreedit = false;
    bool driveDropCommit = false;
    bool driveVi = true;
    bool driveAssist = true; /* E125: công tắc Trợ lý (khay) đã đồng bộ vào session */
    uint32_t driveAssistCount = 0;
    std::string driveSurrText;
    unsigned driveSurrCursor = 0;
    bool driveSurrValid = false;
};

class TextVNEngine : public fcitx::InputMethodEngineV2 {
public:
    explicit TextVNEngine(fcitx::Instance *instance);
    ~TextVNEngine() override;

    void keyEvent(const fcitx::InputMethodEntry &entry, fcitx::KeyEvent &keyEvent) override;
    void activate(const fcitx::InputMethodEntry &entry, fcitx::InputContextEvent &event) override;
    void deactivate(const fcitx::InputMethodEntry &entry,
                    fcitx::InputContextEvent &event) override;
    void reset(const fcitx::InputMethodEntry &entry, fcitx::InputContextEvent &event) override;
    std::string subModeLabelImpl(const fcitx::InputMethodEntry &entry,
                                 fcitx::InputContext &ic) override;
    std::string subModeIconImpl(const fcitx::InputMethodEntry &entry,
                                fcitx::InputContext &ic) override;

private:
    TextVNState *state(fcitx::InputContext *ic);
    void endWord(TextVNState *st, const fcitx::InputContextEvent &event);
    /* Menu đổi chế độ — qua session như phím chuyển. */
    void toggleMode(TextVNState *st);
    void setVietnamese(TextVNState *st, bool on, bool persist);
    void syncState(TextVNState *st);
    /* Vong 13 (BUG-03): poll IPC + tieu thu broadcast toan cuc "*" cua tray. */
    void consumeGlobalIpc();
    /* Trợ lý ngữ pháp (AS-060 / P4-6) */
    void syncAssistState(TextVNState *st);
    void consumeAssistIpc();
    void clearAssistUI(TextVNState *st);
    /* P12: Bảng chọn Emoji nhẹ (Fcitx5 CommonCandidateList + AuxUp) */
    void renderEmojiUI(TextVNState *st);
    void hideEmojiUI(TextVNState *st);
    /* R2-134: chữ mờ của session ("⇥ phần mềm") ở dòng phụ của bảng Fcitx5. */
    void hidePreview(TextVNState *st);
    void updateModeAction(fcitx::InputContext *ic);
    /* Nhánh riêng adapter: Bảng Emoji + chuyển mã vùng bôi đen. */
    bool adapterHotkeyKey(TextVNState *st, const fcitx::Key &key);
    /* SF-15b: session điều khiển (lc_drive). */
    bool driveEnsure(TextVNState *st);
    void driveFocus(TextVNState *st);
    void driveSyncVi(TextVNState *st);
    void driveSyncAssist(TextVNState *st);
    void driveSyncSurrounding(TextVNState *st);
    void driveMode(TextVNState *st, bool on);
    void driveAssistAction(TextVNState *st, uint32_t action, uint32_t index);
    void driveEndComposition(TextVNState *st);
    bool driveKey(TextVNState *st, const fcitx::Key &key, fcitx::KeyStates rawStates, bool isRelease);
    /* E246: xử lý một phím ngay / giữ thứ tự với phím module GTK gửi lại. */
    bool processKeyNow(TextVNState *st, const fcitx::Key &key, fcitx::KeyStates rawStates, bool isRelease);
    bool gateOpensWord(TextVNState *st, const fcitx::Key &key);
    void gateArm(TextVNState *st);
    void gateFire(TextVNState *st);
    void gateDrain(TextVNState *st, bool all);
    static void driveOpPreedit(void *ctx, const char *utf8, size_t len, uint32_t cursorUtf16);
    static void driveOpRetract(void *ctx);
    static void driveOpCommit(void *ctx, const char *utf8, size_t len);
    static void driveOpDelete(void *ctx, uint32_t chars);
    static void driveOpGhost(void *ctx, const char *utf8, size_t len, int afterKeyup);
    static void driveOpAssistShow(void *ctx, const char *items, size_t len, uint32_t count);
    static void driveOpAssistHide(void *ctx);
    /* EMOJI-6c: bảng emoji inline (gõ ':') qua AuxDown — chỉ hiển thị, không tương tác. */
    static void driveOpEmojiInlineShow(void *ctx, const char *items, size_t len, uint32_t sel);
    static void driveOpEmojiInlineHide(void *ctx);
    static void driveOpEmojiOpenBrowser(void *ctx); /* EMOJI-6f: dòng mở bảng đầy đủ ⇒ textvn-settings --emoji */
    static void driveOpMathSmartPaste(void *ctx);   /* MATH-4: Ctrl+Alt+V Smart Formula Paste */
    static void driveOpTimerStart(void *ctx, uint32_t id, uint32_t ms);
    static void driveOpTimerCancel(void *ctx, uint32_t id);
    static void driveOpMode(void *ctx, int viOn);
    static void driveOpCaretLeft(void *ctx, uint32_t n);

    fcitx::Instance *instance_;
    lc_ipc_client *ipc_ = nullptr;
    /* VN/EN chung cho mọi input context, lưu ở state.json (như tray Windows). */
    bool viEnabled_ = true;
    /* C4 (audit): trang thai base tu state.json/broadcast "*" - override
     * per-app chi ap dung khi con hien hieu, mat override thi ve base. */
    bool baseViEnabled_ = true;
    /* Vong 13: seq broadcast "*" da tieu thu (event-based, khong sticky). */
    uint32_t globalSeqSeen_ = 0;
    lc_config_state stateWatch_{};
    /* Trợ lý ngữ pháp (AS-060 / P4-6) */
    bool assistEnabled_ = false;
    bool baseAssistEnabled_ = false;
    uint32_t assistSeqSeen_ = 0;
    lc_config_state assistStateWatch_{};
    bool assistUiShowing_ = false;
    bool previewShowing_ = false;
    bool emojiInlineShowing_ = false;
    fcitx::FactoryFor<TextVNState> factory_;
    std::unique_ptr<fcitx::SimpleAction> modeAction_;
    std::unique_ptr<fcitx::SimpleAction> settingsAction_;
    std::unique_ptr<fcitx::SimpleAction> diagAction_;
    std::unique_ptr<fcitx::SimpleAction> emojiAction_; // EMOJI-6e
};

class TextVNEngineFactory : public fcitx::AddonFactory {
public:
    fcitx::AddonInstance *create(fcitx::AddonManager *manager) override;
};

/* Tiện ích thuần (test được không cần Fcitx5 chạy). */
void mapFcitxKey(const fcitx::Key &key, uint32_t *vk, uint32_t *ch);
uint32_t fcitxMods(fcitx::KeyStates states);
lc_modifier fcitxModifierKind(fcitx::KeySym sym);
std::string utf32ToUtf8(const uint32_t *text, size_t len);

/* ---- Xoá surrounding text — đúng quy ước API Fcitx5 ----
 *
 * `fcitx::InputContext::deleteSurroundingText` có 2 tham số:
 *   (offset, size) — offset = vị trí BẮT ĐẦU xoá (lệch so với caret; ÂM = TRƯỚC
 *   caret), size = **SỐ KÝ TỰ CẦN XOÁ** (không phải "số ký tự sau caret").
 *   ⇒ `size == 0` ⇒ xoá **0 ký tự** ⇒ đuôi câu cũ còn nguyên ⇒ commit bản sửa
 *   ⇒ **nhân đôi câu**.
 *
 * Mọi lời gọi trong adapter này PHẢI đi qua `deleteBeforeCaret()` (đã có test
 * hồi quy: tests/test_delete_surrounding.cpp). Chi tiết + trích dẫn header
 * fcitx5 trong engine.cpp. */
void deleteBeforeCaret(fcitx::InputContext *ic, uint32_t n);

/* OP-007 · R2-139: xoá đúng vùng selection (chord Ctrl+Shift+F9) — selection
 * có thể nằm CẢ HAI phía caret (offset ∈ {0, −n}); gate test
 * `test_fcitx5_delete_surrounding` allowlist đúng 2 dạng gọi này. */
void deleteSelectionRange(fcitx::InputContext *ic, int offset, unsigned int nchars);

/* Mode 1: áp dụng ứng viên đã chọn — xoá đúng số ký tự cũ rồi gõ bản sửa.
 * Trả false ⇒ KHÔNG xác minh được (client không hỗ trợ surrounding text, hoặc
 * vùng trước caret không phải đuôi câu engine biết) ⇒ caller không làm gì cả
 * (fail-safe, R-2/D12). */
bool applyAssistCandidate(fcitx::InputContext *ic, uint32_t deleteGlyphs,
                           const std::string &originalTail,
                           const std::string &replacement);

} // namespace textvn

#endif // TEXTVN_FCITX5_ENGINE_H
