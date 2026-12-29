/* engine.cpp — Engine Fcitx5 của TextVN
 * SPDX-License-Identifier: GPL-3.0-or-later
 *
 * Cùng mô hình với IBus (lc_compose.h): cả từ trong preedit, commit ở ranh giới.
 * Mọi đường lỗi fail-open: không bao giờ ném exception ra khỏi callback của Fcitx5.
 */

#include "engine.h"

#include "lc_assist_text.h"
#include "ui_strings_generated.h"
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
#include <cstdlib>
#include <cstring>
#include <string>

namespace textvn {

/* SF-15b: đồng hồ ms của session (định nghĩa ở khối "session điều khiển Fcitx5"). */
static uint64_t driveNowMs();

/* ---- Tiện ích thuần ---- */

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
 * (VNI/TCVN3) số **glyph** ≠ số **ký tự Unicode** ⇒ số ký tự xoá do session tính (D27, rủi ro riêng,
 * không thuộc hàm này). */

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
    deleteBeforeCaret(st->ic, n);
}

static void sendCommit(TextVNState *st, const std::string &s) {
    if (!st || !st->ic || s.empty()) return;
    if (lc_edit_batch_commit(&st->edits, s.data(), s.size())) return;
    flushEdits(st); /* ngoài phím hoặc hết chỗ: giữ thứ tự */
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
    /* Document đã đổi: buffer câu của engine (Emoji/chuyển mã) không còn đúng. */
    ime_reset(st->inst);
    return true;
}

/* SEL-4a (P0-9 §3): Ctrl+Shift+F7 — kiểm tra & sửa toàn bộ vùng bôi đen qua SEL-1 C ABI + TOCTOU. */
static bool performSelectionCheck(TextVNState *st, bool assistEnabled) {
    if (!st || !st->ic || !st->inst || !assistEnabled ||
        st->config.assist_mode == LC_ASSIST_MODE_OFF) {
        return false;
    }
    if (!st->ic->capabilityFlags().test(fcitx::CapabilityFlag::SurroundingText)) return false;
    if (st->ic->capabilityFlags().testAny(fcitx::CapabilityFlag::PasswordOrSensitive) ||
        isTerminalState(st)) {
        return false;
    }
    const fcitx::SurroundingText &surrounding = st->ic->surroundingText();
    if (!surrounding.isValid()) return false;
    const unsigned anchor = surrounding.anchor();
    const unsigned cursor = surrounding.cursor();
    const std::string text = surrounding.text();
    lc_selection_info info{};
    if (!lc_selection_slice(text.c_str(), cursor, anchor, IME_DOCUMENT_MAX_CHARS, &info)) {
        return false;
    }

    char *fixed = nullptr;
    size_t fixed_len = 0;
    uint64_t fixes = 0;
    const int auto_cap = lc_assist_auto_capitalize_enabled(&st->config);
    const int changed = lc_document_fix_selection_counted(st->inst, text.data() + info.start_byte,
                                                          info.byte_len, auto_cap, &fixed,
                                                          &fixed_len, &fixes);
    if (!changed || !fixed) {
        return true; /* đọc được selection nhưng sạch — nuốt F7 */
    }
    std::string out(fixed, fixed_len);
    std::free(fixed);

    /* Recheck chống TOCTOU: lệch ⇒ KHÔNG ghi document (D12 / R-2). */
    const fcitx::SurroundingText &recheck = st->ic->surroundingText();
    if (!recheck.isValid() || recheck.text() != text || recheck.anchor() != anchor ||
        recheck.cursor() != cursor) {
        return true;
    }
    flushEdits(st);
    deleteSelectionRange(st->ic, static_cast<int>(info.del_offset),
                         static_cast<unsigned int>(info.char_len));
    st->ic->commitString(out);
    /* SEL-5b (G19a): đếm lỗi đã sửa vào engine của SESSION (engine được lưu — cùng lớp E142). */
    if (fixes > 0 && st->drive.session) {
        (void)ime_session_note_sel_fixes(st->drive.session, fixes);
    }
    ime_reset(st->inst);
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
    /* `inst` chỉ cho nhánh riêng adapter (Bảng Emoji, chuyển mã vùng bôi đen) — gõ do session (SF-23a). */
    if (ime_instance_new(nullptr, 0, &inst) != IME_OK) {
        inst = nullptr;
    }
    /* Vòng 32 (audit F-A): fresh-install (chưa có config.json) — struct zeroed
     * là OFF, lệch mặc định 3 nền tảng (IBus đặt tường minh trong engine_init).
     * Đặt HIGHLIGHT TRƯỚC sync: file có assist.mode thì sync đè đúng giá trị;
     * thiếu khoá sync cũng trả HIGHLIGHT; không có file thì giữ HIGHLIGHT. */
    config.assist_mode = LC_ASSIST_MODE_HIGHLIGHT;
    lc_config_sync(inst, &config, nullptr);
}

TextVNState::~TextVNState() {
    for (auto &t : driveTimer) t.reset();
    driveRetired.reset();
    lc_drive_free(&drive);
    if (inst) ime_instance_free(inst);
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
            if (auto *st = state(ic)) toggleMode(st);
        } catch (...) {
        }
    });
    instance_->userInterfaceManager().registerAction("textvn-mode", modeAction_.get());

    settingsAction_ = std::make_unique<fcitx::SimpleAction>();
    settingsAction_->setShortText(TV_UI_MENU_SETTINGS_LINUX);
    settingsAction_->setIcon("preferences-system");
    settingsAction_->connect<fcitx::SimpleAction::Activated>([](fcitx::InputContext *) {
        try {
            launchSettings();
        } catch (...) {
        }
    });
    instance_->userInterfaceManager().registerAction("textvn-settings", settingsAction_.get());

    diagAction_ = std::make_unique<fcitx::SimpleAction>();
    diagAction_->setShortText(TV_UI_MENU_DIAG_DOTS);
    diagAction_->setIcon("dialog-information");
    diagAction_->connect<fcitx::SimpleAction::Activated>([](fcitx::InputContext *) {
        try {
            launchSettings("--diagnose");
        } catch (...) {
        }
    });
    instance_->userInterfaceManager().registerAction("textvn-diagnose", diagAction_.get());

    /* EMOJI-6e: mục "Bảng Emoji đầy đủ" trong menu Fcitx5. */
    emojiAction_ = std::make_unique<fcitx::SimpleAction>();
    emojiAction_->setShortText(TV_UI_MENU_EMOJI_BROWSER);
    emojiAction_->setIcon("face-smile");
    emojiAction_->connect<fcitx::SimpleAction::Activated>([](fcitx::InputContext *) {
        try {
            launchSettings("--emoji");
        } catch (...) {
        }
    });
    instance_->userInterfaceManager().registerAction("textvn-emoji-browser", emojiAction_.get());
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
        if (emojiAction_) {
            instance_->userInterfaceManager().unregisterAction(emojiAction_.get());
        }
    }
    modeAction_.reset();
    settingsAction_.reset();
    diagAction_.reset();
    emojiAction_.reset();
    if (ipc_) lc_ipc_client_free(ipc_);
    lc_log_close();
}

TextVNState *TextVNEngine::state(fcitx::InputContext *ic) {
    return ic ? ic->propertyFor(&factory_) : nullptr;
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

void TextVNEngine::updateModeAction(fcitx::InputContext *ic) {
    if (!modeAction_) return;
    modeAction_->setShortText(viEnabled_ ? TV_UI_TIP_MODE_VI_LINUX : TV_UI_TIP_MODE_EN_LINUX);
    modeAction_->setLongText(TV_UI_MENU_TOGGLE_TIP_LINUX);
    modeAction_->setIcon(viEnabled_ ? "textvn_v" : "textvn_e");
    if (ic) modeAction_->update(ic);
}

void TextVNEngine::setVietnamese(TextVNState *st, bool on, bool persist) {
    if (on == viEnabled_) return;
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

/* Bảng cài đặt vừa đổi state.json → theo ngay (một stat mỗi lần gọi). */
void TextVNEngine::syncState(TextVNState *st) {
    int enabled = viEnabled_ ? 1 : 0;
    if (lc_state_sync(&stateWatch_, nullptr, &enabled)) {
        baseViEnabled_ = enabled != 0; /* C4: file = nguon cua base */
        setVietnamese(st, enabled != 0, false);
    }
}

void TextVNEngine::clearAssistUI(TextVNState *st) {
    driveOpEmojiInlineHide(st);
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
        lc_key_gate_note_focus(&st->gate, 1, driveNowMs()); /* E264 */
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
void TextVNEngine::endWord(TextVNState *st, const fcitx::InputContextEvent &) {
    if (!st) return;
    /* Từ đang soạn do session chốt / quên (FOCUS_OUT, RESET); adapter chỉ đóng giao diện riêng. */
    clearAssistUI(st);
    hideEmojiUI(st);
}

void TextVNEngine::deactivate(const fcitx::InputMethodEntry &, fcitx::InputContextEvent &event) {
    try {
        auto *st = state(event.inputContext());
        const bool focusOut = event.type() == fcitx::EventType::InputContextFocusOut;
        if (st) {
            if (focusOut) lc_key_gate_note_focus(&st->gate, 0, driveNowMs()); /* E264 */
            /* E253: đổi bộ gõ (`!focusOut`) ⇒ dừng timer và giao hết phím đang giữ vào ô cũ TRƯỚC
             * `lc_drive_reset` để không mất chữ (B2); ô mật khẩu hoặc mất ô nhận thì xoá hẳn.
             * `focusOut` thường giữ hàng đợi để chờ ô chat trả con trỏ (E246). */
            const bool secure =
                st->ic->capabilityFlags().testAny(fcitx::CapabilityFlag::PasswordOrSensitive);
            const lc_gate_action act = lc_key_gate_deactivate_action(
                &st->gate, focusOut ? 0 : 1, st->ic->hasFocus() ? 1 : 0, secure ? 1 : 0);
            if (act == LC_GATE_FLUSH) {
                st->gateTimer.reset();
                if (st->drive.session) gateDrain(st, true);
                lc_key_gate_clear(&st->gate);
            } else if (act == LC_GATE_DROP || (!focusOut && act == LC_GATE_NONE)) {
                st->gateTimer.reset();
                lc_key_gate_clear(&st->gate);
            }
        }
        if (st && st->drive.session) {
            /* SF-15b: như reset(): mất focus bỏ commit của session; đổi bộ gõ ⇒ session chốt từ. */
            st->driveDropCommit = focusOut;
            if (focusOut) {
                (void)lc_drive_focus_out(&st->drive, &st->driveOps);
            } else {
                (void)lc_drive_reset(&st->drive, IME_SRESET_APP, driveNowMs(), &st->driveOps);
            }
            st->driveDropCommit = false;
            st->drivePreedit = false;
            for (auto &t : st->driveTimer) t.reset();
            lc_drive_client_surrounding(&st->drive, nullptr, 0, 0);
            st->driveSurrValid = false;
        }
        endWord(st, event);
        if (st) lc_drive_style_persist(&st->drive); /* G19: hồ sơ học nằm ở engine của session (SF-15c) */
    } catch (...) {
    }
}

/* R2-171: đồng hồ đơn điệu (µs) cho cửa sổ "reset ngay sau Enter". */
static int64_t monotonicUs() {
    return std::chrono::duration_cast<std::chrono::microseconds>(
               std::chrono::steady_clock::now().time_since_epoch())
        .count();
}

/* ---- SF-15b: session điều khiển Fcitx5 (lc_drive — G22) ----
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
    self->driveOpEmojiInlineHide(st);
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
        /* BRAND-1: tên TextVN trên danh sách (bảng do Fcitx5 vẽ, không nhận ảnh). */
        st->ic->inputPanel().setAuxUp(fcitx::Text(LC_BRAND_NAME));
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

/* EMOJI-6c (REVIEW CHAN-2): bảng emoji inline qua CommonCandidateList DỌC native —
 * session đã nuốt ↑↓/Enter/Tab/Esc và phím số nên không xung; click ứng viên => EmojiAccept.
 * Chuỗi vào: "glyph<US>shortcode" cách nhau '<RS>'. */
static constexpr unsigned char EMOJI_INLINE_RS = 0x1E;
static constexpr unsigned char EMOJI_INLINE_US = 0x1F;
static constexpr uint32_t EMOJI_INLINE_MAX = 9;

class DriveEmojiInlineCandidate : public fcitx::CandidateWord {
public:
    DriveEmojiInlineCandidate(std::string label, std::function<void()> onSelect)
        : CandidateWord(fcitx::Text(std::move(label))), onSelect_(std::move(onSelect)) {}
    void select(fcitx::InputContext *) const override {
        if (onSelect_) onSelect_();
    }
private:
    std::function<void()> onSelect_;
};

void TextVNEngine::driveOpEmojiInlineShow(void *ctx, const char *items, size_t len, uint32_t sel) {
    auto *st = static_cast<TextVNState *>(ctx);
    if (!st || !st->ic) return;
    auto *self = static_cast<TextVNEngine *>(st->driveEngine);
    if (!self) return;
    try {
        self->clearAssistUI(st);
        self->hidePreview(st);
        auto candList = std::make_unique<fcitx::CommonCandidateList>();
        candList->setPageSize(EMOJI_INLINE_MAX);
        uint32_t shown = 0;
        size_t i = 0;
        while (i < len && shown < EMOJI_INLINE_MAX) {
            size_t end = i;
            while (end < len && static_cast<unsigned char>(items[end]) != EMOJI_INLINE_RS) end++;
            size_t us = i;
            while (us < end && static_cast<unsigned char>(items[us]) != EMOJI_INLINE_US) us++;
            if (us > i && us < end) {
                const uint32_t index = shown;
                std::string label(items + i, us - i);
                if (end - us - 1 == 0) {
                    /* EMOJI-6f: shortcode rỗng = dòng cuối "Mở bảng emoji đầy đủ" (nhãn chung). */
                    label += "  ";
                    label += TV_UI_EMOJI_INLINE_MORE;
                } else if (items[us + 1] == '\\') {
                    /* MATH-3: nhãn Math (`\alpha`...) không bọc `:...:`. */
                    label += " ";
                    label.append(items + us + 1, end - us - 1);
                } else {
                    label += " :";
                    label.append(items + us + 1, end - us - 1);
                    label += ":";
                }
                candList->append(std::make_unique<DriveEmojiInlineCandidate>(
                    std::move(label), [self, st, index]() {
                        ime_session_event_v1 ev{};
                        ev.abi_version = IME_SESSION_ABI_VERSION;
                        ev.kind = IME_SEV_EMOJI_ACCEPT;
                        ev.arg = index;
                        lc_drive_event(&st->drive, &ev, &st->driveOps);
                        self->driveOpEmojiInlineHide(st);
                    }));
                shown++;
            }
            i = end + 1;
        }
        if (shown == 0) {
            self->driveOpEmojiInlineHide(st);
            return;
        }
        if (sel >= shown) sel = shown - 1;
        candList->setGlobalCursorIndex(static_cast<int>(sel));
        st->ic->inputPanel().setCandidateList(std::move(candList));
        st->ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
        self->emojiInlineShowing_ = true;
    } catch (...) {
    }
}

/* EMOJI-6f: chọn dòng "Mở bảng emoji đầy đủ" ⇒ mở cửa sổ Bảng Emoji (cùng lệnh với mục menu Fcitx5). */
void TextVNEngine::driveOpEmojiOpenBrowser(void *) {
    try {
        launchSettings("--emoji");
    } catch (...) {
    }
}

/* MATH-4 (G8/G22): Ctrl+Alt+V Smart Formula Paste — kiểm bảo mật clipboard, chuyển đổi qua session rồi commit. */
void TextVNEngine::driveOpMathSmartPaste(void *ctx) {
    auto *st = static_cast<TextVNState *>(ctx);
    if (!st || !st->ic) return;
    try {
        char buf[8192];
        size_t len = 0;
        if (lc_drive_smart_paste(&st->drive, buf, sizeof(buf), &len) && len > 0) {
            sendCommit(st, std::string(buf, len));
        }
    } catch (...) {
    }
}

void TextVNEngine::driveOpEmojiInlineHide(void *ctx) {
    auto *st = static_cast<TextVNState *>(ctx);
    if (!st) return;
    auto *self = static_cast<TextVNEngine *>(st->driveEngine);
    if (!self || !self->emojiInlineShowing_) return;
    self->emojiInlineShowing_ = false;
    if (!st->ic || self->assistUiShowing_ || self->previewShowing_) return;
    try {
        st->ic->inputPanel().setCandidateList(nullptr);
        st->ic->inputPanel().setAuxDown(fcitx::Text());
        st->ic->updateUserInterface(fcitx::UserInterfaceComponent::InputPanel);
    } catch (...) {
    }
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

/* Menu đổi chế độ: session chốt từ đang soạn rồi đổi (như phím chuyển); không có session ⇒ chỉ lưu/báo. */
void TextVNEngine::toggleMode(TextVNState *st) {
    const bool on = !viEnabled_;
    if (driveEnsure(st)) {
        editsBegin(st);
        (void)lc_drive_set_vi(&st->drive, on ? 1 : 0, &st->driveOps);
        editsEnd(st);
        driveMode(st, on);
        return;
    }
    setVietnamese(st, on, true);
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
        if (lc_drive_init_from_config_file(&st->drive, lc_drive_caps(1, 1)) == 0) {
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
            st->driveOps.emoji_inline_show = &TextVNEngine::driveOpEmojiInlineShow;
            st->driveOps.emoji_inline_hide = &TextVNEngine::driveOpEmojiInlineHide;
            st->driveOps.emoji_open_browser = &TextVNEngine::driveOpEmojiOpenBrowser;
            st->driveOps.timer_start = &TextVNEngine::driveOpTimerStart;
            st->driveOps.timer_cancel = &TextVNEngine::driveOpTimerCancel;
            st->driveOps.mode = &TextVNEngine::driveOpMode;
            st->driveOps.caret_left = &TextVNEngine::driveOpCaretLeft;
            st->driveOps.math_smart_paste = &TextVNEngine::driveOpMathSmartPaste;
            st->driveVi = viEnabled_;
            (void)lc_drive_set_vi(&st->drive, viEnabled_ ? 1 : 0, nullptr);
            st->driveAssist = assistEnabled_;
            (void)lc_drive_set_assist(&st->drive, assistEnabled_ ? 1 : 0, nullptr); /* E125 */
            lc_log(LC_LOG_INFO, "Fcitx5", "SF-15: session drives");
            driveFocus(st);
        } else {
            lc_log(LC_LOG_ERROR, "Fcitx5", "session init failed; keys pass through (fail-open)");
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
                            IME_CAP_PREEDIT | IME_CAP_SELECTION, driveNowMs(), &st->driveOps);
}

/* Cache surrounding của client đổi (so text + caret với lần trước) ⇒ làm mới mô hình chữ trước caret. */
void TextVNEngine::driveSyncSurrounding(TextVNState *st) {
    if (!st->drive.session || !st->ic) return;
    const bool cap = st->ic->capabilityFlags().test(fcitx::CapabilityFlag::SurroundingText);
    const auto &sur = st->ic->surroundingText();
    if (!cap || !sur.isValid()) {
        if (st->driveSurrValid) {
            st->driveSurrValid = false;
            lc_drive_client_surrounding(&st->drive, nullptr, 0, 0);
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
        lc_drive_client_surrounding(&st->drive, nullptr, 0, 0);
        return;
    }
    const ssize_t bytes = fcitx::utf8::ncharByteLength(text.begin(), cursor);
    if (bytes < 0 || static_cast<size_t>(bytes) > text.size()) {
        lc_drive_client_surrounding(&st->drive, nullptr, 0, 0);
        return;
    }
    const size_t beforeBytes = static_cast<size_t>(bytes);
    if (beforeBytes == 0 || text[beforeBytes - 1] == '\n') {
        lc_key_gate_note_enter_ack(&st->gate); /* E264 (#530): ứng dụng đã xử lý Enter */
    }
    lc_drive_client_surrounding(&st->drive, text.data(), beforeBytes, cursor < chars);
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

/* Nhánh riêng adapter (chưa vào session): Bảng Emoji (P12, Ctrl+Alt+E — tắt trong terminal / ô mật khẩu, E64)
 * và chuyển mã vùng bôi đen (OP-007 · R2-139, Ctrl+Shift+F9). Session đã chốt từ đang soạn trước khi tới đây. */
bool TextVNEngine::adapterHotkeyKey(TextVNState *st, const fcitx::Key &key) {
    const fcitx::KeyStates states = key.states();
    const uint32_t sym = static_cast<uint32_t>(key.sym());
    const bool ctrl = states.test(fcitx::KeyState::Ctrl);
    const bool alt = states.test(fcitx::KeyState::Alt);
    const bool shift = states.test(fcitx::KeyState::Shift);
    const bool super = states.test(fcitx::KeyState::Super);
    hidePreview(st); /* R2-134: bản xem trước chỉ sống tới phím kế tiếp */
    const bool emojiBlocked =
        isTerminalState(st) ||
        st->ic->capabilityFlags().testAny(fcitx::CapabilityFlag::PasswordOrSensitive);
    if (!emojiBlocked && lc_is_emoji_hotkey(sym, ctrl, alt, shift, super)) {
        clearAssistUI(st);
        if (st->emoji.active) {
            hideEmojiUI(st);
        } else {
            lc_emoji_open(&st->emoji, st->inst);
            renderEmojiUI(st);
        }
        return true;
    }
    if (st->emoji.active) {
        if (fcitxMods(states) & (IME_MOD_CTRL | IME_MOD_ALT | IME_MOD_SUPER | IME_MOD_META)) {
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
        const int res = lc_emoji_handle_key(&st->emoji, st->inst, evk, ech, shift ? 1 : 0, glyph,
                                            sizeof(glyph));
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
    /* Chỉ nuốt phím khi đã chạy đường convert/selection-check tới cùng; còn lại tới app. */
    if (lc_is_transcode_hotkey(sym, ctrl, alt, shift, super)) return performSelectionConvert(st);
    if (lc_is_selection_check_hotkey(sym, ctrl, alt, shift, super)) {
        return performSelectionCheck(st, assistEnabled_);
    }
    return false;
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
        /* Nhánh riêng adapter (chưa vào session): Bảng Emoji + chuyển mã / kiểm tra vùng bôi đen. */
        if (st->emoji.active ||
            (!secure && !isTerminalState(st) && lc_is_emoji_hotkey(sym, ctrl, alt, shift, super)) ||
            lc_is_transcode_hotkey(sym, ctrl, alt, shift, super) ||
            (assistEnabled_ && st->config.assist_mode != LC_ASSIST_MODE_OFF &&
             lc_is_selection_check_hotkey(sym, ctrl, alt, shift, super))) {
            driveEndComposition(st);
            return adapterHotkeyKey(st, key);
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
        if (st && st->drive.session) {
            /* SF-15b: mất focus ⇒ core đã chốt preedit (bỏ commit của session); reset toolkit ⇒ session
             * chốt từ (core không chốt) — R2-171 do session tự quyết. */
            const bool focusOut = event.type() == fcitx::EventType::InputContextFocusOut;
            st->driveDropCommit = focusOut;
            if (focusOut) {
                (void)lc_drive_focus_out(&st->drive, &st->driveOps);
                lc_drive_client_surrounding(&st->drive, nullptr, 0, 0);
                st->driveSurrValid = false;
            } else {
                (void)lc_drive_reset(&st->drive, IME_SRESET_TOOLKIT, driveNowMs(), &st->driveOps);
            }
            st->driveDropCommit = false;
            st->drivePreedit = false;
        }
        endWord(st, event);
    } catch (...) {
    }
}

bool TextVNEngine::processKeyNow(TextVNState *st, const fcitx::Key &key, fcitx::KeyStates rawStates,
                                 bool isRelease) {
    /* R2-165: mọi xoá/commit của phím gom thành một lô. */
    editsBegin(st);
    bool driven = false;
    try {
        driven = driveKey(st, key, rawStates, isRelease);
    } catch (...) {
    }
    editsEnd(st);
    if (!driven && !isRelease && fcitxModifierKind(key.sym()) == LC_MOD_NONE) {
        lc_key_gate_forwarded(&st->gate, static_cast<uint32_t>(key.sym()), driveNowMs());
        if (st->ic->capabilityFlags().test(fcitx::CapabilityFlag::SurroundingText)) {
            lc_key_gate_expect_enter_ack(&st->gate); /* E264 (#530) */
        }
    }
    return driven;
}

/* ---- E246: giữ thứ tự với phím module GTK gửi lại (lc_key_gate.h) ---- */

/* Phím này mở một từ đang soạn (chữ hiện ngay, không qua hàng đợi phím của ứng dụng). */
bool TextVNEngine::gateOpensWord(TextVNState *st, const fcitx::Key &key) {
    if (!viEnabled_ || st->drivePreedit || st->emoji.active || assistUiShowing_) return false;
    if (st->ic->capabilityFlags().testAny(fcitx::CapabilityFlag::PasswordOrSensitive)) return false;
    if (fcitxMods(key.states()) & (IME_MOD_CTRL | IME_MOD_ALT | IME_MOD_SUPER | IME_MOD_META)) return false;
    uint32_t vk = 0, ch = 0;
    mapFcitxKey(key, &vk, &ch);
    return ch > 0x20u;
}

void TextVNEngine::gateArm(TextVNState *st) {
    if (st->gate.count == 0) return;
    const uint64_t due = fcitx::now(CLOCK_MONOTONIC) +
                         1000ULL * lc_key_gate_wait_ms(&st->gate, st->ic->hasFocus() ? 1 : 0, driveNowMs());
    if (st->gateTimer) {
        /* Hẹn lại cùng một nguồn: callback đang chạy không được huỷ chính nó. */
        st->gateTimer->setTime(due);
        st->gateTimer->setOneShot();
        return;
    }
    st->gateTimer = instance_->eventLoop().addTimeEvent(CLOCK_MONOTONIC, due, 0,
                                                        [this, st](fcitx::EventSourceTime *, uint64_t) {
                                                            try {
                                                                gateFire(st);
                                                            } catch (...) {
                                                            }
                                                            return true;
                                                        });
}

/* Giao lại các phím đang giữ; phím bộ gõ không nhận thì gửi cho ứng dụng (nhấn + nhả, keycode thật). `all` = false: dừng sau
 * một phím như vậy, phần còn lại chờ nhịp kế vì phím đó cũng đi đường gửi lại. */
void TextVNEngine::gateDrain(TextVNState *st, bool all) {
    lc_gate_key k;
    while (lc_key_gate_pop(&st->gate, &k)) {
        const fcitx::Key raw(static_cast<fcitx::KeySym>(k.sym), fcitx::KeyStates(k.state), static_cast<int>(k.code));
        if (processKeyNow(st, raw.normalize(), raw.states(), false)) continue;
        st->ic->forwardKey(raw, false);
        st->ic->forwardKey(raw, true);
        if (!all) break;
    }
}

void TextVNEngine::gateFire(TextVNState *st) {
    /* E264 (#530): Fcitx5 cập nhật ic->surroundingText() bất đồng bộ mà không gọi keyEvent khi đang
     * giữ phím ⇒ đồng bộ trước mỗi nhịp poll để nhận ngay ack Enter (ô trống/`\n`) như IBus. */
    driveSyncSurrounding(st);
    const int focused = st->ic->hasFocus() ? 1 : 0;
    const int secure =
        st->ic->capabilityFlags().testAny(fcitx::CapabilityFlag::PasswordOrSensitive) ? 1 : 0;
    switch (lc_key_gate_fire_action(&st->gate, focused, secure, driveNowMs())) {
    case LC_GATE_DROP:
        lc_key_gate_clear(&st->gate); /* không ô nào nhận, hoặc con trỏ đã sang ô mật khẩu */
        break;
    case LC_GATE_DRAIN:
        gateDrain(st, false);
        break;
    case LC_GATE_WAIT:
    case LC_GATE_NONE:
    case LC_GATE_FLUSH:
        break;
    }
    gateArm(st);
}

void TextVNEngine::keyEvent(const fcitx::InputMethodEntry &, fcitx::KeyEvent &keyEvent) {
    try {
        auto *st = state(keyEvent.inputContext());
        if (!st) return;
        /* SF-23a: session điều khiển mọi phím; không dựng được ⇒ phím đi thẳng app (fail-open). */
        if (!driveEnsure(st)) return;
        const fcitx::Key key = keyEvent.key();
        const fcitx::Key raw = keyEvent.rawKey();
        if (!keyEvent.isRelease() && fcitxModifierKind(key.sym()) == LC_MOD_NONE &&
            lc_key_gate_should_hold(&st->gate, gateOpensWord(st, key) ? 1 : 0, driveNowMs())) {
            /* Giữ phím GỐC: Fcitx5 chuẩn hoá lại khi giao, ứng dụng nhận đúng cờ nếu phím được gửi tiếp. */
            const lc_gate_key held = {static_cast<uint32_t>(raw.sym()), static_cast<uint32_t>(raw.code()),
                                      static_cast<uint32_t>(raw.states().toInteger())};
            if (lc_key_gate_push(&st->gate, held)) {
                if (st->gate.count == 1) gateArm(st);
                keyEvent.filterAndAccept();
                return;
            }
            gateDrain(st, true); /* đầy: giao hết ngay, không mất phím */
        }
        if (processKeyNow(st, key, raw.states(), keyEvent.isRelease())) keyEvent.filterAndAccept();
    } catch (...) {
        /* S4: fail-open — không bao giờ làm sập tiến trình fcitx5. */
    }
}

fcitx::AddonInstance *TextVNEngineFactory::create(fcitx::AddonManager *manager) {
    return new TextVNEngine(manager->instance());
}

} // namespace textvn
