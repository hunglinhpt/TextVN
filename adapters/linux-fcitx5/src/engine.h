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
    ime_instance *inst = nullptr;
    lc_comp comp{};
    lc_config_state config{};
    lc_modifier_toggle toggle{};
    lc_session_shadow shadow{}; /* SF-2: TEXTVN_SESSION_SHADOW=1 (CI/dev) */
    lc_engine_shadow eshadow{}; /* SF-SO 2c: session CÓ engine song song (cùng env) */
    lc_esh_route eshRoute = LC_ESH_FEED; /* phím hiện tại tới session hay nhánh riêng adapter */
    int eshEaten = -1; /* quyết định compose của phím (-1 = dùng giá trị trả về) */
    int ctxEnabled = 1; /* ime_context_v1.enabled đã đẩy vào engine */
    bool ctxTerminal = false; /* field_role terminal đã đẩy vào engine */
    int terminalApp = -1;     /* -1 = chưa tra ic->program() (không đổi trong đời input context) */
    /* SF-10 mục 5 (E108): `assist.per_app` cho ic->program() — -1 = chưa tra; tra lại khi config đổi
     * (`assistAppMtime` khác `config.mtime_ns`). */
    int assistAppDisabled = -1;
    long long assistAppMtime = -1;
    /* R2-155: timer "dừng gõ 1 s" của danh sách gợi ý. Sống cùng input context: huỷ state là
     * huỷ timer — callback không bao giờ chạm một `st` đã chết. */
    std::unique_ptr<fcitx::EventSourceTime> assistIdle;
    bool assistAutofixed = false; /* vừa tự sửa câu — không hẹn timer chồng lên */
    /* R-4 (AS-050): hoàn tác 1 bước sau tự sửa cả câu (Ctrl+Z trong 5 s).
     * `assistUndoReplacement` = text ĐÃ gõ lại — dùng để xác minh vùng sắp
     * xoá trước khi hoàn tác (fail-safe: không xác minh được ⇒ không xoá). */
    bool assistUndoValid = false;
    std::string assistUndoOriginalTail; /* UTF-8 */
    std::string assistUndoReplacement;  /* UTF-8 */
    uint32_t assistUndoReplacementGlyphs = 0;
    uint64_t assistUndoTimestampMs = 0;
    /* P12: Bộ chọn Emoji nhẹ qua Fcitx5 CommonCandidateList (X11 + Wayland) */
    lc_emoji_picker emoji{};
    /* R2-165: chỉnh sửa document của phím đang xử lý (tối đa 1 xoá + 1 commit). */
    lc_edit_batch edits{};
    /* R2-167: preedit chỉ được xoá SAU commit đã gom (commit trước, xoá preedit sau). */
    bool clearPreeditAfterCommit = false;
    /* R2-171: thời điểm (steady_clock, µs) nhấn Enter gần nhất; 0 = không có. */
    int64_t enterAtUs = 0;
    /* SF-15b: session điều khiển (TEXTVN_SESSION_DRIVE=1) — `drive.session` NULL = mã cũ. */
    lc_drive drive{};
    lc_drive_ops driveOps{};
    bool driveTried = false;
    void *driveEngine = nullptr; /* TextVNEngine* cho callback lc_drive */
    std::unique_ptr<fcitx::EventSourceTime> driveTimer[TEXTVN_FCITX5_DRIVE_TIMERS];
    std::unique_ptr<fcitx::EventSourceTime> driveRetired; /* nguồn timer vừa chạy xong */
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
    void finishWord(TextVNState *st);
    void endWord(TextVNState *st, const fcitx::InputContextEvent &event);
    void commitText(TextVNState *st, const uint32_t *text, size_t len);
    void showPreedit(TextVNState *st, const uint32_t *text, size_t len);
    void toggleVietnamese(TextVNState *st);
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
    /* R2-134: bản xem trước dự đoán ("⇥ phần mềm") ở dòng phụ của bảng Fcitx5. */
    void updatePreview(TextVNState *st);
    void hidePreview(TextVNState *st);
    /* R2-131: bước "sửa hết" của phím tắt trợ lý (Ctrl+Space). */
    bool hotkeyFixSentence(TextVNState *st);
    /* E115: `committed` = text vừa commit trong phím này (surrounding là cache TRƯỚC phím). */
    bool checkAndApplyAssist(TextVNState *st, uint32_t triggerChar, bool isSentenceTrigger, bool planEaten,
                             bool allowDisplay, const std::string &committed = std::string());
    /* R2-155: dừng gõ đủ LC_ASSIST_IDLE_MS thì mới kiểm tra câu và hiện danh sách. */
    void assistIdleCancel(TextVNState *st);
    void assistIdleArm(TextVNState *st);
    /* R-4: Ctrl+Z hoàn tác tự sửa cả câu (1 bước, 5 s). */
    bool applyAssistUndo(TextVNState *st);
    void updateModeAction(fcitx::InputContext *ic);
    /* `key` = phím đã chuẩn hoá (chữ hoa theo Shift/Caps Lock); `rawStates` = trạng thái
     * gốc — Key::normalize() của Fcitx5 bỏ bit CapsLock nên phải lấy từ rawKey(). */
    bool handleKey(TextVNState *st, const fcitx::Key &key, fcitx::KeyStates rawStates,
                   bool isRelease);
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
    static void driveOpPreedit(void *ctx, const char *utf8, size_t len, uint32_t cursorUtf16);
    static void driveOpRetract(void *ctx);
    static void driveOpCommit(void *ctx, const char *utf8, size_t len);
    static void driveOpDelete(void *ctx, uint32_t chars);
    static void driveOpGhost(void *ctx, const char *utf8, size_t len, int afterKeyup);
    static void driveOpAssistShow(void *ctx, const char *items, size_t len, uint32_t count);
    static void driveOpAssistHide(void *ctx);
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
    fcitx::FactoryFor<TextVNState> factory_;
    std::unique_ptr<fcitx::SimpleAction> modeAction_;
    std::unique_ptr<fcitx::SimpleAction> settingsAction_;
    std::unique_ptr<fcitx::SimpleAction> diagAction_;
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
