/* engine.cpp — Engine Fcitx5 của TextVN
 * SPDX-License-Identifier: GPL-3.0-or-later
 *
 * Cùng mô hình với IBus (lc_compose.h): cả từ trong preedit, commit ở ranh giới.
 * Mọi đường lỗi fail-open: không bao giờ ném exception ra khỏi callback của Fcitx5.
 */

#include "engine.h"

#include "lc_assist_text.h"
#include "surrounding_match.h"

#include <fcitx-utils/capabilityflags.h>
#include <fcitx-utils/event.h>
#include <fcitx-utils/keysym.h>
#include <fcitx-utils/misc.h>
#include <fcitx-utils/utf8.h>
#include <fcitx/candidatelist.h>
#include <fcitx/inputcontext.h>
#include <fcitx/inputcontextmanager.h>
#include <fcitx/inputpanel.h>
#include <fcitx/statusarea.h>
#include <fcitx/text.h>
#include <fcitx/userinterface.h>
#include <fcitx/userinterfacemanager.h>
#include <fcitx/instance.h>

#include <dlfcn.h>

#include <chrono>
#include <cstring>
#include <string>

namespace textvn {

/* SF-15b: đồng hồ ms của session (định nghĩa ở khối "session điều khiển Fcitx5"). */
static uint64_t driveNowMs();

/* ---- Tiện ích thuần ---- */

/* Số mili giây từ epoch steady (đo hạn 5 s của undo — R-4). */
static uint64_t nowMs() {
    using namespace std::chrono;
    return static_cast<uint64_t>(
        duration_cast<milliseconds>(steady_clock::now().time_since_epoch()).count());
}

/* R-2 (fail-safe): so **text trước caret** trong document với đuôi câu mà
 * engine biết — logic + trích dẫn upstream nằm trong `surrounding_match.cpp`
 * (module riêng: chỉ có MỘT chỗ biết quy ước offset của Fcitx5, và test được
 * không cần engine chạy thật).
 *
 * Tóm tắt: `SurroundingText::cursor()` của Fcitx5 là offset theo **KÝ TỰ
 * Unicode** (KHÔNG phải byte) — xem surrounding_match.cpp. Trước đây adapter
 * cắt `std::string` (đơn vị BYTE) bằng cursor ⇒ cắt lệch chỗ với tiếng Việt
 * ⇒ precondition luôn lệch ⇒ Mode 1 / Mode 2 / undo không bao giờ chạy.
 *
 * `expected` là Unicode (buffer của core, `ime_assist_sentence_tail` trả UTF-8);
 * surrounding text của client cũng là UTF-8 ⇒ so khớp được. Với bảng mã legacy
 * (VNI/TCVN3) số **glyph** ≠ số **ký tự Unicode** ⇒ xem `delete_glyphs` ở
 * `checkAndApplyAssist` (rủi ro riêng, không thuộc hàm này). */

std::string utf32ToUtf8(const uint32_t *text, size_t len) {
    std::string out;
    for (size_t i = 0; i < len; ++i) {
        out += fcitx::utf8::UCS4ToUTF8(text[i]);
    }
    return out;
}

/* ---- Xoá surrounding text — đúng quy ước API Fcitx5 ----
 *
 * Header fcitx5 `src/lib/fcitx/inputcontext.h`:
 *
 *     /// Ask client to delete a range of surrounding text.
 *     void deleteSurroundingText (int offset, unsigned int size);
 *     ...
 *     /// Send the delete Surrounding Text request to client.
 *     ///
 *     /// @param offset offset of deletion start, in UCS4 char.
 *     /// @param size length of the deletion in UCS4 char.
 *
 * ⇒ `offset` = vị trí BẮT ĐẦU xoá, lệch so với caret (ÂM = TRƯỚC caret);
 *   `size`   = **SỐ KÝ TỰ CẦN XOÁ** (đơn vị: ký tự Unicode).
 *
 * Chuỗi hiện thực (fcitx5 → fcitx5-gtk → GTK3) — cả 3 tầng cùng quy ước:
 *   fcitx5 (dbusfrontend): signal `DeleteSurroundingText` (i offset, u size).
 *   fcitx5-gtk: `delete-surrounding-text` (offset_from_cursor, nchars).
 *   GTK3 `GtkIMContext::delete-surrounding`:
 *     "@offset:  the character offset from the cursor position of the text
 *               to be deleted. A negative value indicates a position before
 *               the cursor.
 *      @n_chars: the number of characters to be deleted"
 *
 * ⇒ `size == 0` ⇒ **XOÁ 0 KÝ TỰ** (KHÔNG phải "xoá tới đầu/cuối") ⇒ đuôi câu
 * cũ vẫn còn trong document ⇒ `commitString(replacement)` ⇒ **NHÂN ĐÔI CÂU**.
 * (Đây chính là lỗi đã lọt qua CI: trước đây adapter gọi `(-n, 0)`.)
 *
 * Vì vậy: MỌI lời gọi xoá trong adapter này PHẢI đi qua hàm này, và tham số
 * thứ 2 LUÔN bằng số ký tự cần xoá (không phải 0). Test hồi quy:
 * tests/test_delete_surrounding.cpp (fake client đếm số ký tự bị xoá). */
void deleteBeforeCaret(fcitx::InputContext *ic, uint32_t n) {
    if (!ic || n == 0) return;
    ic->deleteSurroundingText(-static_cast<int>(n), n);
}

/* OP-007 · R2-139: xoá ĐÚNG vùng selection (chord Ctrl+Shift+F9) — khác
 * `deleteBeforeCaret` ở chỗ selection có thể nằm ở CẢ HAI phía caret:
 * `offset = del_offset ∈ {0, −char_len}` (caret luôn là MỘT đầu selection —
 * invariant được chứng minh trong `lc_selection_slice`, test C
 * `test_transcode_selection_slice`), `nchars = char_len ≥ 1` nên quy ước
 * "size == 0 ⇒ nhân đôi câu" không thể xảy ra. Gate
 * `test_fcitx5_delete_surrounding` allowlist đúng 2 dạng gọi này. */
void deleteSelectionRange(fcitx::InputContext *ic, int offset, unsigned int nchars) {
    if (!ic || nchars == 0) return;
    ic->deleteSurroundingText(offset, nchars);
}

/* ---- R2-165: mỗi phím gửi tối đa 1 xoá + 1 commit (lc_edit_batch.h, dùng chung IBus) ----
 *
 * text-input-v3 (KWin/mutter/wlroots) chỉ áp trạng thái CUỐI mỗi `done`; fcitx5 qua
 * input-method-v1/v2 gửi lệnh xoá + commit sang compositor — một phím mà gửi
 * commit(từ) + commit(trigger) + xoá + commit(bản sửa) thì compositor gộp có thể đè mất chữ
 * (ngosen#1019/#1016). Trong `keyEvent` mọi xoá-trước-caret/commit gom lại, cuối phím gửi
 * đúng MỘT `deleteBeforeCaret` + MỘT `commitString`. Ngoài phím gửi thẳng như cũ. */
static void sendEditsNow(TextVNState *st, uint32_t del, const char *text, size_t len) {
    if (!st || !st->ic) return;
    lc_engine_shadow_legacy_sent(&st->eshadow, del, text, len); /* SF-SO 2c */
    deleteBeforeCaret(st->ic, del);
    if (len > 0) st->ic->commitString(std::string(text, len));
}

/* Xoá preedit của client (hoặc panel khi client không vẽ được preedit). */
static void clearPreeditNow(TextVNState *st) {
    if (!st || !st->ic) return;
    auto &panel = st->ic->inputPanel();
    if (st->ic->capabilityFlags().test(fcitx::CapabilityFlag::Preedit)) {
        panel.setClientPreedit(fcitx::Text());
    } else {
        panel.setPreedit(fcitx::Text());
    }
    st->ic->updatePreedit();
    st->ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
}

/* R2-167 (ibus-bamboo#574/#589, PR#581; fcitx5-unikey cùng thứ tự): commit TRƯỚC rồi mới
 * xoá preedit — xoá trước ⇒ Chrome/Electron huỷ composition rồi chèn riêng ⇒ editor React
 * (Messenger, Instagram) lặp lại từ cuối sau Enter. */
static void settlePreeditAfterCommit(TextVNState *st) {
    if (!st || !st->clearPreeditAfterCommit) return;
    st->clearPreeditAfterCommit = false;
    clearPreeditNow(st);
}

static void flushEdits(TextVNState *st) {
    if (!st) return;
    uint32_t del = 0;
    const char *text = nullptr;
    size_t len = 0;
    if (lc_edit_batch_take(&st->edits, &del, &text, &len)) sendEditsNow(st, del, text, len);
    settlePreeditAfterCommit(st);
}

static void editsBegin(TextVNState *st) {
    if (st) lc_edit_batch_begin(&st->edits);
}

static void editsEnd(TextVNState *st) {
    if (!st) return;
    uint32_t del = 0;
    const char *text = nullptr;
    size_t len = 0;
    if (lc_edit_batch_end(&st->edits, &del, &text, &len)) sendEditsNow(st, del, text, len);
    if (!lc_edit_batch_active(&st->edits)) settlePreeditAfterCommit(st);
}

static void sendDeleteBefore(TextVNState *st, uint32_t n) {
    if (!st || !st->ic || n == 0) return;
    if (lc_edit_batch_active(&st->edits)) {
        lc_edit_batch_delete(&st->edits, n);
        return;
    }
    lc_engine_shadow_legacy_sent(&st->eshadow, n, nullptr, 0); /* SF-SO 2c */
    deleteBeforeCaret(st->ic, n);
}

static void sendCommit(TextVNState *st, const std::string &s) {
    if (!st || !st->ic || s.empty()) return;
    if (lc_edit_batch_commit(&st->edits, s.data(), s.size())) return;
    flushEdits(st); /* ngoài phím hoặc hết chỗ: giữ thứ tự */
    lc_engine_shadow_legacy_sent(&st->eshadow, 0, s.data(), s.size()); /* SF-SO 2c */
    st->ic->commitString(s);
}

/* Mode 1 (chọn ứng viên trong candidate list): xoá đúng số ký tự cũ rồi gõ
 * bản sửa.
 *
 * Fail-safe (R-2/D12): chỉ xoá khi
 *   1) client hỗ trợ surrounding text và surrounding text hợp lệ, và
 *   2) vùng trước caret **đúng** là đuôi câu engine biết (caret ở chỗ khác
 *      ⇒ không xoá nhầm vùng text khác).
 * Không xác minh được ⇒ trả false ⇒ caller KHÔNG làm gì cả.
 *
 * Chỉ xoá **trước** caret: phần sau caret không thuộc phạm vi sửa (xoá cả 2
 * phía ⇒ mất dữ liệu người dùng) ⇒ `deleteBeforeCaret` (offset âm). */
bool applyAssistCandidate(fcitx::InputContext *ic, uint32_t deleteGlyphs,
                           const std::string &originalTail,
                           const std::string &replacement) {
    if (!ic) return false;
    if (deleteGlyphs > 0) {
        if (!ic->capabilityFlags().test(fcitx::CapabilityFlag::SurroundingText) ||
            !ic->surroundingText().isValid()) {
            return false;
        }
        if (!originalTail.empty() && !textBeforeCaretMatches(ic, originalTail)) {
            return false;
        }
        deleteBeforeCaret(ic, deleteGlyphs);
    }
    if (!replacement.empty()) {
        ic->commitString(replacement);
    }
    return true;
}

/* ---- OP-007 (P5 §7.4) · R2-139: Ctrl+Shift+F9 chuyển mã vùng bôi đen ----
 *
 * Selection = đoạn giữa anchor và cursor của surrounding text (CẢ HAI đếm
 * theo KÝ TỰ Unicode — surrounding_match.cpp §"QUY ƯỚC OFFSET"); anchor ==
 * cursor khi không có selection. Trần 64 000 ký tự —
 * `selection_check::MAX_TRANSCODE_CHARS` của Windows.
 *
 * Không selection / trần vượt / UTF-8 lỗi ⇒ KHÔNG làm gì và KHÔNG nuốt phím
 * (fail-open: F9 tới app — khác Windows 1 nhí vì API Fcitx5 đồng bộ, không có
 * RequestEditSession async để nuốt). Đã đọc được selection mà engine không
 * đổi gì ⇒ không ghi document nhưng VẪN nuốt (khớp "đã xử lý đường convert").
 *
 * Recheck chống TOCTOU (đọc lại trước xoá): surrounding là truy vấn DBus
 * TRỰC TIẾP nên 2 lần gọi có thể lệch nhau — lệch ⇒ KHÔNG ghi document
 * (fail-safe R-2), hủy phím (như Windows khi session gặp sự cố). */
static constexpr uint32_t kMaxTranscodeChars = 64000;

static bool isTerminalState(TextVNState *st) {
    if (!st || !st->ic) return false;
    if (st->terminalApp < 0 && !st->ic->program().empty()) {
        st->terminalApp = lc_is_terminal_app(st->ic->program().c_str()) ? 1 : 0;
    }
    return st->terminalApp == 1 ||
           st->ic->capabilityFlags().test(fcitx::CapabilityFlag::Terminal);
}

/* SF-10 mục 5 (E108): app bị tắt Trợ lý riêng (`assist.per_app`) — luật chung
 * `ime_assist_app_disabled` (Windows/macOS cùng luật). IBus không có app id tin được ⇒ chỉ Fcitx5. */
static bool assistAppDisabled(TextVNState *st) {
    if (!st || !st->ic || st->ic->program().empty()) return false;
    if (st->assistAppDisabled < 0 || st->assistAppMtime != st->config.mtime_ns) {
        st->assistAppDisabled =
            lc_config_read_assist_app_disabled(nullptr, st->ic->program().c_str());
        st->assistAppMtime = st->config.mtime_ns;
    }
    return st->assistAppDisabled == 1;
}

static bool performSelectionConvert(TextVNState *st) {
    if (!st || !st->ic || !st->inst) return false;
    if (!st->ic->capabilityFlags().test(fcitx::CapabilityFlag::SurroundingText)) return false;
    /* S3 + E64: ô mật khẩu / terminal — không đọc/sửa surrounding text. */
    if (st->ic->capabilityFlags().testAny(fcitx::CapabilityFlag::PasswordOrSensitive) ||
        isTerminalState(st)) {
        return false;
    }
    /* Chụp MỘT lần surrounding: text/anchor/cursor phải cùng chụp. */
    const fcitx::SurroundingText &surrounding = st->ic->surroundingText();
    if (!surrounding.isValid()) return false;
    const unsigned anchor = surrounding.anchor();
    const unsigned cursor = surrounding.cursor();
    const std::string text = surrounding.text();
    lc_selection_info info{};
    if (!lc_selection_slice(text.c_str(), cursor, anchor, kMaxTranscodeChars, &info)) {
        return false; /* không selection / trần / UTF-8 lỗi */
    }
    const std::string sel = text.substr(info.start_byte, info.byte_len);

    /* FFI ime_convert_selection: UTF-8 vào/ra; cap 2× đầu vào + 32 (khớp
     * CoreBridge Swift — đầu ra không dài hơn đáng kể); 0 = không đổi / không fit. */
    std::string out(info.byte_len * 2 + 32, '\0');
    const int n = ime_convert_selection(st->inst, sel.data(), sel.size(), out.data(), out.size());
    if (n <= 0 || static_cast<size_t>(n) >= out.size()) {
        return true; /* không đổi gì — nuốt phím nhưng không ghi document */
    }
    out.resize(static_cast<size_t>(n));
    if (out == sel) return true; /* không đổi gì */

    /* Recheck chống TOCTOU: lệch ⇒ KHÔNG ghi document (R-2). */
    const fcitx::SurroundingText &recheck = st->ic->surroundingText();
    if (!recheck.isValid() || recheck.text() != text || recheck.anchor() != anchor ||
        recheck.cursor() != cursor) {
        return true;
    }
    flushEdits(st); /* R2-165: vùng bôi đen có thể nằm SAU caret — không gom được */
    deleteSelectionRange(st->ic, static_cast<int>(info.del_offset),
                         static_cast<unsigned int>(info.char_len));
    st->ic->commitString(out);
    /* Document đã đổi: buffer câu engine stale + undo trợ lý không còn đúng
     * (Windows: reset_engine + clear_assist_undo). */
    ime_reset(st->inst);
    st->assistUndoValid = false;
    return true;
}

void mapFcitxKey(const fcitx::Key &key, uint32_t *vk, uint32_t *ch) {
    /* SF-12 (G22): luật phím đặc biệt + VK một nguồn (`textvn_session::xkb` qua C ABI);
     * Fcitx5 chỉ góp bảng Unicode của nó (keySymToUnicode: 0 cho mũi tên, F-key, Delete…). */
    const fcitx::KeySym sym = key.sym();
    if (ime_keysym_to_vk_ch(static_cast<uint32_t>(sym), fcitx::Key::keySymToUnicode(sym), vk, ch) !=
        IME_OK) {
        *vk = 0;
        *ch = 0;
    }
}

uint32_t fcitxMods(fcitx::KeyStates states) {
    uint32_t mods = 0;
    if (states.test(fcitx::KeyState::Shift)) mods |= IME_MOD_SHIFT;
    if (states.test(fcitx::KeyState::Ctrl)) mods |= IME_MOD_CTRL;
    if (states.test(fcitx::KeyState::Alt)) mods |= IME_MOD_ALT;
    if (states.test(fcitx::KeyState::Super) || states.test(fcitx::KeyState::Super2) ||
        states.test(fcitx::KeyState::Hyper) || states.test(fcitx::KeyState::Hyper2)) {
        mods |= IME_MOD_SUPER;
    }
    if (states.test(fcitx::KeyState::Meta)) mods |= IME_MOD_META;
    if (states.test(fcitx::KeyState::CapsLock)) mods |= IME_MOD_CAPS;
    return mods;
}

lc_modifier fcitxModifierKind(fcitx::KeySym sym) {
    switch (sym) {
    case FcitxKey_Control_L:
    case FcitxKey_Control_R:
        return LC_MOD_KEY_CTRL;
    case FcitxKey_Shift_L:
    case FcitxKey_Shift_R:
        return LC_MOD_KEY_SHIFT;
    case FcitxKey_Alt_L:
    case FcitxKey_Alt_R:
    case FcitxKey_Meta_L:
    case FcitxKey_Meta_R:
    case FcitxKey_Super_L:
    case FcitxKey_Super_R:
    case FcitxKey_Hyper_L:
    case FcitxKey_Hyper_R:
    case FcitxKey_Caps_Lock:
    case FcitxKey_Shift_Lock:
    case FcitxKey_Num_Lock:
    case FcitxKey_ISO_Level3_Shift:
    case FcitxKey_ISO_Level5_Shift:
    case FcitxKey_Mode_switch:
        return LC_MOD_KEY_OTHER_MODIFIER;
    default:
        return LC_MOD_NONE;
    }
}

/* ---- Trợ lý ngữ pháp: Candidate word (Mode 1 / AS-060) ---- */
class AssistCandidateWord : public fcitx::CandidateWord {
public:
    AssistCandidateWord(std::string text, std::string comment, std::string replacement,
                        uint32_t deleteGlyphs, std::string originalTail = std::string(),
                        TextVNState *st = nullptr)
        : fcitx::CandidateWord(fcitx::Text(comment.empty() ? text : text + " (" + comment + ")")),
          replacement_(std::move(replacement)),
          deleteGlyphs_(deleteGlyphs),
          originalTail_(std::move(originalTail)),
          st_(st) {}

    void select(fcitx::InputContext *ic) const override {
        if (!ic) return;
        try {
            /* Xoá đúng số ký tự cũ (trước caret) rồi gõ bản sửa. Trả false ⇒
             * không xác minh được ⇒ KHÔNG làm gì cả (fail-safe, R-2/D12). */
            if (!applyAssistCandidate(ic, deleteGlyphs_, originalTail_, replacement_)) {
                return;
            }
            /* G19: note correction to style profile for continuous learning */
            if (st_ && st_->inst && deleteGlyphs_ > 0 && !originalTail_.empty() && !replacement_.empty()) {
                ime_style_note_correction(st_->inst,
                                          reinterpret_cast<const uint8_t *>(originalTail_.data()),
                                          originalTail_.size(),
                                          reinterpret_cast<const uint8_t *>(replacement_.data()),
                                          replacement_.size());
            }
            /* R-4: đã thay document ⇒ buffer câu của engine không còn khớp ⇒
             * reset (như Mode 2) để lần trigger sau không so với câu cũ.
             * Chỉ khi KHÔNG còn từ đang gõ (preedit rỗng) — reset giữa lúc
             * đang compose sẽ lệch preedit với engine. */
            if (st_ && st_->inst && st_->comp.len == 0) {
                ime_reset(st_->inst);
            }
            if (st_) lc_engine_shadow_resync(&st_->eshadow); /* SF-SO 2c */
            ic->inputPanel().reset();
            ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
        } catch (...) {
        }
    }

private:
    std::string replacement_;
    uint32_t deleteGlyphs_ = 0;
    std::string originalTail_;
    TextVNState *st_ = nullptr;
};

/* P12: Candidate word cho Bảng chọn Emoji nhẹ trên Fcitx5 (X11 + Wayland). */
class EmojiCandidateWord : public fcitx::CandidateWord {
public:
    EmojiCandidateWord(std::string glyph, std::string shortcode, TextVNState *st, size_t idx)
        : fcitx::CandidateWord(fcitx::Text(glyph + " :" + shortcode + ":")),
          glyph_(std::move(glyph)),
          st_(st),
          idx_(idx) {}

    void select(fcitx::InputContext *ic) const override {
        if (!ic) return;
        try {
            if (st_) lc_engine_shadow_resync(&st_->eshadow); /* SF-SO 2c: nhánh riêng adapter */
            char chosen[LC_EMOJI_GLYPH_MAX];
            if (st_ && lc_emoji_pick_index(&st_->emoji, st_->inst, idx_, chosen, sizeof(chosen))) {
                ic->inputPanel().reset();
                ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
                ic->commitString(chosen);
                return;
            }
            ic->inputPanel().reset();
            ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
            ic->commitString(glyph_);
        } catch (...) {
        }
    }

private:
    std::string glyph_;
    TextVNState *st_ = nullptr;
    size_t idx_ = 0;
};

/* ---- State per IC ---- */

TextVNState::TextVNState(fcitx::InputContext *ic_) : ic(ic_) {
    lc_session_shadow_init(&shadow);
    lc_engine_shadow_init(&eshadow); /* SF-SO 2c */
    if (ime_instance_new(nullptr, 0, &inst) != IME_OK) {
        inst = nullptr;
    }
    /* Vòng 32 (audit F-A): fresh-install (chưa có config.json) — struct zeroed
     * là OFF, lệch mặc định 3 nền tảng (IBus đặt tường minh trong engine_init).
     * Đặt HIGHLIGHT TRƯỚC sync: file có assist.mode thì sync đè đúng giá trị;
     * thiếu khoá sync cũng trả HIGHLIGHT; không có file thì giữ HIGHLIGHT. */
    config.assist_mode = LC_ASSIST_MODE_HIGHLIGHT;
    lc_config_sync(inst, &config, nullptr);
    if (inst) {
        ime_context_v1 ctx;
        std::memset(&ctx, 0, sizeof(ctx));
        ctx.abi_version = IME_ABI_VERSION;
        ctx.enabled = 1;
        ctx.field_role = IME_FIELD_BODY;
        ctx.caps = IME_CAP_PREEDIT | IME_CAP_SELECTION;
        ctx.hint = -1;
        ime_set_context(inst, &ctx);
    }
}

TextVNState::~TextVNState() {
    assistIdle.reset();
    for (auto &t : driveTimer) t.reset();
    driveRetired.reset();
    lc_drive_free(&drive);
    if (inst) ime_instance_free(inst);
    lc_session_shadow_free(&shadow);
    lc_engine_shadow_free(&eshadow);
}

/* ---- Engine ---- */

/* Thư mục chứa chính libtextvn-fcitx5.so — để tìm textvn-settings của cùng bản cài. */
static std::string selfDir() {
    Dl_info info{};
    if (dladdr(reinterpret_cast<void *>(&selfDir), &info) == 0 || !info.dli_fname) return {};
    std::string path(info.dli_fname);
    const auto slash = path.rfind('/');
    return slash == std::string::npos ? std::string() : path.substr(0, slash);
}

static void launchSettings(const char *extraArg = nullptr) {
    char path[1024];
    const std::string dir = selfDir();
    if (lc_find_settings_binary(path, sizeof(path), dir.empty() ? nullptr : dir.c_str()) == 0) {
        if (extraArg && *extraArg) {
            fcitx::startProcess({path, extraArg});
        } else {
            fcitx::startProcess({path});
        }
    } else {
        lc_log(LC_LOG_WARN, "Fcitx5", "textvn-settings not found");
    }
}

TextVNEngine::TextVNEngine(fcitx::Instance *instance)
    : instance_(instance),
      factory_([](fcitx::InputContext &ic) { return new TextVNState(&ic); }) {
    lc_log_init("fcitx5-textvn");
    ipc_ = lc_ipc_client_new("fcitx5", nullptr);
    viEnabled_ = lc_state_read_enabled(nullptr, 1) != 0;
    assistEnabled_ = lc_state_read_assist_enabled(nullptr, 1) != 0;
    baseAssistEnabled_ = assistEnabled_;
    instance_->inputContextManager().registerProperty("textvnState", &factory_);

    modeAction_ = std::make_unique<fcitx::SimpleAction>();
    modeAction_->connect<fcitx::SimpleAction::Activated>([this](fcitx::InputContext *ic) {
        try {
            if (auto *st = state(ic)) toggleVietnamese(st);
        } catch (...) {
        }
    });
    instance_->userInterfaceManager().registerAction("textvn-mode", modeAction_.get());

    settingsAction_ = std::make_unique<fcitx::SimpleAction>();
    settingsAction_->setShortText("Cài đặt TextVN…");
    settingsAction_->setIcon("preferences-system");
    settingsAction_->connect<fcitx::SimpleAction::Activated>([](fcitx::InputContext *) {
        try {
            launchSettings();
        } catch (...) {
        }
    });
    instance_->userInterfaceManager().registerAction("textvn-settings", settingsAction_.get());

    diagAction_ = std::make_unique<fcitx::SimpleAction>();
    diagAction_->setShortText("Chẩn đoán & xuất log…");
    diagAction_->setIcon("dialog-information");
    diagAction_->connect<fcitx::SimpleAction::Activated>([](fcitx::InputContext *) {
        try {
            launchSettings("--diagnose");
        } catch (...) {
        }
    });
    instance_->userInterfaceManager().registerAction("textvn-diagnose", diagAction_.get());
    updateModeAction(nullptr);
}

TextVNEngine::~TextVNEngine() {
    /* C9 (audit): addon co the bi unload/reloat (fcitx5-remote -r, doi config).
     * Truoc day chi giai phong ipc_/log — con tro action da dang ky van nam
     * trong UserInterfaceManager -> con tro treo khi addon nap lai. Go dang ky
     * TRUOC khi huy unique_ptr. */
    if (instance_) {
        /* unregisterAction() nhan `fcitx::Action*`, KHONG phai ten dang chuoi
         * (xem fcitx::UserInterfaceManager::unregisterAction(Action*)). */
        if (modeAction_) {
            instance_->userInterfaceManager().unregisterAction(modeAction_.get());
        }
        if (settingsAction_) {
            instance_->userInterfaceManager().unregisterAction(settingsAction_.get());
        }
        if (diagAction_) {
            instance_->userInterfaceManager().unregisterAction(diagAction_.get());
        }
    }
    modeAction_.reset();
    settingsAction_.reset();
    diagAction_.reset();
    if (ipc_) lc_ipc_client_free(ipc_);
    lc_log_close();
}

TextVNState *TextVNEngine::state(fcitx::InputContext *ic) {
    return ic ? ic->propertyFor(&factory_) : nullptr;
}

void TextVNEngine::showPreedit(TextVNState *st, const uint32_t *text, size_t len) {
    /* R2-165: preedit MỚI phải tới sau phần commit đã gom (giữ đúng thứ tự). */
    if (len > 0) flushEdits(st);
    if (len == 0) {
        clearPreeditNow(st);
        return;
    }
    auto &panel = st->ic->inputPanel();
    fcitx::Text preedit;
    if (len > 0) {
        const std::string utf8 = utf32ToUtf8(text, len);
        preedit.append(utf8, fcitx::TextFormatFlag::NoFlag);
        preedit.setCursor(static_cast<int>(utf8.size()));
    }
    /* Client không vẽ được preedit → Fcitx5 hiển thị trong panel của nó. */
    if (st->ic->capabilityFlags().test(fcitx::CapabilityFlag::Preedit)) {
        panel.setClientPreedit(preedit);
    } else {
        panel.setPreedit(preedit);
    }
    st->ic->updatePreedit();
    st->ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
}

void TextVNEngine::commitText(TextVNState *st, const uint32_t *text, size_t len) {
    /* R2-167: commit TRƯỚC, xoá preedit SAU. */
    if (len > 0) sendCommit(st, utf32ToUtf8(text, len));
    if (lc_edit_batch_active(&st->edits)) {
        st->clearPreeditAfterCommit = true;
    } else {
        showPreedit(st, nullptr, 0);
    }
}

void TextVNEngine::hideEmojiUI(TextVNState *st) {
    if (!st || !st->emoji.active) return;
    lc_emoji_close(&st->emoji);
    if (st->ic) {
        st->ic->inputPanel().reset();
        st->ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
    }
}

void TextVNEngine::renderEmojiUI(TextVNState *st) {
    if (!st || !st->ic || !st->emoji.active) return;
    try {
        auto &panel = st->ic->inputPanel();
        char aux[256];
        lc_emoji_format_aux(&st->emoji, aux, sizeof(aux));
        panel.setAuxUp(fcitx::Text(aux));

        auto candList = std::make_unique<fcitx::CommonCandidateList>();
        candList->setPageSize(LC_EMOJI_PAGE_SIZE);
        const size_t pageStart = (st->emoji.selected / LC_EMOJI_PAGE_SIZE) * LC_EMOJI_PAGE_SIZE;
        size_t pageEnd = pageStart + LC_EMOJI_PAGE_SIZE;
        if (pageEnd > st->emoji.count) pageEnd = st->emoji.count;
        for (size_t i = pageStart; i < pageEnd; ++i) {
            candList->append(std::make_unique<EmojiCandidateWord>(
                st->emoji.items[i].glyph, st->emoji.items[i].shortcode, st, i));
        }
        if (pageEnd > pageStart) {
            candList->setGlobalCursorIndex(static_cast<int>(st->emoji.selected - pageStart));
            panel.setCandidateList(std::move(candList));
        } else {
            panel.setCandidateList(nullptr);
        }
        st->ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
    } catch (...) {
    }
}

void TextVNEngine::hidePreview(TextVNState *st) {
    if (!previewShowing_) return;
    previewShowing_ = false;
    if (!st || !st->ic || assistUiShowing_) return;
    try {
        st->ic->inputPanel().setAuxDown(fcitx::Text());
        st->ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
    } catch (...) {
    }
}

/* R2-134 (chủ repo: "chữ mờ gợi ý sẵn"): xem trước phần chữ Tab / phím tắt SẼ
 * nối thêm ở dòng phụ của bảng Fcitx5 cạnh con trỏ — không chạm preedit/văn bản. */
void TextVNEngine::updatePreview(TextVNState *st) {
    if (!st || !st->ic || !st->inst) {
        hidePreview(st);
        return;
    }
    /* SF-4: cổng P0-6 §5 do session quyết (`ime_ghost_label`); adapter chỉ đo trạng thái. */
    uint32_t gates = 0;
    if (st->ic->capabilityFlags().testAny(fcitx::CapabilityFlag::PasswordOrSensitive)) {
        gates |= IME_GHOST_SECURE;
    }
    if (isTerminalState(st)) gates |= IME_GHOST_TERMINAL;
    if (assistUiShowing_) gates |= IME_GHOST_ASSIST_VISIBLE;
    if (!(viEnabled_ || st->config.suggest_enabled)) gates |= IME_GHOST_SUGGEST_OFF;
    char ghost[512] = "";
    char label[540];
    if (st->eshadow.shadow) {
        /* SF-10 mục 2: shadow so chữ mờ session với mã cũ (cổng Trợ lý không tính). */
        char pk[512] = "";
        const bool has = (gates & ~static_cast<uint32_t>(IME_GHOST_ASSIST_VISIBLE)) == 0 &&
                         ime_peek_completion(st->inst, pk, sizeof(pk)) > 0;
        lc_engine_shadow_legacy_ghost(&st->eshadow, has ? pk : nullptr, gates);
    }
    /* Cổng chặn ⇒ không tốn một lượt chạy thử engine (session vẫn là nơi quyết ẩn). */
    if ((gates == 0 && ime_peek_completion(st->inst, ghost, sizeof(ghost)) <= 0) ||
        !lc_preview_label_gated(ghost, gates, label, sizeof(label))) {
        hidePreview(st);
        return;
    }
    try {
        st->ic->inputPanel().setAuxDown(fcitx::Text(std::string(label)));
        st->ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
        previewShowing_ = true;
    } catch (...) {
    }
}

/* R2-131 (chủ repo: "Ctrl+Space phải xác định từ lỗi trong câu để sửa hết cùng
 * với text prediction"): câu có lỗi người dùng sửa được ⇒ sửa cả câu (kể cả
 * chính tả), trả true; không thì false (engine dự đoán tiếp như Tab).
 * Precondition D12 kiểm TRƯỚC khi đụng document: từ còn ở preedit chưa nằm
 * trong document ⇒ so surrounding với đuôi câu BỎ phần preedit. */
bool TextVNEngine::hotkeyFixSentence(TextVNState *st) {
    if (!st || !st->ic || !st->inst || !viEnabled_ || isTerminalState(st) ||
        st->ic->capabilityFlags().testAny(fcitx::CapabilityFlag::PasswordOrSensitive) ||
        !lc_assist_is_active(assistEnabled_ ? 1 : 0, st->config.assist_mode) ||
        assistAppDisabled(st)) {
        return false;
    }
    if (!st->ic->capabilityFlags().test(fcitx::CapabilityFlag::SurroundingText) ||
        !st->ic->surroundingText().isValid()) {
        return false;
    }
    ime_assist_result_v1 res;
    std::memset(&res, 0, sizeof(res));
    res.abi_version = IME_ABI_VERSION;
    /* SF-10 mục 2b-1: kiểm + lọc MỘT nguồn (Ctrl+Space = ON_DEMAND: D16, dấu phẩy treo). */
    if (ime_assist_check_instance_ex(st->inst, IME_ACHECK_ON_DEMAND,
                                     lc_assist_auto_capitalize_enabled(&st->config), &res) != IME_OK ||
        res.count == 0) {
        return false;
    }
    char sentence[256 * 4 + 1];
    size_t actualLen = 0;
    if (ime_assist_sentence_tail(st->inst, 256, sentence, sizeof(sentence), &actualLen) != IME_OK ||
        actualLen == 0 || actualLen >= sizeof(sentence)) {
        return false;
    }
    sentence[actualLen] = 0;
    lc_sentence_fix_plan plan;
    if (!lc_plan_sentence_fix_ex(st->inst, sentence, &res, 1, &plan) || plan.delete_glyphs == 0) {
        return false;
    }
    const std::string pending = st->comp.len > 0 ? utf32ToUtf8(st->comp.text, st->comp.len) : std::string();
    char docTail[LC_MAX_SENTENCE_FIX_CHARS];
    if (!lc_strip_suffix(plan.original_tail, pending.c_str(), docTail, sizeof(docTail))) return false;
    if (docTail[0] != 0 && !textBeforeCaretMatches(st->ic, docTail)) return false;

    try {
        if (st->comp.len > 0) {
            commitText(st, st->comp.text, st->comp.len);
            st->comp.len = 0;
        }
        clearAssistUI(st);
        /* R2-165: chốt preedit + xoá + commit gom thành MỘT xoá + MỘT commit. */
        sendDeleteBefore(st, plan.delete_glyphs);
        sendCommit(st, plan.replacement);
    } catch (...) {
        ime_reset(st->inst);
        return true; /* document đã bị chạm — không để engine xử lý tiếp phím này */
    }
    size_t replGlyphs = 0;
    if (ime_assist_glyph_len(st->inst, plan.replacement, std::strlen(plan.replacement), &replGlyphs) ==
            IME_OK &&
        replGlyphs > 0) {
        st->assistUndoValid = true;
        st->assistUndoOriginalTail = plan.original_tail;
        st->assistUndoReplacement = plan.replacement;
        st->assistUndoReplacementGlyphs = static_cast<uint32_t>(replGlyphs);
        st->assistUndoTimestampMs = nowMs();
    }
    char fixed[256 * 4 + LC_MAX_SENTENCE_FIX_CHARS];
    if (lc_fixed_sentence(sentence, plan.original_tail, plan.replacement, fixed, sizeof(fixed))) {
        ime_reset_with_tail(st->inst, fixed, std::strlen(fixed));
    } else {
        ime_reset(st->inst);
    }
    return true;
}

void TextVNEngine::finishWord(TextVNState *st) {
    if (!st) return;
    hidePreview(st);
    clearAssistUI(st);
    /* R-4: chốt từ ⇒ trạng thái hoàn tác cũng hết hiệu lực (caret có thể đã
     * đổi ⇒ không xác minh được vùng cần xoá). */
    st->assistUndoValid = false;
    if (st->comp.len > 0) {
        commitText(st, st->comp.text, st->comp.len);
        st->comp.len = 0;
    }
    if (st->inst) ime_reset(st->inst);
}

void TextVNEngine::updateModeAction(fcitx::InputContext *ic) {
    if (!modeAction_) return;
    modeAction_->setShortText(viEnabled_ ? "Tiếng Việt (bấm để tắt)" : "Tiếng Anh (bấm để bật)");
    modeAction_->setLongText("Bật/tắt tiếng Việt: Ctrl+Shift hoặc Ctrl+Shift+Space");
    modeAction_->setIcon(viEnabled_ ? "textvn_v" : "textvn_e");
    if (ic) modeAction_->update(ic);
}

void TextVNEngine::setVietnamese(TextVNState *st, bool on, bool persist) {
    if (on == viEnabled_) return;
    finishWord(st);
    viEnabled_ = on;
    if (persist) {
        /* R2-107: phím chuyển/menu là công tắc TOÀN CỤC → cập nhật cả base (C4). Lần
         * ghi state.json dưới đây bị lc_state_sync "hấp thụ" nên syncState không bao
         * giờ thấy nó; thiếu dòng này, lần activate kế tiếp gán viEnabled_ = base CŨ —
         * đổi V/E rồi chuyển cửa sổ là bị lật lại. */
        baseViEnabled_ = on;
        lc_state_write_enabled(nullptr, on ? 1 : 0);
        int ignored = on ? 1 : 0;
        lc_state_sync(&stateWatch_, nullptr, &ignored); /* hấp thụ lần ghi của chính mình */
    }
    if (ipc_) lc_ipc_client_toggle_vi_en(ipc_, "*", on ? 1 : 0);
    if (st && st->ic) {
        updateModeAction(st->ic);
        st->ic->updateUserInterface(fcitx::UserInterfaceComponent::StatusArea);
        instance_->showInputMethodInformation(st->ic);
    }
}

/* Vong 13 (BUG-03): tieu thu broadcast toan cuc "*" cua tray — ap dung dung
 * MOT lan moi su kien (so sanh seq, khong sticky de tranh xung dot voi kenh
 * state.json). Poll chi chay tai focus/activate, khong tren duong phim. */
void TextVNEngine::consumeGlobalIpc() {
    if (!ipc_) return;
    lc_ipc_client_poll(ipc_);
    int g = 0;
    uint32_t seq = 0;
    if (lc_ipc_client_get_global_override(ipc_, &g, &seq) && seq != globalSeqSeen_) {
        globalSeqSeen_ = seq;
        baseViEnabled_ = g != 0; /* C4: broadcast "*" = base */
        viEnabled_ = g != 0;
    }
}

void TextVNEngine::toggleVietnamese(TextVNState *st) { setVietnamese(st, !viEnabled_, true); }

/* Bảng cài đặt vừa đổi state.json → theo ngay (một stat mỗi lần gọi). */
void TextVNEngine::syncState(TextVNState *st) {
    int enabled = viEnabled_ ? 1 : 0;
    if (lc_state_sync(&stateWatch_, nullptr, &enabled)) {
        baseViEnabled_ = enabled != 0; /* C4: file = nguon cua base */
        setVietnamese(st, enabled != 0, false);
    }
}

void TextVNEngine::assistIdleCancel(TextVNState *st) {
    if (st) st->assistIdle.reset();
}

/* Chỉ khi không còn preedit mở: áp gợi ý xoá text đã commit bằng surrounding text, còn từ
 * đang gõ dở nằm trong preedit — chốt giữa chừng sẽ cắt đôi từ (Windows có đường riêng). */
void TextVNEngine::assistIdleArm(TextVNState *st) {
    assistIdleCancel(st);
    if (!st || !st->inst || !st->ic || !viEnabled_ || isTerminalState(st) ||
        st->ic->capabilityFlags().testAny(fcitx::CapabilityFlag::PasswordOrSensitive) ||
        !lc_assist_is_active(assistEnabled_ ? 1 : 0, st->config.assist_mode) ||
        assistAppDisabled(st)) {
        return;
    }
    st->assistIdle = instance_->eventLoop().addTimeEvent(
        CLOCK_MONOTONIC, fcitx::now(CLOCK_MONOTONIC) + lc_assist_idle_ms(&st->config) * 1000ULL, 0,
        [this, st](fcitx::EventSourceTime *, uint64_t) {
            try {
                if (viEnabled_ && st->inst && st->comp.len == 0 && !isTerminalState(st) &&
                    !st->ic->capabilityFlags().testAny(fcitx::CapabilityFlag::PasswordOrSensitive)) {
                    if (st->eshadow.shadow) {
                        /* SF-11 (2b-5): shadow so kết quả kiểm câu lúc dừng gõ (IDLE — E112). */
                        ime_assist_result_v1 legacy;
                        std::memset(&legacy, 0, sizeof(legacy));
                        legacy.abi_version = IME_ABI_VERSION;
                        if (ime_assist_check_instance_ex(st->inst, IME_ACHECK_IDLE,
                                                         lc_assist_auto_capitalize_enabled(&st->config),
                                                         &legacy) == IME_OK) {
                            lc_engine_shadow_assist_idle(&st->eshadow, &legacy);
                        }
                    }
                    editsBegin(st); /* R2-165 */
                    st->assistAutofixed = false;
                    (void)checkAndApplyAssist(st, 0, false, false, true);
                    editsEnd(st);
                    if (st->assistAutofixed) lc_engine_shadow_resync(&st->eshadow); /* SF-SO 2c */
                    st->assistAutofixed = false;
                }
            } catch (...) {
            }
            return false; /* một lần */
        });
}

void TextVNEngine::clearAssistUI(TextVNState *st) {
    if (!assistUiShowing_) return;
    assistUiShowing_ = false;
    if (!st || !st->ic) return;
    try {
        st->ic->inputPanel().reset();
        st->ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
    } catch (...) {
    }
}

void TextVNEngine::consumeAssistIpc() {
    if (!ipc_) return;
    int a = 0;
    uint32_t seq = 0;
    if (lc_ipc_client_get_assist_override(ipc_, &a, &seq) && seq != assistSeqSeen_) {
        assistSeqSeen_ = seq;
        baseAssistEnabled_ = (a != 0);
        assistEnabled_ = (a != 0);
    }
}

void TextVNEngine::syncAssistState(TextVNState *) {
    int enabled = assistEnabled_ ? 1 : 0;
    if (lc_state_sync_assist(&assistStateWatch_, nullptr, &enabled)) {
        baseAssistEnabled_ = (enabled != 0);
        assistEnabled_ = (enabled != 0);
    }
}

bool TextVNEngine::checkAndApplyAssist(TextVNState *st, uint32_t triggerChar,
                                      bool isSentenceTrigger, bool planEaten, bool allowDisplay,
                                      const std::string &committed) {
    if (!st || !st->inst || !st->ic || isTerminalState(st) ||
        st->ic->capabilityFlags().testAny(fcitx::CapabilityFlag::PasswordOrSensitive)) {
        return planEaten;
    }
    const bool dbg = lc_assist_debug_enabled() != 0;
    if (!viEnabled_ || !lc_assist_is_active(assistEnabled_ ? 1 : 0, st->config.assist_mode) ||
        assistAppDisabled(st)) {
        if (dbg) {
            lc_log(LC_LOG_INFO, "Fcitx5", "assist skip: vi=%d state=%d mode=%d",
                              viEnabled_ ? 1 : 0, assistEnabled_ ? 1 : 0,
                              st->config.assist_mode);
        }
        clearAssistUI(st);
        return planEaten;
    }

    ime_assist_result_v1 res;
    std::memset(&res, 0, sizeof(res));
    res.abi_version = IME_ABI_VERSION;
    /* SF-10 mục 2b-1: kiểm + lọc MỘT nguồn (`textvn_session::assist`): D16 tự viết hoa, câu < 3 từ
     * (D11) ⇒ im lặng — trước đây IBus/Fcitx5 tự đếm từ và tự lọc L6. */
    /* E112: timer dừng gõ gọi với triggerChar == 0 ⇒ loại IDLE (≥ 3 từ — D11; câu dở ở dấu phẩy không bị
     * báo "dấu phẩy cuối câu" — R2-154), như Windows/macOS và session. */
    if (ime_assist_check_instance_ex(st->inst,
                                     triggerChar == 0 ? IME_ACHECK_IDLE : IME_ACHECK_TRIGGER,
                                     lc_assist_auto_capitalize_enabled(&st->config), &res) != IME_OK ||
        res.count == 0) {
        /* R2-129: câu đã đúng ⇒ ẩn danh sách sống ngay (parity Windows/IBus). */
        if (dbg) lc_log(LC_LOG_INFO, "Fcitx5", "assist: engine im lặng (count=0)");
        clearAssistUI(st);
        return planEaten;
    }

    /* R-5 (P4-0 §4.3): Mode 2 = mode "autocorrect" VÀ auto_fix "safe" VÀ
     * trigger **kết thúc câu** — cùng ngữ nghĩa cho cả 3 OS. */
    const bool isAutoCorrectMode =
        lc_assist_should_auto_fix(st->config.assist_mode, st->config.assist_auto_fix,
                                  isSentenceTrigger ? 1 : 0) != 0;

    /* Buffer đủ cho 256 ký tự Unicode (cap của core) × 4 byte UTF-8 + NUL.
     * Buffer nhỏ hơn ⇒ `ime_assist_sentence_tail` cắt cụt (có thể cắt giữa
     * ký tự UTF-8) ⇒ câu sai ⇒ span lệch ⇒ kế hoạch xoá nhầm (fail-safe: cần
     * buffer đủ). */
    char sentence[256 * 4 + 1];
    size_t actual_len = 0;
    if (ime_assist_sentence_tail(st->inst, 256, sentence, sizeof(sentence), &actual_len) != IME_OK ||
        actual_len == 0 || actual_len >= sizeof(sentence)) {
        return planEaten;
    }
    sentence[actual_len] = '\0';

    if (isAutoCorrectMode) {
        const bool capSurrounding =
            st->ic->capabilityFlags().test(fcitx::CapabilityFlag::SurroundingText);
        const bool validSurrounding = st->ic->surroundingText().isValid();
        const bool surrounding = capSurrounding && validSurrounding;
        if (dbg) {
            /* G8: chỉ cờ, không chữ. */
            lc_log(LC_LOG_INFO, "Fcitx5", "assist autofix: cap_surrounding=%d valid=%d issues=%u",
                   capSurrounding ? 1 : 0, validSurrounding ? 1 : 0, res.count);
        }
        if (surrounding) {
            lc_sentence_fix_plan fixPlan;
            if (lc_plan_sentence_auto_fix(st->inst, sentence, &res, &fixPlan) && fixPlan.fixed_count > 0) {
                /* R-2 (D12) + THỨ TỰ đúng (giống hệt bản IBus đã sửa):
                 *   1) tính đuôi document PHẢI có — nếu ký tự trigger CHƯA nằm
                 *      trong document (adapter sẽ tự commit) thì đuôi document =
                 *      đuôi engine BỎ ký tự trigger (buffer câu của core luôn
                 *      kết thúc bằng ký tự trigger — xem `lc_assist_text.h`);
                 *   2) kiểm precondition **TRƯỚC** khi commit ký tự trigger;
                 *   3) mới commit trigger → xoá đúng số glyph → gõ lại bản sửa.
                 *
                 * Sai thứ tự (commit trigger TRƯỚC rồi mới kiểm) ⇒
                 * (a) điều kiện không khớp ⇒ Mode 2 không bao giờ chạy,
                 * (b) bỏ sửa nhưng đã commit trigger ⇒ app nhận thêm ký tự
                 *     (NHÂN ĐÔI ký tự). */
                char expected[LC_MAX_SENTENCE_FIX_CHARS];
                if (!lc_assist_expected_document_tail(fixPlan.original_tail, triggerChar,
                                                       planEaten ? 1 : 0, expected,
                                                       sizeof(expected))) {
                    return planEaten; /* không xác minh được ⇒ KHÔNG sửa */
                }
                if (!textBeforeCaretMatches(st->ic, expected, committed)) {
                    if (dbg) lc_log(LC_LOG_INFO, "Fcitx5", "assist autofix: D12 mismatch (no fix)");
                    return planEaten; /* lệch ⇒ KHÔNG sửa (fail-safe, D12) */
                }
                /* Precondition đã khớp: commit ký tự trigger (nếu chưa có trong
                 * document) để document khớp buffer câu của engine. Số glyph
                 * xoá (`delete_glyphs`) tính cho CẢ đuôi engine (đã có trigger)
                 * ⇒ xoá sau khi commit trigger là đúng số ký tự. */
                if (!planEaten && triggerChar != 0) {
                    sendCommit(st, utf32ToUtf8(&triggerChar, 1));
                }
                /* Chỉ xoá **trước** caret (sau caret không thuộc phạm vi sửa —
                 * xoá cả 2 phía ⇒ mất dữ liệu người dùng). Số **glyph** do
                 * core tính (`ime_assist_glyph_len` trong
                 * `lc_plan_sentence_auto_fix`) — KHÔNG fallback `chars().count()`
                 * (sai ở VNI/TCVN3 ⇒ xoá lệch vị trí).
                 *
                 * QUY ƯỚC API Fcitx5: tham số 2 là **SỐ KÝ TỰ CẦN XOÁ** (không
                 * phải 0!) — xem `deleteBeforeCaret`. Gọi `(-n, 0)` ⇒ xoá 0 ký tự
                 * ⇒ đuôi câu cũ còn nguyên ⇒ commit bản sửa ⇒ **nhân đôi câu**. */
                if (fixPlan.delete_glyphs > 0) {
                    sendDeleteBefore(st, fixPlan.delete_glyphs);
                }
                /* R2-165: commit(từ) + commit(trigger) + xoá + commit(bản sửa) ⇒ cuối phím
                 * chỉ còn MỘT xoá + MỘT commit (editsEnd). */
                sendCommit(st, fixPlan.replacement);
                /* R-4: sau khi đã thay document, buffer engine phải sạch —
                 * giữ câu cũ ⇒ mỗi trigger lại xoá+commit lại (lặp, nhân bản
                 * history trong app). */
                if (st->inst) ime_reset(st->inst);
                /* R-4: lưu state hoàn tác 1 bước (Ctrl+Z trong 5 s).
                 * Số glyph cần xoá khi hoàn tác là của **replacement** (text đã
                 * gõ lại), không phải của đuôi câu gốc. Không đếm được ⇒ không
                 * lưu state (fail-safe: bỏ undo còn hơn xoá lệch vị trí). */
                size_t replGlyphs = 0;
                if (ime_assist_glyph_len(st->inst, fixPlan.replacement,
                                         strlen(fixPlan.replacement), &replGlyphs) == IME_OK &&
                    replGlyphs > 0) {
                    st->assistUndoValid = true;
                    st->assistUndoOriginalTail = fixPlan.original_tail;
                    st->assistUndoReplacement = fixPlan.replacement;
                    st->assistUndoReplacementGlyphs = static_cast<uint32_t>(replGlyphs);
                    st->assistUndoTimestampMs = nowMs();
                }
                if (ipc_) {
                    lc_ipc_client_send_assist_report(ipc_, &res, fixPlan.fixed_count);
                }
                st->assistAutofixed = true;
                return true; /* Consumed: replacement already contains trigger/fix */
            }
        }
    }

    /* Mode 1: highlight / suggestions (CandidateList & tooltip).
     * R2-129: danh sách SỐNG — hiện/cập nhật ở mọi điểm kiểm tra (ranh giới từ
     * lẫn kết thúc câu), ẩn khi câu sạch; không chiếm phím gõ (handleKey). */
    if (allowDisplay && lc_assist_should_display(st->config.assist_mode, isSentenceTrigger ? 1 : 0)) {
        try {
            auto candList = std::make_unique<fcitx::CommonCandidateList>();
            candList->setLayoutHint(fcitx::CandidateLayoutHint::Vertical);
            size_t added = 0;

            for (uint32_t i = 0; i < res.count && added < 3; ++i) {
                const auto &issue = res.issues[i];
                if (issue.suggest[0] == '\0') continue;

                /* Single issue plan for selection fix */
                ime_assist_result_v1 single;
                std::memset(&single, 0, sizeof(single));
                single.abi_version = IME_ABI_VERSION;
                single.count = 1;
                single.issues[0] = issue;

                lc_sentence_fix_plan singlePlan;
                /* Không lập được kế hoạch sửa ⇒ KHÔNG hiện ứng viên: nếu hiện,
                 * chọn sẽ **chèn** gợi ý vào caret thay vì thay lỗi (sai).
                 * Cùng quy tắc với IBus (`apply_assist_candidate`) và macOS
                 * (`buildCandidates`). */
                /* R2-131: chọn gợi ý = hành động CHỦ ĐỘNG ⇒ gồm cả lỗi chính tả. */
                if (!lc_plan_sentence_fix_ex(st->inst, sentence, &single, 1, &singlePlan)) {
                    continue;
                }
                candList->append(std::make_unique<AssistCandidateWord>(
                    issue.suggest, issue.message, singlePlan.replacement,
                    singlePlan.delete_glyphs, singlePlan.original_tail, st));
                added++;
            }

            if (added > 0) {
                auto &panel = st->ic->inputPanel();
                panel.setAuxDown(fcitx::Text(std::string("Trợ lý TextVN: ") + res.issues[0].message));
                panel.setCandidateList(std::move(candList));
                st->ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
                assistUiShowing_ = true;
                if (ipc_) {
                    lc_ipc_client_send_assist_report(ipc_, &res, 0);
                }
            } else {
                clearAssistUI(st); /* không còn gợi ý áp được ⇒ không để danh sách cũ */
            }
        } catch (...) {
        }
    }

    return planEaten;
}

/* R-4 (AS-050): hoàn tác tự sửa cả câu — 1 bước, hạn 5 s.
 *
 * Fail-safe: trước khi xoá, vùng text trước caret phải **đúng** là text đã
 * gõ lại sau khi sửa (nếu người dùng đã gõ thêm ⇒ không xoá nhầm chữ). */
bool TextVNEngine::applyAssistUndo(TextVNState *st) {
    if (!st || !st->ic || !st->inst || !st->assistUndoValid) return false;
    if (!ime_assist_undo_valid(st->assistUndoTimestampMs, nowMs())) {
        st->assistUndoValid = false; /* hết hạn ⇒ để Ctrl+Z tới app */
        return false;
    }
    if (!textBeforeCaretMatches(st->ic, st->assistUndoReplacement)) {
        return false; /* không xác minh được ⇒ KHÔNG xoá */
    }
    try {
        /* Hoàn tác: xoá đúng số ký tự **đã gõ lại** (trước caret) rồi gõ lại
         * đuôi câu gốc. Cùng quy ước API Fcitx5: tham số 2 = SỐ KÝ TỰ CẦN
         * XOÁ (xem `deleteBeforeCaret`) — KHÔNG phải "số ký tự sau caret" và
         * KHÔNG phải 0 (0 ⇒ xoá 0 ký tự ⇒ hoàn tác không xoá gì ⇒ câu bị nhân
         * đôi khi gõ lại bản sửa). */
        if (st->assistUndoReplacementGlyphs > 0) {
            sendDeleteBefore(st, st->assistUndoReplacementGlyphs);
        }
        sendCommit(st, st->assistUndoOriginalTail);
        st->assistUndoValid = false;
        ime_reset(st->inst);
        return true;
    } catch (...) {
        return false;
    }
}

std::string TextVNEngine::subModeLabelImpl(const fcitx::InputMethodEntry &,
                                           fcitx::InputContext &) {
    return viEnabled_ ? "V" : "E";
}
std::string TextVNEngine::subModeIconImpl(const fcitx::InputMethodEntry &,
                                          fcitx::InputContext &) {
    return viEnabled_ ? "textvn_v" : "textvn_e";
}

void TextVNEngine::activate(const fcitx::InputMethodEntry &, fcitx::InputContextEvent &event) {
    try {
        auto *ic = event.inputContext();
        auto *st = state(ic);
        if (!st) return;
        lc_config_sync(st->inst, &st->config, nullptr);
        syncState(st);
        consumeGlobalIpc();
        syncAssistState(st);
        consumeAssistIpc();
        int appEnabled = 1;
        if (ipc_ && lc_ipc_client_get_app_override(ipc_, &appEnabled)) {
            /* Vòng 32 (audit F-B, R2-28): TOÀN CỤC AND override — khớp Windows
             * `effective_enabled`: override chỉ TẮT riêng được app, không "hồi
             * sinh" app khi toàn cục đang EN (kill-switch là master). */
            viEnabled_ = baseViEnabled_ && (appEnabled != 0);
        } else {
            /* C4 (audit): override da bi clear - ve ve BASE (state.json/broadcast
             * "*"), khong de ke thua che do cua app truoc. */
            viEnabled_ = baseViEnabled_;
        }
        updateModeAction(ic);
        ic->statusArea().addAction(fcitx::StatusGroup::InputMethod, modeAction_.get());
        ic->statusArea().addAction(fcitx::StatusGroup::InputMethod, settingsAction_.get());
        ic->statusArea().addAction(fcitx::StatusGroup::InputMethod, diagAction_.get());
        if (driveEnsure(st)) driveFocus(st); /* SF-15b */
    } catch (...) {
    }
}

/* FOCUS-OUT: client không có CapabilityFlag::ClientUnfocusCommit thì Fcitx5 core đã
 * commit client preedit TRƯỚC khi gọi engine — engine chỉ xóa panel (nếu để nguyên,
 * Reset kế tiếp core commit lần nữa = chữ lặp) và quên từ. Client có cờ đó tự commit.
 * Reset / đổi bộ gõ: core không commit → engine commit (không mất chữ — B2).
 * Cả hai nhánh kiểm chứng bằng tests/e2e_fcitx5.c với fcitx5 thật. */
void TextVNEngine::endWord(TextVNState *st, const fcitx::InputContextEvent &event) {
    if (!st) return;
    clearAssistUI(st);
    hideEmojiUI(st);
    /* R-4: đổi focus ⇒ trạng thái hoàn tác hết hiệu lực. */
    st->assistUndoValid = false;
    if (event.type() == fcitx::EventType::InputContextFocusOut) {
        if (st->comp.len > 0) showPreedit(st, nullptr, 0);
        st->comp.len = 0;
        if (st->inst) ime_reset(st->inst);
    } else {
        finishWord(st);
    }
    lc_modifier_toggle_reset(&st->toggle);
    /* SF-3: reset của toolkit đã báo session ở reset() (R2-171 — KHÔNG xoá mốc Enter); mọi
     * trường hợp khác (mất focus, đổi bộ gõ) là đổi ngữ cảnh. */
    if (event.type() != fcitx::EventType::InputContextReset) lc_session_shadow_reset(&st->shadow);
    /* SF-SO 2c: mất focus ⇒ FOCUS_OUT; reset toolkit ⇒ RESET; còn lại (đổi bộ gõ) chốt + reset. */
    if (event.type() == fcitx::EventType::InputContextFocusOut) {
        lc_engine_shadow_reset(&st->eshadow, 1);
    } else if (event.type() == fcitx::EventType::InputContextReset) {
        lc_engine_shadow_reset(&st->eshadow, 0);
    } else {
        lc_engine_shadow_resync(&st->eshadow);
    }
}

void TextVNEngine::deactivate(const fcitx::InputMethodEntry &, fcitx::InputContextEvent &event) {
    try {
        auto *st = state(event.inputContext());
        assistIdleCancel(st);
        if (st) st->enterAtUs = 0; /* R2-171: đổi focus/bộ gõ ⇒ ngữ cảnh mới */
        if (st && st->drive.session) {
            /* SF-15b: như reset(): mất focus bỏ commit của session; đổi bộ gõ ⇒ session chốt từ. */
            const bool focusOut = event.type() == fcitx::EventType::InputContextFocusOut;
            st->driveDropCommit = focusOut;
            if (focusOut) {
                (void)lc_drive_focus_out(&st->drive, &st->driveOps);
            } else {
                (void)lc_drive_reset(&st->drive, IME_SRESET_APP, driveNowMs(), &st->driveOps);
            }
            st->driveDropCommit = false;
            st->drivePreedit = false;
            for (auto &t : st->driveTimer) t.reset();
            lc_drive_client_surrounding(&st->drive, nullptr, 0);
            st->driveSurrValid = false;
        }
        endWord(st, event);
        if (st && st->drive.session) {
            lc_drive_style_persist(&st->drive); /* G19: hồ sơ học nằm ở engine của session (SF-15c) */
        } else if (st) {
            lc_style_persist(st->inst);
        }
    } catch (...) {
    }
}

/* R2-171: đồng hồ đơn điệu (µs) cho cửa sổ "reset ngay sau Enter". */
static int64_t monotonicUs() {
    return std::chrono::duration_cast<std::chrono::microseconds>(
               std::chrono::steady_clock::now().time_since_epoch())
        .count();
}

/* ---- SF-15b: session điều khiển Fcitx5 (TEXTVN_SESSION_DRIVE=1, lc_drive — G22) ----
 *
 * Như IBus (SF-15 1c): mọi quyết định gõ/commit/xoá/ăn phím/chữ mờ/Trợ lý/timer/chế độ đến từ
 * `textvn-session`; phần dưới chỉ đổi lệnh thành API Fcitx5 và đưa sự kiện vào session. Bảng Emoji và
 * chuyển mã vùng bôi đen vẫn là nhánh riêng của adapter (chốt từ session trước). */

static uint64_t driveNowMs() {
    return static_cast<uint64_t>(monotonicUs() / 1000);
}

/* Caret của session (UTF-16) ⇒ byte UTF-8 trong `s`. */
static int utf16ToByteOffset(const std::string &s, uint32_t cursorUtf16) {
    size_t i = 0;
    uint32_t units = 0;
    while (i < s.size() && units < cursorUtf16) {
        const unsigned char c = static_cast<unsigned char>(s[i]);
        size_t n = c < 0x80 ? 1 : (c >> 5) == 0x6 ? 2 : (c >> 4) == 0xE ? 3 : 4;
        if (i + n > s.size()) break;
        units += n == 4 ? 2 : 1;
        i += n;
    }
    return static_cast<int>(i);
}

/* Bấm chuột vào gợi ý của bảng Trợ lý ⇒ IME_SASSIST_SELECT (session áp bản sửa, D12). */
class DriveAssistCandidate : public fcitx::CandidateWord {
public:
    DriveAssistCandidate(std::string label, std::function<void()> onSelect)
        : fcitx::CandidateWord(fcitx::Text(std::move(label))), onSelect_(std::move(onSelect)) {}
    void select(fcitx::InputContext *) const override {
        try {
            if (onSelect_) onSelect_();
        } catch (...) {
        }
    }

private:
    std::function<void()> onSelect_;
};

void TextVNEngine::driveOpPreedit(void *ctx, const char *utf8, size_t len, uint32_t cursorUtf16) {
    auto *st = static_cast<TextVNState *>(ctx);
    if (!st || !st->ic) return;
    if (len == 0) {
        st->drivePreedit = false;
        /* R2-167: lệnh session luôn đặt commit TRƯỚC ẩn preedit; trong phím, xoá sau khi gửi lô. */
        if (lc_edit_batch_active(&st->edits)) {
            st->clearPreeditAfterCommit = true;
        } else {
            clearPreeditNow(st);
        }
        return;
    }
    flushEdits(st); /* R2-165: preedit mới tới sau phần commit đã gom */
    const std::string text(utf8, len);
    fcitx::Text preedit;
    preedit.append(text, fcitx::TextFormatFlag::NoFlag);
    preedit.setCursor(utf16ToByteOffset(text, cursorUtf16));
    auto &panel = st->ic->inputPanel();
    if (st->ic->capabilityFlags().test(fcitx::CapabilityFlag::Preedit)) {
        panel.setClientPreedit(preedit);
    } else {
        panel.setPreedit(preedit);
    }
    st->drivePreedit = true;
    st->clearPreeditAfterCommit = false;
    st->ic->updatePreedit();
    st->ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
}

void TextVNEngine::driveOpRetract(void *ctx) {
    auto *st = static_cast<TextVNState *>(ctx);
    if (!st) return;
    st->drivePreedit = false;
    clearPreeditNow(st);
}

void TextVNEngine::driveOpCommit(void *ctx, const char *utf8, size_t len) {
    auto *st = static_cast<TextVNState *>(ctx);
    /* Mất focus: core Fcitx5 (hoặc client ClientUnfocusCommit) đã tự chốt preedit — chốt thêm ⇒ lặp chữ. */
    if (!st || st->driveDropCommit || len == 0) return;
    sendCommit(st, std::string(utf8, len));
}

void TextVNEngine::driveOpDelete(void *ctx, uint32_t chars) {
    sendDeleteBefore(static_cast<TextVNState *>(ctx), chars);
}

void TextVNEngine::driveOpGhost(void *ctx, const char *utf8, size_t len, int afterKeyup) {
    (void)afterKeyup; /* dòng phụ của bảng Fcitx5 không vướng thứ tự key-up */
    auto *st = static_cast<TextVNState *>(ctx);
    if (!st || !st->ic) return;
    auto *self = static_cast<TextVNEngine *>(st->driveEngine);
    if (!self) return;
    char ghost[512];
    char label[540];
    if (len == 0 || len >= sizeof(ghost)) {
        self->hidePreview(st);
        return;
    }
    std::memcpy(ghost, utf8, len);
    ghost[len] = '\0';
    /* Cổng đã do session quyết (ghost rỗng khi bị chặn) ⇒ gates = 0, chỉ dựng nhãn "⇥ …". */
    if (!lc_preview_label_gated(ghost, 0, label, sizeof(label))) {
        self->hidePreview(st);
        return;
    }
    try {
        st->ic->inputPanel().setAuxDown(fcitx::Text(std::string(label)));
        st->ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
        self->previewShowing_ = true;
    } catch (...) {
    }
}

void TextVNEngine::driveOpAssistShow(void *ctx, const char *items, size_t len, uint32_t count) {
    auto *st = static_cast<TextVNState *>(ctx);
    if (!st || !st->ic) return;
    auto *self = static_cast<TextVNEngine *>(st->driveEngine);
    if (!self) return;
    try {
        self->hidePreview(st);
        auto candList = std::make_unique<fcitx::CommonCandidateList>();
        candList->setPageSize(3);
        uint32_t shown = 0;
        size_t i = 0;
        while (i < len && shown < count && shown < 3) {
            size_t end = i;
            while (end < len && items[end] != '\n') end++;
            size_t tab = i;
            while (tab < end && items[tab] != '\t') tab++;
            const uint32_t index = shown;
            candList->append(std::make_unique<DriveAssistCandidate>(
                std::string(items + i, tab - i), [self, st, index]() {
                    self->driveAssistAction(st, IME_SASSIST_SELECT, index);
                }));
            shown++;
            i = end + 1;
        }
        if (shown == 0) {
            self->clearAssistUI(st);
            return;
        }
        st->ic->inputPanel().setCandidateList(std::move(candList));
        st->ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
        self->assistUiShowing_ = true;
        st->driveAssistCount = shown;
    } catch (...) {
    }
}

void TextVNEngine::driveOpAssistHide(void *ctx) {
    auto *st = static_cast<TextVNState *>(ctx);
    if (!st) return;
    auto *self = static_cast<TextVNEngine *>(st->driveEngine);
    if (self) self->clearAssistUI(st);
}

void TextVNEngine::driveOpTimerCancel(void *ctx, uint32_t id) {
    auto *st = static_cast<TextVNState *>(ctx);
    if (!st || id >= TEXTVN_FCITX5_DRIVE_TIMERS) return;
    st->driveTimer[id].reset();
}

void TextVNEngine::driveOpTimerStart(void *ctx, uint32_t id, uint32_t ms) {
    auto *st = static_cast<TextVNState *>(ctx);
    if (!st || id >= TEXTVN_FCITX5_DRIVE_TIMERS) return;
    auto *self = static_cast<TextVNEngine *>(st->driveEngine);
    if (!self) return;
    st->driveTimer[id] = self->instance_->eventLoop().addTimeEvent(
        CLOCK_MONOTONIC, fcitx::now(CLOCK_MONOTONIC) + static_cast<uint64_t>(ms) * 1000ULL, 0,
        [self, st, id](fcitx::EventSourceTime *, uint64_t) {
            try {
                /* Nguồn đang chạy KHÔNG được huỷ trong chính callback của nó: chuyển sang khe "đã
                 * chạy" (huỷ nguồn đã chạy lần trước, không phải nguồn này). */
                st->driveRetired = std::move(st->driveTimer[id]);
                self->driveSyncSurrounding(st);
                editsBegin(st);
                (void)lc_drive_timer(&st->drive, id, driveNowMs(), &st->driveOps);
                editsEnd(st);
            } catch (...) {
            }
            return false; /* một lần; unique_ptr giữ nguồn tới lần hẹn/huỷ kế tiếp */
        });
}

/* E122: Math template — như mã cũ R2-166: lô chốt tới app TRƯỚC, rồi mỗi bước gửi nhấn LẪN nhả Left kèm keycode
 * XKB thật (chỉ nhấn ⇒ compositor coi phím đang giữ; keycode 0 ⇒ Wayland không dựng được wl_keyboard.key). */
void TextVNEngine::driveOpCaretLeft(void *ctx, uint32_t n) {
    auto *st = static_cast<TextVNState *>(ctx);
    if (!st || !st->ic) return;
    flushEdits(st);
    const uint32_t steps = n > 64u ? 64u : n;
    const fcitx::Key left(FcitxKey_Left, fcitx::KeyStates(), static_cast<int>(LC_XKB_KEY_LEFT));
    for (uint32_t i = 0; i < steps; ++i) {
        st->ic->forwardKey(left, false);
        st->ic->forwardKey(left, true);
    }
}

void TextVNEngine::driveOpMode(void *ctx, int viOn) {
    auto *st = static_cast<TextVNState *>(ctx);
    if (!st) return;
    auto *self = static_cast<TextVNEngine *>(st->driveEngine);
    if (self) self->driveMode(st, viOn != 0);
}

/* Session đổi chế độ (phím chuyển) / menu: adapter lưu state.json + báo khay + đổi biểu tượng (như
 * `setVietnamese(persist)` của mã cũ — session đã chốt từ đang soạn). */
void TextVNEngine::driveMode(TextVNState *st, bool on) {
    st->driveVi = on;
    if (viEnabled_ == on) return;
    viEnabled_ = on;
    baseViEnabled_ = on;
    lc_state_write_enabled(nullptr, on ? 1 : 0);
    int ignored = on ? 1 : 0;
    lc_state_sync(&stateWatch_, nullptr, &ignored); /* hấp thụ lần ghi của chính mình */
    if (ipc_) lc_ipc_client_toggle_vi_en(ipc_, "*", on ? 1 : 0);
    if (st->ic) {
        updateModeAction(st->ic);
        st->ic->updateUserInterface(fcitx::UserInterfaceComponent::StatusArea);
        instance_->showInputMethodInformation(st->ic);
    }
}

bool TextVNEngine::driveEnsure(TextVNState *st) {
    if (!st) return false;
    if (!st->driveTried) {
        st->driveTried = true;
        if (lc_drive_enabled_from_env() &&
            lc_drive_init_from_config_file(&st->drive, lc_drive_caps(1, 1)) == 0) {
            st->driveEngine = this;
            std::memset(&st->driveOps, 0, sizeof(st->driveOps));
            st->driveOps.ctx = st;
            st->driveOps.set_preedit = &TextVNEngine::driveOpPreedit;
            st->driveOps.retract_preedit = &TextVNEngine::driveOpRetract;
            st->driveOps.commit = &TextVNEngine::driveOpCommit;
            st->driveOps.delete_before = &TextVNEngine::driveOpDelete;
            st->driveOps.ghost = &TextVNEngine::driveOpGhost;
            st->driveOps.assist_show = &TextVNEngine::driveOpAssistShow;
            st->driveOps.assist_hide = &TextVNEngine::driveOpAssistHide;
            st->driveOps.timer_start = &TextVNEngine::driveOpTimerStart;
            st->driveOps.timer_cancel = &TextVNEngine::driveOpTimerCancel;
            st->driveOps.mode = &TextVNEngine::driveOpMode;
            st->driveOps.caret_left = &TextVNEngine::driveOpCaretLeft;
            st->driveVi = viEnabled_;
            (void)lc_drive_set_vi(&st->drive, viEnabled_ ? 1 : 0, nullptr);
            st->driveAssist = assistEnabled_;
            (void)lc_drive_set_assist(&st->drive, assistEnabled_ ? 1 : 0, nullptr); /* E125 */
            lc_log(LC_LOG_INFO, "Fcitx5", "SF-15: session drives (default; TEXTVN_SESSION_LEGACY=1 = legacy)");
            driveFocus(st);
        }
    }
    return st->drive.session != nullptr;
}

/* Chế độ của mã cũ (state.json, IPC khay, override theo app) đổi ngoài phím ⇒ đưa vào session. */
void TextVNEngine::driveSyncVi(TextVNState *st) {
    if (!st->drive.session || st->driveVi == viEnabled_) return;
    st->driveVi = viEnabled_;
    (void)lc_drive_set_vi(&st->drive, viEnabled_ ? 1 : 0, &st->driveOps);
}

/* E125: công tắc Trợ lý của khay (state.json `assist_enabled` / IPC) đổi ngoài phím ⇒ đưa vào session. */
void TextVNEngine::driveSyncAssist(TextVNState *st) {
    if (!st->drive.session || st->driveAssist == assistEnabled_) return;
    st->driveAssist = assistEnabled_;
    (void)lc_drive_set_assist(&st->drive, assistEnabled_ ? 1 : 0, &st->driveOps);
}

void TextVNEngine::driveFocus(TextVNState *st) {
    if (!st->drive.session || !st->ic) return;
    (void)lc_config_sync(st->inst, &st->config, nullptr);
    lc_drive_sync_config(&st->drive, &st->config); /* E120 */
    driveSyncVi(st);
    driveSyncAssist(st);
    const bool secure = st->ic->capabilityFlags().testAny(fcitx::CapabilityFlag::PasswordOrSensitive);
    const bool terminal = isTerminalState(st);
    /* SF-15c: client không có surrounding text / ô terminal (E64) ⇒ session không xoá chữ đã commit. */
    const bool sur = st->ic->capabilityFlags().test(fcitx::CapabilityFlag::SurroundingText);
    lc_drive_set_client_caps(&st->drive, sur ? 1 : 0, (sur && !terminal) ? 1 : 0);
    const std::string app = st->ic->program();
    (void)lc_drive_focus_in(&st->drive, app.c_str(), secure ? 1 : 0, terminal ? 1 : 0,
                            terminal ? IME_FIELD_TERMINAL : IME_FIELD_BODY,
                            IME_CAP_PREEDIT | IME_CAP_SELECTION, &st->driveOps);
}

/* Cache surrounding của client đổi (so text + caret với lần trước) ⇒ làm mới mô hình chữ trước caret. */
void TextVNEngine::driveSyncSurrounding(TextVNState *st) {
    if (!st->drive.session || !st->ic) return;
    const bool cap = st->ic->capabilityFlags().test(fcitx::CapabilityFlag::SurroundingText);
    const auto &sur = st->ic->surroundingText();
    if (!cap || !sur.isValid()) {
        if (st->driveSurrValid) {
            st->driveSurrValid = false;
            lc_drive_client_surrounding(&st->drive, nullptr, 0);
        }
        return;
    }
    const std::string &text = sur.text();
    const unsigned cursor = sur.cursor();
    if (st->driveSurrValid && text == st->driveSurrText && cursor == st->driveSurrCursor) return;
    st->driveSurrValid = true;
    st->driveSurrText = text;
    st->driveSurrCursor = cursor;
    const size_t chars = fcitx::utf8::lengthValidated(text);
    if (chars == fcitx::utf8::INVALID_LENGTH || cursor > chars) {
        lc_drive_client_surrounding(&st->drive, nullptr, 0);
        return;
    }
    const ssize_t bytes = fcitx::utf8::ncharByteLength(text.begin(), cursor);
    if (bytes < 0 || static_cast<size_t>(bytes) > text.size()) {
        lc_drive_client_surrounding(&st->drive, nullptr, 0);
        return;
    }
    lc_drive_client_surrounding(&st->drive, text.data(), static_cast<size_t>(bytes));
}

void TextVNEngine::driveAssistAction(TextVNState *st, uint32_t action, uint32_t index) {
    if (!st || !st->drive.session) return;
    ime_session_event_v1 ev;
    std::memset(&ev, 0, sizeof(ev));
    ev.abi_version = IME_SESSION_ABI_VERSION;
    ev.kind = IME_SEV_ASSIST_ACTION;
    ev.arg = action;
    ev.ch = index;
    driveSyncSurrounding(st);
    editsBegin(st);
    (void)lc_drive_event(&st->drive, &ev, &st->driveOps);
    editsEnd(st);
    clearAssistUI(st);
}

/* Chốt từ session đang soạn (trước nhánh riêng adapter: Emoji, chuyển mã). */
void TextVNEngine::driveEndComposition(TextVNState *st) {
    if (!st->drive.session || !st->drivePreedit) return;
    (void)lc_drive_reset(&st->drive, IME_SRESET_APP, driveNowMs(), &st->driveOps);
}

bool TextVNEngine::driveKey(TextVNState *st, const fcitx::Key &key, fcitx::KeyStates rawStates,
                            bool isRelease) {
    const fcitx::KeyStates states = key.states();
    const lc_modifier which = fcitxModifierKind(key.sym());
    uint32_t vk = 0, ch = 0;
    if (which != LC_MOD_NONE) {
        vk = lc_modifier_vk(which);
    } else {
        mapFcitxKey(key, &vk, &ch);
    }
    uint32_t mods = fcitxMods(states);
    if (rawStates.test(fcitx::KeyState::CapsLock)) mods |= IME_MOD_CAPS;
    if (isRelease) {
        (void)lc_drive_key(&st->drive, 0, vk, 0, mods, driveNowMs(), &st->driveOps);
        return false; /* không bao giờ nuốt phím nhả */
    }
    if (which == LC_MOD_NONE) {
        const bool ctrl = states.test(fcitx::KeyState::Ctrl);
        const bool alt = states.test(fcitx::KeyState::Alt);
        const bool shift = states.test(fcitx::KeyState::Shift);
        const bool super = states.test(fcitx::KeyState::Super);
        const uint32_t sym = static_cast<uint32_t>(key.sym());
        const bool secure =
            st->ic->capabilityFlags().testAny(fcitx::CapabilityFlag::PasswordOrSensitive);
        /* Nhánh riêng adapter (chưa vào session): Bảng Emoji + chuyển mã vùng bôi đen. */
        if (st->emoji.active ||
            (!secure && !isTerminalState(st) && lc_is_emoji_hotkey(sym, ctrl, alt, shift, super)) ||
            lc_is_transcode_hotkey(sym, ctrl, alt, shift, super)) {
            driveEndComposition(st);
            return handleKey(st, key, rawStates, false);
        }
        /* Bảng Trợ lý SỐNG đang hiện: luật phím một nguồn (`ime_assist_live_key`); áp/đóng do session. */
        if (assistUiShowing_) {
            const int live = lc_assist_live_key(sym, ctrl, alt, super);
            if (live == LC_LIVE_CLOSE) {
                driveAssistAction(st, IME_SASSIST_DISMISS, 0);
                return true;
            }
            if (live >= LC_LIVE_APPLY_1 &&
                static_cast<uint32_t>(live - LC_LIVE_APPLY_1) < st->driveAssistCount) {
                driveAssistAction(st, IME_SASSIST_SELECT, static_cast<uint32_t>(live - LC_LIVE_APPLY_1));
                return true;
            }
            if (live != LC_LIVE_KEEP) driveAssistAction(st, IME_SASSIST_DISMISS, 0);
        }
        /* Config/state.json/IPC đổi ⇒ theo trước phím (như mã cũ ở đầu từ). */
        if (!st->drivePreedit) {
            (void)lc_config_sync(st->inst, &st->config, nullptr);
            lc_drive_sync_config(&st->drive, &st->config); /* E120 */
            syncState(st);
            consumeGlobalIpc();
            driveSyncVi(st);
            syncAssistState(st); /* E125 */
            consumeAssistIpc();
            driveSyncAssist(st);
        }
    }
    driveSyncSurrounding(st);
    const uint32_t res = lc_drive_key(&st->drive, 1, vk, ch, mods, driveNowMs(), &st->driveOps);
    if (res & LC_DRIVE_ERROR) return false; /* fail-open: phím tới app */
    return (res & LC_DRIVE_EATEN) != 0;
}

void TextVNEngine::reset(const fcitx::InputMethodEntry &, fcitx::InputContextEvent &event) {
    try {
        auto *st = state(event.inputContext());
        assistIdleCancel(st);
        /* R2-171 (fcitx5-lotus#597): GtkTextView reset input context ngay khi chèn dòng mới ⇒
         * giữ mốc đầu dòng để chữ kế tiếp vẫn tự viết hoa. Reset khác (click, đổi focus) xoá
         * sạch như cũ. */
        const bool lineStart = st && event.type() == fcitx::EventType::InputContextReset &&
                               st->enterAtUs != 0 &&
                               monotonicUs() - st->enterAtUs < LC_RESET_AFTER_ENTER_US;
        if (st && event.type() == fcitx::EventType::InputContextFocusOut) st->enterAtUs = 0;
        if (st && event.type() == fcitx::EventType::InputContextReset) {
            lc_session_shadow_toolkit_reset(&st->shadow, lineStart); /* SF-3: R2-171 trong session */
        }
        if (st && st->drive.session) {
            /* SF-15b: mất focus ⇒ core đã chốt preedit (bỏ commit của session); reset toolkit ⇒ session
             * chốt từ (core không chốt) — R2-171 do session tự quyết. */
            const bool focusOut = event.type() == fcitx::EventType::InputContextFocusOut;
            st->driveDropCommit = focusOut;
            if (focusOut) {
                (void)lc_drive_focus_out(&st->drive, &st->driveOps);
                lc_drive_client_surrounding(&st->drive, nullptr, 0);
                st->driveSurrValid = false;
            } else {
                (void)lc_drive_reset(&st->drive, IME_SRESET_TOOLKIT, driveNowMs(), &st->driveOps);
            }
            st->driveDropCommit = false;
            st->drivePreedit = false;
        }
        endWord(st, event);
        if (lineStart && st->inst) ime_reset_with_tail(st->inst, LC_LINE_START_TAIL, 1);
    } catch (...) {
    }
}

bool TextVNEngine::handleKey(TextVNState *st, const fcitx::Key &key, fcitx::KeyStates rawStates,
                             bool isRelease) {
    const fcitx::KeyStates states = key.states();
    const lc_modifier which = fcitxModifierKind(key.sym());

    if (isRelease) {
        const int ctrlTap = lc_modifier_ctrl_tap_up(&st->toggle, which);
        const int toggled = !ctrlTap && lc_modifier_toggle_up(&st->toggle, which);
        lc_session_shadow_key_up(&st->shadow, which, toggled);
        if (ctrlTap) {
            if (st->comp.len > 0 && st->inst) {
                ime_result_v1 r;
                if (lc_engine_ctrl_tap(st->inst, &r) == IME_OK) {
                    lc_plan plan;
                    lc_plan_key(&st->comp, lc_key{LC_KEY_OTHER, 0}, &r, &plan);
                    if (plan.end) {
                        size_t n = 0;
                        const uint32_t *t = lc_plan_commit_text(&st->comp, &plan, &n);
                        commitText(st, t, n);
                    } else if (plan.has_text) {
                        showPreedit(st, plan.text, plan.text_len);
                    }
                    lc_comp_apply(&st->comp, &plan);
                    if (plan.reset_engine) ime_reset(st->inst);
                    updatePreview(st);
                }
            }
        } else if (toggled) {
            toggleVietnamese(st);
        }
        return false;
    }
    const int ctrlDown = states.test(fcitx::KeyState::Ctrl);
    const int shiftDown = states.test(fcitx::KeyState::Shift);
    const int altOrSuper =
        states.test(fcitx::KeyState::Alt) || states.test(fcitx::KeyState::Super);
    lc_modifier_toggle_down(&st->toggle, which, ctrlDown, shiftDown, altOrSuper);
    if (st->shadow.session) {
        /* Cùng điều kiện nhánh Ctrl+Shift+Space bên dưới (ADR-011). */
        const int isSpace = key.sym() == FcitxKey_space || key.sym() == FcitxKey_KP_Space;
        const int isEnter = key.sym() == FcitxKey_Return || key.sym() == FcitxKey_KP_Enter ||
                            key.sym() == FcitxKey_ISO_Enter;
        lc_session_shadow_key_down(&st->shadow, which, isSpace, isEnter, ctrlDown, shiftDown,
                                   altOrSuper,
                                   which == LC_MOD_NONE && isSpace && ctrlDown && shiftDown);
    }
    if (which != LC_MOD_NONE) return false;

    /* R-3/R-4 (AS-050, E105): hoàn tác tự sửa cả câu — luật MỘT nguồn `ime_assist_undo_key`
     * (Ctrl+Z theo VK canonical, bỏ qua Caps Lock — trước đây chỉ khớp keysym `z` thường; mọi phím
     * KHÁC huỷ state). Đứng TRƯỚC phím của danh sách gợi ý sống như TSF/macOS. */
    {
        uint32_t uvk = 0, uch = 0;
        mapFcitxKey(key, &uvk, &uch);
        const int32_t undo = ime_assist_undo_key(uvk, fcitxMods(states), 0);
        if (undo == IME_AUNDO_UNDO) {
            if (applyAssistUndo(st)) {
                st->eshRoute = LC_ESH_RESYNC;
                return true;
            }
        } else if (undo == IME_AUNDO_CLEAR) {
            st->assistUndoValid = false;
        }
    }

    /* R2-134: bản xem trước chỉ sống tới phím kế tiếp (vẽ lại sau phím gõ). */
    hidePreview(st);

    /* Phím khi danh sách gợi ý SỐNG đang hiện (R2-129 — parity Windows/IBus):
     * không chiếm phím gõ; Esc đóng; Alt+1..3 áp gợi ý (trước đây phím số trần
     * trả `false` cho app — vừa gõ chữ số vừa KHÔNG chọn được gợi ý, vì Fcitx5
     * không tự chọn ứng viên thay engine); Enter/Tab/mũi tên/chord đóng rồi đi tiếp. */
    if (!isRelease && assistUiShowing_) {
        int live = lc_assist_live_key(static_cast<uint32_t>(key.sym()),
                                      states.test(fcitx::KeyState::Ctrl),
                                      states.test(fcitx::KeyState::Alt),
                                      states.test(fcitx::KeyState::Super));
        if (live == LC_LIVE_CLOSE) {
            clearAssistUI(st);
            st->eshRoute = LC_ESH_SKIP;
            return true;
        }
        if (live >= LC_LIVE_APPLY_1) {
            const int idx = live - LC_LIVE_APPLY_1;
            auto list = st->ic->inputPanel().candidateList();
            if (list && idx < list->size()) {
                flushEdits(st); /* R2-165: select() xoá + commit trực tiếp — giữ thứ tự */
                list->candidate(idx).select(st->ic);
                assistUiShowing_ = false; /* select() đã reset input panel */
                st->eshRoute = LC_ESH_SKIP; /* select() đã resync */
                return true;
            }
            live = LC_LIVE_DISMISS;
        }
        if (live == LC_LIVE_DISMISS) clearAssistUI(st);
    }

    uint32_t mods = fcitxMods(states);
    /* Caps Lock bật: engine coi phím dấu Telex viết hoa là phím dấu (VIEETJ → VIỆT). */
    if (rawStates.test(fcitx::KeyState::CapsLock)) mods |= IME_MOD_CAPS;


    /* Ctrl+Shift+Space (ADR-011). */
    if ((mods & (IME_MOD_CTRL | IME_MOD_SHIFT)) == (IME_MOD_CTRL | IME_MOD_SHIFT) &&
        (key.sym() == FcitxKey_space || key.sym() == FcitxKey_KP_Space)) {
        lc_modifier_toggle_reset(&st->toggle);
        toggleVietnamese(st);
        return true;
    }

    /* P12: Ctrl+Alt+E mở/đóng Bảng Emoji nhẹ (X11 + Wayland qua CommonCandidateList);
     * tắt trong terminal / ô mật khẩu (E64). */
    const bool emojiBlocked =
        isTerminalState(st) ||
        st->ic->capabilityFlags().testAny(fcitx::CapabilityFlag::PasswordOrSensitive);
    if (!emojiBlocked &&
        lc_is_emoji_hotkey(static_cast<uint32_t>(key.sym()),
                           states.test(fcitx::KeyState::Ctrl),
                           states.test(fcitx::KeyState::Alt),
                           states.test(fcitx::KeyState::Shift),
                           states.test(fcitx::KeyState::Super))) {
        lc_modifier_toggle_reset(&st->toggle);
        if (st->comp.len > 0) finishWord(st);
        clearAssistUI(st);
        st->eshRoute = LC_ESH_RESYNC;
        if (st->emoji.active) {
            hideEmojiUI(st);
        } else {
            lc_emoji_open(&st->emoji, st->inst);
            renderEmojiUI(st);
        }
        return true;
    }
    if (st->emoji.active) {
        st->eshRoute = LC_ESH_SKIP;
        if (mods & (IME_MOD_CTRL | IME_MOD_ALT | IME_MOD_SUPER | IME_MOD_META)) {
            hideEmojiUI(st);
            return false;
        }
        uint32_t evk = 0, ech = 0;
        mapFcitxKey(key, &evk, &ech);
        if (key.sym() == FcitxKey_Left) evk = 0x25u;
        else if (key.sym() == FcitxKey_Up) evk = 0x26u;
        else if (key.sym() == FcitxKey_Right) evk = 0x27u;
        else if (key.sym() == FcitxKey_Down) evk = 0x28u;
        char glyph[LC_EMOJI_GLYPH_MAX];
        const int res = lc_emoji_handle_key(&st->emoji, st->inst, evk, ech,
                                            states.test(fcitx::KeyState::Shift) ? 1 : 0,
                                            glyph, sizeof(glyph));
        if (res == LC_EMOJI_COMMIT) {
            st->ic->inputPanel().reset();
            st->ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
            sendCommit(st, glyph);
        } else if (res == LC_EMOJI_CLOSED) {
            st->ic->inputPanel().reset();
            st->ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
        } else {
            renderEmojiUI(st);
        }
        return true;
    }

    /* OP-007 (P5 §7.4) · R2-139: Ctrl+Shift+F9 — chuyển mã vùng bôi đen.
     * Chạy TRƯỚC nhánh chord hệ thống (parity Windows key_event.rs §613-638);
     * chốt preedit trước khi đổi selection (như `end_composition`). Chỉ nuốt
     * khi đã chạy đường convert tới cùng; còn lại phím F9 tới app. */
    if (lc_is_transcode_hotkey(static_cast<uint32_t>(key.sym()),
                               states.test(fcitx::KeyState::Ctrl),
                               states.test(fcitx::KeyState::Alt),
                               states.test(fcitx::KeyState::Shift),
                               states.test(fcitx::KeyState::Super))) {
        if (st->comp.len > 0) finishWord(st);
        st->eshRoute = LC_ESH_RESYNC;
        if (performSelectionConvert(st)) return true;
        return false;
    }

    if (st->comp.len == 0) {
        lc_config_sync(st->inst, &st->config, nullptr);
        syncState(st);
        consumeGlobalIpc();
        syncAssistState(st);
        consumeAssistIpc();
    }

    /* B6 chord; S3 ô mật khẩu; VN tắt (trừ khi còn gõ tắt); engine hỏng → phím đi thẳng.
     * Ngoại lệ: Ctrl+Space được giữ lại cho Text Prediction & Text Correct. */
    uint32_t vk = 0, ch = 0;
    mapFcitxKey(key, &vk, &ch);
    /* R2-131/R2-136: phím tắt trợ lý = Ctrl+Space (Alt+Space không thuộc TextVN). */
    const bool is_ctrl_space =
        lc_is_assist_hotkey(static_cast<uint32_t>(key.sym()), states.test(fcitx::KeyState::Ctrl),
                            states.test(fcitx::KeyState::Alt), states.test(fcitx::KeyState::Shift),
                            states.test(fcitx::KeyState::Super)) != 0;

    const bool secure =
        st->ic->capabilityFlags().testAny(fcitx::CapabilityFlag::PasswordOrSensitive);
    /* Terminal: engine không dự đoán/học (R2-144/R2-145); Mode EN đưa phím thẳng tới app. */
    if (st->terminalApp < 0 && !st->ic->program().empty()) {
        /* Một số client báo tên chương trình muộn: chỉ ghi nhớ khi đã có tên. */
        st->terminalApp = lc_is_terminal_app(st->ic->program().c_str()) ? 1 : 0;
    }
    const bool terminal =
        st->terminalApp == 1 || st->ic->capabilityFlags().test(fcitx::CapabilityFlag::Terminal);
    const bool passthroughOn =
        !viEnabled_ && (st->config.allow_macro_when_vi_off || st->config.math_enabled ||
                        (st->config.suggest_enabled && !terminal));
    if (((mods & (IME_MOD_CTRL | IME_MOD_ALT | IME_MOD_SUPER | IME_MOD_META)) && !is_ctrl_space) || secure ||
        !(viEnabled_ || passthroughOn) || !st->inst) {
        finishWord(st);
        return false;
    }
    if (st->ctxEnabled != (viEnabled_ ? 1 : 0) || st->ctxTerminal != terminal) {
        ime_context_v1 ctx;
        std::memset(&ctx, 0, sizeof(ctx));
        ctx.abi_version = IME_ABI_VERSION;
        ctx.enabled = viEnabled_ ? 1 : 0;
        ctx.field_role = terminal ? IME_FIELD_TERMINAL : IME_FIELD_BODY;
        ctx.caps = IME_CAP_PREEDIT | IME_CAP_SELECTION;
        ctx.hint = terminal ? static_cast<int64_t>(IME_STRATEGY_PREEDIT) : -1;
        ime_set_context(st->inst, &ctx);
        st->ctxEnabled = ctx.enabled;
        st->ctxTerminal = terminal;
    }

    /* R2-131: phím tắt — câu có lỗi sửa được ⇒ sửa hết TRƯỚC; không ⇒ dự đoán. */
    if (is_ctrl_space && hotkeyFixSentence(st)) {
        st->eshRoute = LC_ESH_RESYNC;
        return true;
    }
    if (is_ctrl_space) {
        vk = LC_VK_SPACE;
        ch = ' ';
        mods = (mods & IME_MOD_CAPS) | IME_MOD_CTRL;
    }

    const lc_key k = lc_key_classify_with_mods(vk, ch, mods);
    ime_key_v1 ik;
    uint32_t ime_mods = mods & (IME_MOD_SHIFT | IME_MOD_CAPS);
    if (is_ctrl_space) {
        ime_mods |= IME_MOD_CTRL;
    }
    lc_key_to_ime(k, vk, ime_mods, &ik);

    ime_result_v1 r;
    if (ime_key(st->inst, &ik, &r) != IME_OK || (r.flags & IME_FLAG_ERROR)) {
        finishWord(st);
        return false;
    }

    lc_plan plan;
    lc_plan_key(&st->comp, k, &r, &plan);

    if (plan.delete_before > 0) {
        const bool surrounding =
            !terminal &&
            st->ic->capabilityFlags().test(fcitx::CapabilityFlag::SurroundingText) &&
            st->ic->surroundingText().isValid();
        if (!surrounding) {
            finishWord(st);
            st->eshRoute = LC_ESH_FEED_RESYNC; /* session chưa mô hình "không xoá được" */
            return false;
        }
        /* Xoá `delete_before` ký tự TRƯỚC caret — tham số 2 của API Fcitx5 là
         * SỐ KÝ TỰ CẦN XOÁ (xem `deleteBeforeCaret`). */
        sendDeleteBefore(st, plan.delete_before);
    }

    /* E115: text chốt trong phím này — surrounding của client là cache TRƯỚC phím (D12 phải ghép). */
    std::string committedUtf8;
    if (plan.end) {
        size_t n = 0;
        const uint32_t *t = lc_plan_commit_text(&st->comp, &plan, &n);
        commitText(st, t, n);
        committedUtf8 = utf32ToUtf8(t, n);
        if (plan.cursor_left > 0) {
            st->eshRoute = LC_ESH_FEED_RESYNC; /* session chưa phát lệnh dời caret (Math) */
            /* R2-166: commit đã gom tới app TRƯỚC các phím Left; mỗi phím gửi nhấn LẪN nhả
             * kèm keycode XKB thật (chỉ nhấn ⇒ compositor coi phím đang giữ: app tự lặp
             * phím, lần gửi sau bị bỏ — ngosen#1020; keycode 0 ⇒ Wayland không dựng được
             * wl_keyboard.key). */
            flushEdits(st);
            const uint16_t steps = plan.cursor_left > 64 ? 64 : plan.cursor_left;
            const fcitx::Key left(FcitxKey_Left, fcitx::KeyStates(),
                                  static_cast<int>(LC_XKB_KEY_LEFT));
            for (uint16_t i = 0; i < steps; ++i) {
                st->ic->forwardKey(left, false);
                st->ic->forwardKey(left, true);
            }
        }
    } else if (plan.has_text) {
        showPreedit(st, plan.text, plan.text_len);
    }
    lc_comp_apply(&st->comp, &plan);
    if (plan.reset_engine) ime_reset(st->inst);
    st->eshEaten = plan.eaten ? 1 : 0; /* SF-SO 2c: so quyết định compose, không phải trợ lý */

    /* Trợ lý ngữ pháp (AS-060 / P4-6): trigger kiểm tra khi commit kết thúc câu hoặc dấu cách;
     * tuyệt đối không chạy trong terminal (E64). */
    const uint32_t triggerKind = (k.kind == LC_KEY_CHAR) ? ime_assist_trigger_kind(k.ch) : IME_ASSIST_TRIGGER_NONE;
    if (!terminal && triggerKind != IME_ASSIST_TRIGGER_NONE && viEnabled_ && st->comp.len == 0 && st->inst) {
        bool isSentence = (triggerKind == IME_ASSIST_TRIGGER_SENTENCE);
        /* R2-155: phím trigger chỉ kiểm tra + tự sửa (Mode 2); danh sách hiện khi dừng gõ. */
        st->assistAutofixed = false;
        const bool eaten =
            checkAndApplyAssist(st, k.ch, isSentence, plan.eaten != 0, false, committedUtf8);
        if (st->assistAutofixed) {
            st->assistAutofixed = false;
            st->eshRoute = LC_ESH_FEED_RESYNC; /* trợ lý (SF-5 chưa vào session) sửa câu */
            assistIdleCancel(st);
        } else {
            clearAssistUI(st); /* gõ tiếp là ẩn ngay; timer mới hiện lại sau 1 s */
            assistIdleArm(st);
        }
        updatePreview(st);
        return eaten;
    }
    /* R2-155: mọi phím gõ chữ/xoá ẩn danh sách đang hiện và hẹn lại timer idle. */
    if (!terminal &&
        lc_assist_idle_arms_key(vk, ch, mods, viEnabled_ ? 1 : 0)) {
        clearAssistUI(st);
        assistIdleArm(st);
    }

    if (k.kind == LC_KEY_CHAR || k.kind == LC_KEY_BACKSPACE || k.kind == LC_KEY_TAB ||
        k.kind == LC_KEY_CTRL_SPACE) {
        updatePreview(st);
    }
    return plan.eaten != 0;
}

void TextVNEngine::keyEvent(const fcitx::InputMethodEntry &, fcitx::KeyEvent &keyEvent) {
    try {
        auto *st = state(keyEvent.inputContext());
        if (!st) return;
        if (!keyEvent.isRelease()) {
            /* R2-171: nhớ lúc nhấn Enter; phím khác xen giữa ⇒ reset sau đó không phải của Enter. */
            const auto sym = keyEvent.key().sym();
            st->enterAtUs = (sym == FcitxKey_Return || sym == FcitxKey_KP_Enter ||
                             sym == FcitxKey_ISO_Enter)
                                ? monotonicUs()
                                : 0;
        }
        if (driveEnsure(st)) {
            /* SF-15b: session điều khiển — R2-165: mọi xoá/commit của phím gom thành một lô. */
            editsBegin(st);
            bool driven = false;
            try {
                driven = driveKey(st, keyEvent.key(), keyEvent.rawKey().states(), keyEvent.isRelease());
            } catch (...) {
            }
            editsEnd(st);
            if (driven) keyEvent.filterAndAccept();
            return;
        }
        /* R2-165: mọi chỉnh sửa của phím gom lại, gửi tối đa 1 xoá + 1 commit TRƯỚC khi
         * phím không nuốt đi tiếp tới app (thứ tự như cũ). */
        /* SF-SO 2c: session có engine chạy song song, so từng phím (TEXTVN_SESSION_SHADOW=1). */
        const bool eshSecure =
            st->ic->capabilityFlags().testAny(fcitx::CapabilityFlag::PasswordOrSensitive);
        const bool eshTerminal = st->terminalApp == 1 ||
                                 st->ic->capabilityFlags().test(fcitx::CapabilityFlag::Terminal);
        lc_engine_shadow_begin(&st->eshadow, viEnabled_ ? 1 : 0, eshSecure ? 1 : 0,
                               eshTerminal ? 1 : 0, &st->config);
        st->eshRoute = LC_ESH_FEED;
        st->eshEaten = -1;
        editsBegin(st);
        bool eaten = false;
        try {
            eaten = handleKey(st, keyEvent.key(), keyEvent.rawKey().states(), keyEvent.isRelease());
        } catch (...) {
        }
        editsEnd(st);
        if (st->eshadow.shadow) {
            lc_esh_key k{};
            k.down = keyEvent.isRelease() ? 0 : 1;
            const lc_modifier which = fcitxModifierKind(keyEvent.key().sym());
            if (which != LC_MOD_NONE) {
                k.vk = lc_modifier_vk(which);
            } else {
                mapFcitxKey(keyEvent.key(), &k.vk, &k.ch);
            }
            k.mods = fcitxMods(keyEvent.key().states());
            if (keyEvent.rawKey().states().test(fcitx::KeyState::CapsLock)) k.mods |= IME_MOD_CAPS;
            lc_engine_shadow_end(&st->eshadow, &k, st->eshRoute,
                                 st->eshEaten >= 0 ? st->eshEaten : (eaten ? 1 : 0),
                                 st->comp.text, st->comp.len, viEnabled_ ? 1 : 0);
        }
        if (eaten) keyEvent.filterAndAccept();
    } catch (...) {
        /* S4: fail-open — không bao giờ làm sập tiến trình fcitx5. */
    }
}

fcitx::AddonInstance *TextVNEngineFactory::create(fcitx::AddonManager *manager) {
    return new TextVNEngine(manager->instance());
}

} // namespace textvn
