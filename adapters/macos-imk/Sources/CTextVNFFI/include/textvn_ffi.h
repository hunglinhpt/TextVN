/* textvn_ffi.h — TextVN engine C ABI v1
 * SPDX-License-Identifier: GPL-3.0-or-later
 *
 * NGUỒN SỰ THẬT: docs/10-shared/P0-2-engine-ffi-contract.md §1.
 * Sau này do `cargo xtask cbindgen` regenerate (P0-1 §3) — hiện file này là
 * bản chép tay đã review; CI test `abi_size` đối chiếu (P0-2 §6).
 */
#ifndef TEXTVN_FFI_H
#define TEXTVN_FFI_H
#include <stdint.h>
#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

#define IME_ABI_VERSION      1u
#define IME_MAX_TEXT         64      /* UTF-32 code points */
#define IME_MAX_SUGGEST      8

/* ---- error codes ---- */
#define IME_OK                0
#define IME_ERR_INVALID_ARG  -1
#define IME_ERR_CONFIG       -2
#define IME_ERR_ABI          -3
#define IME_ERR_INTERNAL     -4      /* đã nuốt panic; engine ở trạng thái fail-open */
#define IME_ERR_STALE_SELECTION -6   /* SEL-5 (D12): vùng chọn đổi lúc xem trước ⇒ huỷ áp */

/* ---- action ---- */
#define IME_ACTION_PASS     0u  /* không biến đổi: cho app xử lý phím bình thường      */
#define IME_ACTION_REPLACE  1u  /* xóa delete_count ký tự trước con trỏ, chèn insert[] */
#define IME_ACTION_COMMIT   2u  /* giữ nguyên preedit hiển thị, chèn insert[] và đóng  */
#define IME_ACTION_RESTORE  3u  /* gỡ biến đổi trước đó (auto-restore tiếng Anh)       */

/* ---- result flags ---- */
#define IME_FLAG_CONSUMED   0x1u  /* phím đã bị engine nuốt (adapter không forward)   */
#define IME_FLAG_WORD_END   0x2u  /* sau action này là ranh giới từ (macro/space...)  */
#define IME_FLAG_ERROR      0x4u  /* engine gặp lỗi → adapter nên treat như PASS      */
#define IME_FLAG_SUGGEST    0x8u  /* có gợi ý sẵn (chỉ khi feature "suggest" bật)     */

/* ---- assist constants (P4-0 §4 / §5) ---- */
#define IME_ASSIST_KIND_DUPLICATE_WORD     1u
#define IME_ASSIST_KIND_SPACE_BEFORE_PUNCT 2u
#define IME_ASSIST_KIND_SPACE_AFTER_PUNCT  3u
#define IME_ASSIST_KIND_DOUBLE_SPACE       4u
#define IME_ASSIST_KIND_LOWERCASE_SENTENCE 5u
#define IME_ASSIST_KIND_DIACRITIC_TYPO     6u
#define IME_ASSIST_KIND_SENTENCE_REPEAT    7u
#define IME_ASSIST_KIND_DOUBLE_NEGATIVE   8u
#define IME_ASSIST_KIND_COMMA_AT_END      9u
#define IME_ASSIST_KIND_SPELLING         10u
#define IME_ASSIST_KIND_ARTICLE_AN      11u
/* EN vòng 36: cặp từ dễ nhầm + đại từ "i" thường (en_confusions.rs). */
#define IME_ASSIST_KIND_WORD_CONFUSION  12u
#define IME_ASSIST_KIND_LOWERCASE_PRONOUN 13u
/* Vòng 45 (đề xuất persona): định dạng vô lý — suggestion-only. */
#define IME_ASSIST_KIND_INVALID_DATE    14u
#define IME_ASSIST_KIND_INVALID_MONEY   15u

#define IME_MAX_ASSIST_ISSUES              8
#define IME_MAX_ASSIST_MSG                 128
#define IME_MAX_ASSIST_SUGGEST             64
#define IME_MAX_SENTENCE_FIX_CHARS         1024

#define IME_ASSIST_TRIGGER_NONE            0u
#define IME_ASSIST_TRIGGER_WORD            1u
#define IME_ASSIST_TRIGGER_SENTENCE        2u

/* ---- key mods ---- */
#define IME_MOD_SHIFT 0x1u
#define IME_MOD_CTRL  0x2u
#define IME_MOD_ALT   0x4u
#define IME_MOD_SUPER 0x8u
#define IME_MOD_META  0x10u   /* macOS Cmd */
#define IME_MOD_CAPS  0x20u
#define IME_MOD_FN    0x40u

/* ---- field roles (adapter điền từ OS API: UIA / AX / AT-SPI) ---- */
#define IME_FIELD_UNKNOWN    0u
#define IME_FIELD_BODY       1u   /* vùng soạn thảo thông thường                     */
#define IME_FIELD_EDITBOX    2u   /* ô input đơn dòng                                 */
#define IME_FIELD_ADDRESS_BAR 3u  /* thanh địa chỉ / combo có autocomplete           */
#define IME_FIELD_SEARCH     4u   /* ô tìm kiếm có gợi ý                              */
#define IME_FIELD_COMBO      5u   /* combobox / dropdown                              */
#define IME_FIELD_CANDIDATE  6u   /* ô gợi ý của chính app (Excel cell, IDE complete) */
#define IME_FIELD_TEXTAREA   7u
#define IME_FIELD_WEB        8u   /* contenteditable trong browser                    */
#define IME_FIELD_TERMINAL   9u
#define IME_FIELD_SECURE     10u  /* mật khẩu → engine PHẢI PASS ngay                 */

/* ---- adapter capabilities (adapter điền trước khi resolve strategy) ---- */
#define IME_CAP_PREEDIT     0x1u  /* adapter có hiển thị preedit/gạch chân được        */
#define IME_CAP_SELECTION   0x2u  /* adapter chọn/xoá vùng được (Shift+Left...)        */
#define IME_CAP_FIELD_DETECT 0x4u /* adapter detect được field_role (UIA/AX/AT-SPI)    */
#define IME_CAP_INJECT_VK   0x8u  /* adapter gửi được VK thật (không chỉ Unicode)      */

/* ---- strategy ids (dùng cho ime_context.hint; JSON side dùng tên chuỗi) ---- */
#define IME_STRATEGY_PREEDIT           0u  /* TSF composition / IBus preedit             */
#define IME_STRATEGY_BACKSPACE_TYPE    1u  /* xóa bằng Backspace rồi gõ lại              */
#define IME_STRATEGY_SELECTION_REPLACE 2u  /* Shift+Left×n rồi chèn (field autocomplete)  */
#define IME_STRATEGY_FORWARD_AS_COMMIT 3u  /* gõ thẳng, không xóa (terminal)             */
#define IME_STRATEGY_PASSTHROUGH       4u  /* bỏ qua hoàn toàn                           */
/* hint == -1  =>  để engine tự resolve (xem P0-3 §3.1) */

/* ---- structs ---- */
typedef struct ime_instance ime_instance;   /* opaque */

typedef struct ime_key {
  uint32_t abi_version;   /* = IME_ABI_VERSION                                        */
  uint32_t vk;            /* virtual key đã normalize (Win VK / mac keycode / keysym) */
  uint32_t ch;            /* ký tự Unicode sau layout; 0 nếu không sinh ký tự          */
  uint32_t mods;          /* IME_MOD_*                                                 */
  uint8_t  key_down;      /* 1 = down, 0 = up                                          */
  uint8_t  is_repeat;
  uint8_t  is_injected;   /* adapter tự bơm phím này trước đó → engine BỎ QUA (chống loop) */
  uint8_t  _reserved;
} ime_key_v1;             /* 20 bytes */

typedef struct ime_context {
  uint32_t     abi_version;
  uint32_t     enabled;          /* 1 = đang ở chế độ tiếng Việt cho context này      */
  uint32_t     secure;           /* 1 => engine trả PASS bất kể enabled              */
  uint32_t     field_role;       /* IME_FIELD_*                                       */
  uint32_t     caps;             /* IME_CAP_* mà adapter hỗ trợ                       */
  /* từ đây chứa con trỏ → kích thước struct PHỤ THUỘC platform (x86/x64),
   * KHÔNG assert size; chỉ 2 struct không chứa con trỏ được enforce:
   * ime_key_v1 (20) và ime_result_v1 (532). */
  const char  *app_id;           /* UTF-8, 0-terminated: "chrome.exe"/"com.google.Chrome"/class */
  const char  *element_name;     /* UTF-8 hoặc NULL — tên element (dùng để detect role) */
  int64_t      hint;             /* strategy adapter gợi ý: 0..4 (Preedit..Passthrough),
                                    -1 = để engine tự resolve theo §P0-3 */
} ime_context_v1;

typedef struct ime_result {
  uint32_t abi_version;
  uint32_t action;               /* IME_ACTION_*                                      */
  uint16_t delete_count;          /* số ký tự phía TRƯỚC con trỏ cần xóa              */
  uint16_t insert_len;
  uint16_t preedit_len;          /* preedit cần hiển thị (0 nếu adapter không preedit) */
  uint16_t cursor_left;          /* số bước dịch con trỏ sang trái sau chèn (Math)    */
  uint32_t flags;                /* IME_FLAG_*                                        */
  uint32_t insert[IME_MAX_TEXT]; /* UTF-32                                             */
  uint32_t preedit[IME_MAX_TEXT];/* UTF-32                                             */
} ime_result_v1;                 /* sizeof == 532 (CI enforce) */

typedef struct ime_suggest {     /* feature "suggest" — nếu adapter không dùng: truyền NULL */
  uint32_t abi_version;
  uint32_t count;                                   /* 0..IME_MAX_SUGGEST */
  uint32_t lens[IME_MAX_SUGGEST];
  uint32_t items[IME_MAX_SUGGEST][IME_MAX_TEXT];    /* UTF-32, 0-terminated */
} ime_suggest_v1;

typedef struct ime_assist_issue {
  uint32_t kind;                                    /* IME_ASSIST_KIND_* */
  uint32_t start;                                   /* offset ký tự Unicode bắt đầu (inclusive) */
  uint32_t end;                                     /* offset ký tự Unicode kết thúc (exclusive) */
  uint32_t auto_fixable;                            /* 1 = có thể tự sửa, 0 = chỉ gợi ý */
  uint32_t confidence;                              /* 0..100 (D28) */
  char     message[IME_MAX_ASSIST_MSG];             /* UTF-8, 0-terminated */
  uint32_t suggest_len;                             /* độ dài UTF-8 của gợi ý đầu */
  char     suggest[IME_MAX_ASSIST_SUGGEST];         /* UTF-8, 0-terminated */
} ime_assist_issue_v1;

/*
 * ime_assist_result_v1:
 * Caller-owned, value-only result buffer for assist inspections.
 * Ownership: Allocated and managed entirely by caller (stack or heap).
 * Lifetime: Engine never retains pointers to this struct or its contents.
 * Capacity: Capped at IME_MAX_ASSIST_ISSUES (8) issues. Extra issues beyond
 *           capacity are dropped safely.
 */
typedef struct ime_assist_result {
  uint32_t            abi_version;                  /* = IME_ABI_VERSION */
  uint32_t            count;                        /* 0..IME_MAX_ASSIST_ISSUES */
  ime_assist_issue_v1 issues[IME_MAX_ASSIST_ISSUES];
} ime_assist_result_v1;

typedef struct ime_assist_plan {
  uint32_t abi_version;
  uint32_t fixed_count;
  uint32_t delete_from;    /* vị trí char bắt đầu xóa */
  uint32_t delete_chars;   /* số ký tự char cần xóa */
  uint32_t delete_glyphs;  /* số glyph cần xóa lùi (surrounding text) */
  char     replacement[IME_MAX_SENTENCE_FIX_CHARS];   /* chuỗi UTF-8 thay thế */
  char     original_tail[IME_MAX_SENTENCE_FIX_CHARS]; /* chuỗi UTF-8 đuôi câu cũ */
} ime_assist_plan_v1;

typedef struct ime_os_spell {
  uint32_t abi_version;                                     /* = IME_ABI_VERSION */
  int32_t  (*contains)(void *ctx, const char *word, uint32_t byte_len);  /* 1 = dung, 0 = sai, -1 = khong ro / fail-open */
  uint32_t (*suggest)(void *ctx, const char *word, uint32_t byte_len,
                      char *out, uint32_t out_len, uint32_t limit);       /* tra so goi y NUL-separated ghi vao out */
  void     *ctx;
} ime_os_spell_v1;

/* ---- API ---- */
uint32_t     ime_abi_version(void);                     /* luôn IME_ABI_VERSION của lib */
/* config sai schema: VẪN tạo instance với config mặc định, trả IME_ERR_CONFIG (non-fatal)
 * và ghi chi tiết (không chứa text người dùng) vào ime_last_error(). *out luôn được set. */
int32_t      ime_instance_new(const uint8_t *config_utf8, size_t len, ime_instance **out);
void         ime_instance_free(ime_instance *inst);
int32_t      ime_set_context(ime_instance *inst, const ime_context_v1 *ctx);
int32_t      ime_key(ime_instance *inst, const ime_key_v1 *k, ime_result_v1 *out);
int32_t      ime_reset(ime_instance *inst);             /* xóa buffer (word boundary/focus change) */
/* R2-131: ime_reset + ghi nhận utf8 (câu trợ lý vừa sửa, đã nằm trước con
 * trỏ) làm đuôi buffer câu — dự đoán tiếp theo ngữ cảnh. NULL ⇒ chỉ reset. */
int32_t      ime_reset_with_tail(ime_instance *inst, const char *utf8, size_t len);
/* P6-11 · R2-134: ghost text — phần chữ Tab SẼ nối thêm sau con trỏ (UTF-8 + NUL,
 * tối đa cap byte). Trả số byte (0 = không có gợi ý); không đổi trạng thái engine. */
int32_t      ime_peek_completion(const ime_instance *inst, char *out, size_t cap);
/* EMOJI-5c: hint emoji "hien thi them" ben canh chu mo (KHONG phai chu Tab se noi).
 * Ghi glyph UTF-8 + NUL vao out (cap byte). Tra so byte da ghi; 0 = khong co hint. */
int32_t      ime_emoji_ghost_hint(const ime_instance *inst, char *out, size_t cap);

/* OP-007b · R2-139: chuyển đổi vùng bôi đen (chữ lạ do đọc nhầm UTF-8, bảng mã cũ →
 * bảng mã đang dùng, chữ ASCII gõ nhầm chế độ E → gõ lại theo kiểu gõ). UTF-8 vào/ra
 * (+ NUL, tối đa cap byte). Trả số byte; 0 = không đổi gì. */
int32_t      ime_convert_selection(const ime_instance *inst, const char *text_utf8, size_t len,
                                   char *out, size_t cap);
int32_t      ime_reload_config(ime_instance *inst, const uint8_t *cfg, size_t len);
/* ENT-POLICY-1: các khoá cấu hình bị chính sách quản trị toàn máy khoá, dạng đường chấm
 * ("method", "style_profile.enabled"), cách nhau '\n' (+ NUL, tối đa cap byte). Trả số byte;
 * 0 = máy không có chính sách khoá; IME_ERR_INVALID_ARG khi out NULL/cap 0 hoặc không đủ chỗ.
 * Bảng cài đặt làm mờ mục tương ứng (bộ gõ luôn áp chính sách khi nạp cấu hình). */
int32_t      ime_policy_locked_keys(char *out, size_t cap);
/* ENT-POLICY-1: 1 nếu khoá cấu hình `key` ("assist.mode") bị chính sách quản trị khoá (kể cả khoá cả
 * nhánh cha), 0 nếu không, IME_ERR_INVALID_ARG khi key NULL/không phải UTF-8. */
int32_t      ime_policy_is_locked(const char *key);
/* ENT-POLICY-1: JSON cấu hình để bảng cài đặt HIỂN THỊ = JSON người dùng (cfg, len byte) + giá trị bị
 * chính sách khoá, giữ nguyên khoá riêng của OS. UTF-8 + NUL vào out (tối đa cap byte); trả số byte,
 * IME_ERR_INVALID_ARG khi đối số rỗng/không phải UTF-8/không đủ chỗ (cấp cap >= len + 65536). */
int32_t      ime_policy_display_json(const uint8_t *cfg, size_t len, char *out, size_t cap);
/* DIAG-110: tóm tắt chẩn đoán dùng chung (JSON UTF-8 + NUL vào out, tối đa cap byte): tình trạng config.json,
 * chính sách quản trị, số bản ghi panic. Trả số byte; IME_ERR_INVALID_ARG khi out NULL / cap 0 / thiếu chỗ
 * (cấp cap >= 8192). Không chứa nội dung người dùng (G8). */
int32_t      ime_diag_summary_json(char *out, size_t cap);
/* U-7: kiểm MỘT mục gõ tắt (trigger đã trim, expand đã bỏ escape; UTF-8, độ dài tính bằng byte; độ dài 0 cho phép
 * con trỏ NULL) bằng đúng luật của lõi. 0 = hợp lệ; 2..6 = mã lỗi ổn định (2 chưa có gõ tắt, 3 gõ tắt có khoảng trắng,
 * 4 gõ tắt dài quá, 5 chưa có nội dung, 6 nội dung dài quá); IME_ERR_INVALID_ARG khi con trỏ NULL với độ dài > 0 /
 * không phải UTF-8. */
int32_t      ime_macro_validate(const uint8_t *trigger, size_t trigger_len,
                                const uint8_t *expand, size_t expand_len);
/* U-7: câu báo lỗi tiếng Việt cho mã của ime_macro_validate (dạng nhập từng mục), UTF-8 + NUL vào out (tối đa cap
 * byte). Trả số byte (không tính NUL); IME_ERR_INVALID_ARG khi out NULL / cap 0 / thiếu chỗ / mã không có. */
int32_t      ime_macro_error_message(int32_t code, char *out, size_t cap);
/* AUDIT-110: ghi config.json tại path (UTF-8, path_len byte) CHỈ với các khoá đổi từ old_json sang new_json
 * (JSON đầy đủ do UI dựng) — giữ khoá người dùng chưa đặt trống để "mặc định của công ty" còn áp được.
 * IME_OK / IME_ERR_INVALID_ARG (NULL, không UTF-8, JSON hỏng) / IME_ERR_CONFIG (sai schema, tệp giữ nguyên) /
 * IME_ERR_INTERNAL (lỗi ghi). */
int32_t      ime_config_write_changes(const uint8_t *path, size_t path_len,
                                      const uint8_t *old_json, size_t old_len,
                                      const uint8_t *new_json, size_t new_len);
/* U-10 (E165): nút "Mặc định" — nạp config.json tại path (UTF-8, path_len byte), XOÁ mọi khoá tuỳ chọn (giữ gõ tắt,
 * emoji, từ tiếng Anh, dữ liệu tự học, khoá lạ) rồi ghi nguyên tử; không ghi giá trị mặc định sản phẩm để "mặc định
 * của công ty" còn áp được. IME_OK / IME_ERR_INVALID_ARG (NULL, không UTF-8) / IME_ERR_INTERNAL (lỗi ghi). */
int32_t      ime_config_reset_keys(const uint8_t *path, size_t path_len);
int32_t      ime_suggest(ime_instance *inst, const uint32_t *word, uint32_t word_len,
                         ime_suggest_v1 *out);          /* trả IME_ERR_INTERNAL nếu feature tắt */
/* Chỉ trả IME_OK khi Ed25519 hợp lệ với data/preset.pub của release. Bản chưa
 * provision public key sẽ từ chối (IME_ERR_INTERNAL), không được fail-open. */
int32_t      ime_appdb_verify(const uint8_t *json, size_t json_len,
                              const uint8_t *sig, size_t sig_len);
/* Resolver dùng chung cho adapter không phải Rust. appdb_utf8=NULL,len=0 nghĩa
 * là không preset; mọi lỗi vẫn đặt *out_strategy=IME_STRATEGY_PASSTHROUGH. */
int32_t      ime_strategy_resolve(const ime_context_v1 *ctx,
                                  const uint8_t *appdb_utf8, size_t len,
                                  int64_t *out_strategy);
const char  *ime_last_error(const ime_instance *inst);  /* UTF-8, hợp lệ đến lần gọi kế tiếp
                                                           trên CÙNG instance; không chứa text
                                                           người dùng */
/* ---- Assist API (P4-2 · D23) ---- */
uint32_t     ime_assist_trigger_kind(uint32_t ch);      /* NONE(0), WORD(1), SENTENCE(2) */
int32_t      ime_assist_check(const char *text_utf8, size_t len,
                              ime_assist_result_v1 *out);
int32_t      ime_assist_check_instance(ime_instance *inst,
                                       ime_assist_result_v1 *out);
/* SF-10 mục 2b-1: kiểm câu + luật lọc MỘT nguồn (`textvn_session::assist`). Loại kiểm: TRIGGER (≥ 3 từ),
 * ON_DEMAND (Ctrl+Space: ≥ 1 từ, câu dở ở dấu phẩy ⇒ bỏ "dấu phẩy cuối câu"), FRAGMENT (vùng bôi đen:
 * ≥ 1 từ, bỏ L6 tại 0); D16: auto_capitalize ⇒ bỏ L6. ime_assist_filter_result lọc TẠI CHỖ (sentence
 * NULL ⇒ không xét số từ/dấu phẩy), trả số lỗi còn lại; ime_assist_check_instance_ex = kiểm instance
 * (đuôi 256 ký tự, provider + cặp cá nhân) + lọc. */
#define IME_ACHECK_TRIGGER   0u
#define IME_ACHECK_ON_DEMAND 1u
#define IME_ACHECK_FRAGMENT  2u
#define IME_ACHECK_IDLE      3u  /* E112: dừng gõ — ≥ 3 từ (D11) + bỏ dấu phẩy treo (R2-154) */
int32_t      ime_assist_filter_result(const char *sentence, size_t len, uint32_t kind,
                                      int32_t auto_capitalize, ime_assist_result_v1 *result);
int32_t      ime_assist_check_instance_ex(ime_instance *inst, uint32_t kind, int32_t auto_capitalize,
                                          ime_assist_result_v1 *out);
int32_t      ime_assist_sentence_tail(const ime_instance *inst, size_t max_chars,
                                      char *out_buf, size_t buf_len,
                                      size_t *out_len);
int32_t      ime_assist_glyph_len(const ime_instance *inst,
                                  const char *text_utf8, size_t len,
                                  size_t *out_glyphs);
int32_t      ime_assist_set_spell_provider(ime_instance *inst,
                                           const ime_os_spell_v1 *provider);
/* Kiểm tra câu ở dạng UTF-16 (D29 — biên chuẩn TSF/AX/NSString): trả về SỐ ISSUE
 * (≥0) đã ghi vào *out; mã IME_ERR_* (âm) chỉ cho lỗi caller (NULL/ABI — P0-2 §0).
 * Lỗi dữ liệu (UTF-16 lệch, panic) → fail-open: 0 issue, không panic. Không log câu (S2). */
int32_t      ime_assist_check_v1(const uint16_t *text_utf16, int32_t len,
                                 ime_assist_result_v1 *out);
/* D39 (P4-10 §5.2): như ime_assist_check_v1 + provider từ điển OS tùy chọn
 * (ime_os_spell_v1, xem ime_assist_set_spell_provider). provider == NULL
 * làm việc đúng như ime_assist_check_v1; ABI lệch = IME_ERR_ABI. */
int32_t      ime_assist_check_v1_with(const uint16_t *text_utf16, int32_t len,
                                 const ime_os_spell_v1 *provider,
                                 ime_assist_result_v1 *out);
/* Lấy phần đuôi câu của text_utf16, tối đa `max_chars` ký tự Unicode (D27/D29),
 * ghi dạng UTF-16 kèm NUL kết thúc vào out_utf16 (cap = out_cap code unit).
 * Trả về số code unit đã ghi (không tính NUL); lỗi caller = IME_ERR_*; lỗi dữ
 * liệu/panic → 0 (fail-open). Cắt luôn tại ranh giới char, không chẻ surrogate. */
int32_t      ime_assist_sentence_tail_v1(const uint16_t *text_utf16, int32_t len,
                                         int32_t max_chars,
                                         uint16_t *out_utf16, int32_t out_cap);
int32_t      ime_assist_plan_sentence_fix(const ime_instance *inst,
                                          const char *sentence_utf8,
                                          const ime_assist_result_v1 *result,
                                          ime_assist_plan_v1 *out_plan);
/* R2-131: như ime_assist_plan_sentence_fix kèm flags. IME_ASSIST_PLAN_EXPLICIT
 * = hành động người dùng chủ động (nút "Sửa tất cả", phím tắt, chọn một gợi ý):
 * gồm cả lỗi chính tả có gợi ý và dấu phẩy cuối câu (Mode 2 tự sửa: flags = 0). */
#define IME_ASSIST_PLAN_EXPLICIT 1u
int32_t      ime_assist_plan_sentence_fix_ex(const ime_instance *inst,
                                             const char *sentence_utf8,
                                             const ime_assist_result_v1 *result,
                                             uint32_t flags,
                                             ime_assist_plan_v1 *out_plan);
/* P7 (vòng 54) — User Style Profile (OPT-IN, G8: chỉ từ + cặp sai→đúng +
 * count; KHÔNG nội dung câu/phím). Học: ghi cặp user CHẤP NHẬN vào pending
 * (validate 2..=32 ký tự alphabetic/space; sai = IME_ERR_INVALID_ARG).
 * Drain: trả JSON {"words":[{word,count}..],"corrections":[{from,to,count}..]}
 * hoặc "{}" rồi XÓA phần vừa xuất (phần vượt trần ở lại lượt sau) — adapter gọi định kỳ. */
int32_t      ime_style_note_correction(ime_instance *inst,
                                       const uint8_t *from_utf8, size_t from_len,
                                       const uint8_t *to_utf8, size_t to_len);
int32_t      ime_style_profile_drain(ime_instance *inst,
                                     uint8_t *out_buf, size_t buf_len,
                                     size_t *out_len);
/* SEL-5b (G19a) — nơi KHÔNG có engine (app macOS, Services menu) cộng n lỗi vừa sửa qua kiểm tra vùng
 * chọn vào style_profile.rsi.sel_fixes của config.json ở path_utf8: đọc bản trên đĩa, gộp bằng cùng
 * luật drain của engine, ghi nguyên tử. n = 0 / chưa có config / tự học tắt ⇒ IME_OK, không ghi. */
int32_t      ime_style_add_sel_fixes(const uint8_t *path_utf8, size_t path_len, uint64_t n);
/* R2-152 — lưu pending vào file config.json (macOS/Linux, không có tray): ghi nguyên tử,
 * 0600; pending chỉ xoá sau khi ghi xong. Không có gì để lưu cũng trả IME_OK. */
int32_t      ime_style_profile_persist(ime_instance *inst,
                                       const uint8_t *path_utf8, size_t path_len);
/* P12 — Emoji Picker nhẹ (danh mục ~280 emoji OS/Teams/iOS, tìm kiếm VI/EN không dấu,
 * MRU 32 phần tử + Dream RSI). Ghi các dòng UTF-8 `glyph\tshortcode\tcategory\n` NUL-terminated.
 * `inst` có thể NULL (không dùng MRU); `query_utf8` có thể NULL khi `query_len == 0`. */
int32_t      ime_emoji_search(const ime_instance *inst,
                              const uint8_t *query_utf8, size_t query_len,
                              uint8_t category, uint32_t limit,
                              uint8_t *out_buf, size_t buf_len,
                              size_t *out_len);
int32_t      ime_emoji_record_use(ime_instance *inst,
                                  const uint8_t *glyph_utf8, size_t glyph_len);
/* ---- SF-1b (P0-6 §4) — session nghiệp vụ dùng chung 3 OS (`textvn-session`) ----
 * Không callback, không cấp phát chéo: adapter cấp ime_session_out_v1 (stack), session ghi vào.
 * Tràn IME_SESSION_MAX_CMDS/ARENA (LOOP-5e): bỏ dần lệnh không thiết yếu (IPC → ASSIST_SHOW → GHOST) rồi
 * trả IME_OK; chỉ khi lệnh thiết yếu cũng không vừa (hoặc lỗi nội bộ) ⇒ IME_ERR_BUFFER/IME_ERR_INTERNAL,
 * out->count = 0, session được reset (adapter coi như ForwardKey). Chữ (preedit/commit/ghost/JSON IPC/mục trợ lý "text\treplace"
 * cách nhau '\n') nằm ở arena[text_off .. text_off+text_len], UTF-8, không NUL. */
#define IME_SESSION_ABI_VERSION 1u
#define IME_SESSION_MAX_CMDS 16
#define IME_SESSION_ARENA 2048
#define IME_ERR_BUFFER       -5      /* SF-1b/LOOP-5e: lệnh thiết yếu không vừa ime_session_out_v1; session đã reset */

/* Caps (bit) */
#define IME_SCAP_PREEDIT            0x01u
#define IME_SCAP_SURROUNDING_TEXT   0x02u
#define IME_SCAP_DELETE_SURROUNDING 0x04u
#define IME_SCAP_INLINE_GHOST       0x08u
#define IME_SCAP_KEY_UP_EVENTS      0x10u
#define IME_SCAP_FORWARD_KEY        0x20u
#define IME_SCAP_ENGINE             0x40u  /* SF-SO: session tự có engine (đọc config_json), KEYDOWN/KEYUP ra lệnh compose */
#define IME_SCAP_POLICY_LINUX       0x80u  /* SF-SO: chính sách compose IBus/Fcitx5; không bật = TSF */
#define IME_SCAP_DOC_MODEL         0x200u  /* SF-22: session giữ mô hình chữ trước caret (surrounding bất đồng bộ: IBus/Fcitx5/Wayland) — IME_SEV_SURROUNDING = nền client */
#define IME_SCAP_POLICY_IMK        0x100u  /* SF-SO 2d: session macOS (IMK, plan_imk + RETRACT_PREEDIT); chiến lược qua IME_SEV_OUTPUT_STRATEGY */
#define IME_SMOD_INJECTED     0x80000000u  /* SF-SO: bit mods KEYDOWN/KEYUP — phím do phần mềm bơm vào */

/* Sự kiện (ime_session_event_v1.kind) */
#define IME_SEV_KEYDOWN        1u  /* vk, ch, mods, now_ms */
#define IME_SEV_KEYUP          2u  /* vk, mods, now_ms */
#define IME_SEV_FOCUS_IN       3u  /* text = app_id, arg = field_role, mods = IME_SFOCUS_*, ch = caps ngữ cảnh engine (IME_CAP_*),
                                     now_ms (0 = không biết; E233: ngay sau Enter vẫn là đầu dòng) */
#define IME_SEV_FOCUS_OUT      4u
#define IME_SEV_CARET_MOVED    5u
#define IME_SEV_SURROUNDING    6u  /* text = chữ trước caret */
#define IME_SEV_RESET          7u  /* arg = IME_SRESET_*, now_ms */
#define IME_SEV_TIMER          8u  /* arg = timer id, now_ms */
#define IME_SEV_IPC            9u  /* text = JSON một message IPC v1 (thân frame, không prefix) */
#define IME_SEV_ASSIST_ACTION 10u  /* arg = IME_SASSIST_*, ch = chỉ số gợi ý (Select) */
#define IME_SEV_OUTPUT_STRATEGY 11u
#define IME_SEV_EMOJI_ACCEPT   12u /* EMOJI-2b: arg = chi so muc trong bang emoticon/picker dang hien */
#define IME_SEV_CONTEXT_CHECK 13u /* E227: text = chữ trước con trỏ, arg != 0 = sau con trỏ còn chữ */
#define IME_SFOCUS_SECURE   0x1u
#define IME_SFOCUS_TERMINAL 0x2u
#define IME_SRESET_TOOLKIT 0u
#define IME_SRESET_FOCUS   1u
#define IME_SRESET_APP     2u
#define IME_SRESET_FOCUS_RETURN 3u /* E227: con trỏ quay về đúng ô vừa bấm Enter, không do bấm chuột */
#define IME_SRESET_TOOLKIT_UNSEEN 4u /* E238: như TOOLKIT, client gửi khi chưa thấy chữ đang soạn và không ai chốt thay; tới muộn ⇒ giữ từ */
#define IME_SASSIST_SELECT  0u
#define IME_SASSIST_DISMISS 1u
#define IME_SASSIST_UNDO    2u

/* Lệnh (ime_session_cmd_v1.kind) */
#define IME_SCMD_SET_PREEDIT        1u  /* arg0 = cursor; text rỗng = ẩn preedit */
#define IME_SCMD_COMMIT             2u
#define IME_SCMD_DELETE_BEFORE      3u  /* arg0 = số ký tự */
#define IME_SCMD_FORWARD_KEY        4u
#define IME_SCMD_EAT_KEY            5u
#define IME_SCMD_GHOST              6u  /* text rỗng = ẩn */
#define IME_SCMD_GHOST_AFTER_KEYUP  7u
#define IME_SCMD_ASSIST_SHOW        8u  /* arg0 = số mục */
#define IME_SCMD_ASSIST_HIDE        9u
#define IME_SCMD_TIMER_START       10u  /* arg0 = id, arg1 = ms */
#define IME_SCMD_TIMER_CANCEL      11u  /* arg0 = id */
#define IME_SCMD_IPC               12u  /* text = JSON message IPC v1 */
#define IME_SCMD_MODE_INDICATOR    13u  /* arg0 = 1 tiếng Việt / 0 tiếng Anh */
#define IME_SCMD_ENGINE_RESET      14u  /* SF-3 R2-171/E78: arg0 = 1 giữ mốc đầu dòng (reset_with_tail "\n") / 0 xoá sạch */
#define IME_SCMD_RETRACT_PREEDIT   15u  /* SF-SO 2d (IMK): thu hồi preedit KHÔNG chốt (setMarkedText("")) — được đứng trước COMMIT */
#define IME_SCMD_CARET_LEFT        16u  /* E122: arg0 = số bước dời caret sang trái SAU phần chốt cùng sự kiện (Math template) */
#define IME_SCMD_EMOJI_INLINE_SHOW 17u  /* EMOJI-6a: arg0 = selected; text = muc `glyph U+001F shortcode` cach nhau U+001E */
#define IME_SCMD_EMOJI_INLINE_HIDE 18u  /* EMOJI-6a: an bang goi y emoji inline */
#define IME_SCMD_EMOJI_OPEN_BROWSER 19u /* EMOJI-6f: chon dong "Mo bang emoji day du" o bang ':' - adapter mo Bang Emoji day du cua OS (sau DELETE_BEFORE, khong co COMMIT) */
#define IME_SCMD_MATH_SMART_PASTE  20u  /* MATH-4: Ctrl+Alt+V Smart Formula Paste — adapter kiem bao mat clipboard OS, goi ime_session_smart_paste roi dan */

typedef struct ime_session ime_session;

typedef struct ime_session_config {
    uint32_t abi_version;     /* IME_SESSION_ABI_VERSION */
    uint32_t caps;            /* bit IME_SCAP_* */
    const uint8_t *config_json; /* UTF-8, có thể NULL (config_len = 0) */
    size_t config_len;
} ime_session_config_v1;

typedef struct ime_session_event {
    uint32_t abi_version;
    uint32_t kind;            /* IME_SEV_* */
    uint32_t vk;
    uint32_t ch;
    uint32_t mods;
    uint64_t now_ms;
    const uint8_t *text;      /* UTF-8, có thể NULL (text_len = 0) */
    size_t text_len;
    uint32_t arg;
} ime_session_event_v1;

typedef struct ime_session_cmd {
    uint32_t kind;            /* IME_SCMD_* */
    uint32_t arg0;
    uint32_t arg1;
    uint32_t text_off;        /* vào arena */
    uint32_t text_len;
} ime_session_cmd_v1;

typedef struct ime_session_out {
    uint32_t abi_version;     /* adapter đặt = IME_SESSION_ABI_VERSION trước khi gọi */
    uint32_t count;
    ime_session_cmd_v1 cmds[IME_SESSION_MAX_CMDS];
    uint8_t arena[IME_SESSION_ARENA];
} ime_session_out_v1;

int32_t      ime_session_new(const ime_session_config_v1 *cfg, ime_session **out);
void         ime_session_free(ime_session *s);
int32_t      ime_session_event(ime_session *s, const ime_session_event_v1 *ev,
                               ime_session_out_v1 *out);
int32_t      ime_session_reload_config(ime_session *s, const uint8_t *json, size_t len);
/* E227: 1 = trước phím vk nên đọc chữ quanh con trỏ rồi gửi IME_SEV_CONTEXT_CHECK (người dùng vừa dừng tay, có thể đã
 * bấm chuột dời con trỏ); 0 = không cần đọc. */
int32_t      ime_session_wants_context_check(const ime_session *s, uint32_t vk, uint64_t now_ms);
/* SF-15c: năng lực client đo lúc chạy — bit IME_SCAP_SURROUNDING_TEXT | IME_SCAP_DELETE_SURROUNDING (bit khác
 * bỏ qua). Không xoá được chữ đã commit ⇒ session chốt nguyên văn + phím tới app thay vì DELETE_BEFORE. */
int32_t      ime_session_set_client_caps(ime_session *s, uint32_t caps);
/* SF-16/SF-15 (cutover): ngữ cảnh ô của phím sắp tới — vi_on (< 0 = giữ nguyên), secure, role (IME_FIELD_*),
 * caps (IME_CAP_*), engine_hint, app_id; session IMK áp thêm chiến lược xuất (strategy_hint, non_preedit).
 * Không đổi ⇒ không làm gì. FOCUS_IN giữ nguyên hành vi. */
int32_t      ime_session_set_context(ime_session *s, int32_t vi_on, int32_t secure, uint32_t role,
                                     uint32_t caps, int64_t engine_hint, const uint8_t *app_id,
                                     size_t app_id_len, int64_t strategy_hint, int32_t non_preedit);
/* SF-16c (P4-13): bộ kiểm chính tả của OS cho Trợ lý của engine trong session (NULL = từ điển dựng sẵn) —
 * Session không có engine ⇒ IME_OK. */
int32_t      ime_session_set_spell_provider(ime_session *s, const ime_os_spell_v1 *provider);
/* SF-18 (G19): lưu hồ sơ học của engine trong session vào config.json ở path (UTF-8) — cùng thân với
 * ime_style_profile_persist. Session không có engine ⇒ IME_OK. */
int32_t      ime_session_style_persist(ime_session *s, const uint8_t *path, size_t path_len);
/* MATH-2 (G22): lưu thay đổi cấu hình từ lệnh IME_SCMD_IPC (ToggleMath / CycleMathMode) xuống config.json
 * ở path (UTF-8) cho adapter Linux không chạy khay (IBus/Fcitx5). Lệnh IPC khác ⇒ IME_OK (bỏ qua). */
int32_t      ime_session_ipc_persist(ime_session *s, const uint8_t *msg_json, size_t msg_len,
                                     const uint8_t *path, size_t path_len);
/* SEL-5b (G19a): cộng n lỗi vừa áp từ kiểm tra vùng chọn (xem trước SEL-5 / sửa an toàn) vào Dream RSI
 * của engine — gọi SAU khi chèn văn bản đã sửa thành công, n = *out_fixes_applied của
 * ime_document_report_apply_checked. Xuất qua drain (rsi_delta.sel_fixes); chỉ đếm (G8).
 * Session không có engine ⇒ IME_OK. Bản _note_sel_fixes cho adapter còn dùng ime_instance. */
int32_t      ime_session_note_sel_fixes(ime_session *s, uint64_t n);
int32_t      ime_note_sel_fixes(ime_instance *inst, uint64_t n);
/* EMOJI-5d: ime_emoji_ghost_hint cho adapter dùng ime_session — hint emoji "hiển thị thêm" cạnh chữ mờ
 * (KHÔNG phải chữ Tab sẽ nối). Ghi glyph UTF-8 + NUL vào out (cap byte); trả số byte, 0 = không có hint /
 * không vừa cap / không có engine; NULL hoặc cap 0 ⇒ IME_ERR_INVALID_ARG. Chỉ đọc. */
int32_t      ime_session_emoji_ghost_hint(const ime_session *s, char *out, size_t cap);
/* EMOJI-2b: glyph emoticon đang gợi ý (adapter vẽ bảng), cách nhau U+001F + NUL; trả số glyph, 0 = ẩn.
 * ime_session_emoticon_suggest_len: số ký tự emoticon trong document (để Replace), 0 = không có.
 * ime_session_emoji_accept_suggestion: adapter tự chặn Tab/số khi bảng hiện rồi gọi; đi qua pipeline
 *   như sự kiện IME_SEV_EMOJI_ACCEPT — kết quả ghi vào out chuẩn ime_session_out_v1 (SetPreedit rỗng +
 *   DeleteBefore phần đã commit + Commit glyph); trả 1 nếu có Commit/DeleteBefore, 0 = không có gợi ý / idx sai.
 * ime_session_emoji_picker_query: query picker (word sau ':') ghi UTF-8 + NUL, trả byte, 0 = đóng.
 * ime_session_emoji_picker_committed_len: số ký tự query đã commit trong document (để DeleteBefore), 0 = đóng.
 * ime_session_emoji_picker_suggestions: mục 'glyph U+001F shortcode' cách nhau U+001E + NUL; trả số mục. */
int32_t      ime_session_emoticon_suggestions(const ime_session *s, char *out, size_t cap);
int32_t      ime_session_emoticon_suggest_len(const ime_session *s);
int32_t      ime_session_emoji_accept_suggestion(ime_session *s, int32_t idx, ime_session_out_v1 *out);
int32_t      ime_session_emoji_picker_query(const ime_session *s, char *out, size_t cap);
int32_t      ime_session_emoji_picker_committed_len(const ime_session *s);
int32_t      ime_session_emoji_picker_suggestions(const ime_session *s, int32_t limit, char *out, size_t cap);
/* LOOP-1 (P0-8 §7): đường chậm — bật thì Timer kiểm câu chỉ xếp việc; adapter gọi poll lúc rảnh với
 * ngân sách µs (chi phí khai báo). pending (NULL được) = còn việc chờ. Lệnh ghi vào out như ime_session_event. */
int32_t      ime_session_set_idle_poll(ime_session *s, int32_t on);
int32_t      ime_session_poll_idle(ime_session *s, uint32_t budget_us, uint64_t now_ms,
                                   ime_session_out_v1 *out, int32_t *pending);
/* MATH-4 (G22): chuyen doi cong thuc clipboard theo app/mode hien hanh cua session + ghi Dream RSI (G19).
 * Ghi UTF-8 NUL-terminated vao out_text (va tuy chon out_mathml/out_html cho Word/MathType — NULL neu bo qua).
 * Tra IME_OK voi *out_text_len > 0 khi chuyen duoc; *out_text_len == 0 khi khong phai cong thuc / bi chan / tat. */
int32_t      ime_session_smart_paste(ime_session *s,
                                     const uint8_t *clip_utf8, size_t clip_len,
                                     uint8_t *out_text, size_t text_cap, size_t *out_text_len,
                                     uint8_t *out_mathml, size_t mathml_cap, size_t *out_mathml_len,
                                     uint8_t *out_html, size_t html_cap, size_t *out_html_len);
/* ---- SF-3 (P0-6 §5 compose) — planner preedit/commit dùng chung (`textvn_session::compose`) ----
 * Hàm thuần, không trạng thái: adapter cấp ime_compose_plan_v1 (stack, abi_version đặt trước).
 * `cur` = text đang soạn (UTF-32, có thể NULL khi cur_len = 0); `r` = kết quả ime_key của phím.
 * Text kế hoạch > IME_COMPOSE_MAX ⇒ IME_ERR_BUFFER (POLICY_LINUX luôn ≤ 256). */
#define IME_COMPOSE_ABI_VERSION 1u
#define IME_COMPOSE_MAX 256
#define IME_COMPOSE_POLICY_TSF   0u  /* ranh giới in được commit cùng từ, ăn phím (CUAS) */
#define IME_COMPOSE_POLICY_LINUX 1u  /* commit từ rồi forward phím; tối đa 256; Ctrl+Space reset */
#define IME_CKEY_CHAR       0u
#define IME_CKEY_BACKSPACE  1u
#define IME_CKEY_ESCAPE     2u
#define IME_CKEY_ENTER      3u
#define IME_CKEY_TAB        4u
#define IME_CKEY_CTRL_SPACE 5u
#define IME_CKEY_OTHER      6u
#define IME_CKEY_ALTGR      7u

typedef struct ime_compose_plan {
    uint32_t abi_version;     /* IME_COMPOSE_ABI_VERSION */
    uint32_t delete_before;   /* ký tự đã commit trước preedit phải xoá */
    uint32_t cursor_left;     /* P11 math: số bước mũi tên trái sau commit */
    uint32_t has_text;        /* 1 = cập nhật preedit/commit thành text */
    uint32_t end;             /* 1 = commit rồi đóng preedit */
    uint32_t eaten;           /* 1 = nuốt phím; 0 = app nhận phím gốc */
    uint32_t reset_engine;    /* 1 = commit + ime_reset */
    uint32_t text_len;
    uint32_t text[IME_COMPOSE_MAX];
} ime_compose_plan_v1;

int32_t      ime_compose_plan(uint32_t policy, const uint32_t *cur, size_t cur_len,
                              uint32_t key_kind, uint32_t key_ch, const ime_result_v1 *r,
                              ime_compose_plan_v1 *out);
/* ---- SF-3 pha 3b — kế hoạch áp outcome engine cho macOS IMK (`textvn_session::imk`) ----
 * Hàm thuần: quyết định chuỗi thao tác (thu hồi marked, xoá, đặt marked, chèn, reset); adapter
 * Swift thực thi trên IMKTextInput. Chữ của thao tác ở arena[text_off..+text_len] (UTF-8).
 * Tràn IME_IMK_MAX_OPS/ARENA ⇒ IME_ERR_BUFFER, count = 0 (adapter fail-open). */
#define IME_IMK_ABI_VERSION 1u
#define IME_IMK_MAX_OPS 8
#define IME_IMK_ARENA 1024
#define IME_IMK_PASS    0u
#define IME_IMK_REPLACE 1u
#define IME_IMK_COMMIT  2u
#define IME_IMK_RESTORE 3u
#define IME_IMK_STRATEGY_PREEDIT           0u
#define IME_IMK_STRATEGY_BACKSPACE_TYPE    1u
#define IME_IMK_STRATEGY_SELECTION_REPLACE 2u
#define IME_IMK_STRATEGY_FORWARD_AS_COMMIT 3u
#define IME_IMK_STRATEGY_PASSTHROUGH       4u
#define IME_IMK_MARKED_RANGE       0x1u  /* app còn marked range */
#define IME_IMK_SELECTION          0x2u  /* app giữ selection không rỗng */
#define IME_IMK_PREEDIT_OVER_LIMIT 0x4u  /* preedit mới vượt B11 (8 grapheme, adapter đếm) */
#define IME_IMK_OP_RETRACT_MARKED      1u
#define IME_IMK_OP_DELETE_BACKWARD     2u  /* arg = số ký tự */
#define IME_IMK_OP_SET_MARKED          3u
#define IME_IMK_OP_INSERT              4u  /* arg = IME_IMK_AT_* */
#define IME_IMK_OP_CLEAR_MARKED_STATE  5u
#define IME_IMK_OP_RESET_ENGINE        6u
#define IME_IMK_AT_CARET        0u
#define IME_IMK_AT_MARKED_RANGE 1u
#define IME_IMK_AT_SELECTION    2u

typedef struct ime_imk_input {
    uint32_t abi_version;     /* IME_IMK_ABI_VERSION */
    uint32_t action;          /* IME_IMK_PASS … RESTORE */
    uint32_t strategy;        /* IME_IMK_STRATEGY_* */
    uint32_t state;           /* bit IME_IMK_MARKED_RANGE | SELECTION | PREEDIT_OVER_LIMIT */
    uint32_t delete_count;    /* code point */
    const uint8_t *insert;    /* UTF-8, có thể NULL khi len = 0 */
    size_t insert_len;
    const uint8_t *preedit;
    size_t preedit_len;
    const uint8_t *marked;    /* marked adapter đang theo dõi */
    size_t marked_len;
} ime_imk_input_v1;

typedef struct ime_imk_op {
    uint32_t kind;            /* IME_IMK_OP_* */
    uint32_t arg;
    uint32_t text_off;
    uint32_t text_len;
} ime_imk_op_v1;

typedef struct ime_imk_plan {
    uint32_t abi_version;     /* adapter đặt = IME_IMK_ABI_VERSION trước khi gọi */
    uint32_t count;
    ime_imk_op_v1 ops[IME_IMK_MAX_OPS];
    uint8_t arena[IME_IMK_ARENA];
} ime_imk_plan_v1;

int32_t      ime_imk_plan(const ime_imk_input_v1 *in, ime_imk_plan_v1 *out);
/* ---- SF-4 (P0-6 §5 ghost) — cổng + nhãn xem trước chữ mờ dùng chung (`textvn_session::ghost`) ----
 * `ghost` = chữ mờ (thường là ime_peek_completion, UTF-8). Ghi nhãn "⇥ …" (UTF-8, KHÔNG NUL) vào
 * out; trả số byte, 0 = ẩn (cổng chặn hoặc chữ mờ rỗng), IME_ERR_BUFFER nếu cap không đủ. */
#define IME_GHOST_SECURE           0x01u  /* ô mật khẩu/secure (S3) */
#define IME_GHOST_TERMINAL         0x02u  /* app terminal (R2-144/145) */
#define IME_GHOST_ASSIST_VISIBLE   0x04u  /* trợ lý ngữ pháp đang hiện */
#define IME_GHOST_SUGGEST_OFF      0x08u  /* tiếng Việt tắt VÀ gợi ý tắt */
#define IME_GHOST_TEXT_AFTER_CARET 0x10u  /* sau caret còn chữ trên dòng */
int32_t      ime_ghost_label(const uint8_t *ghost, size_t len, uint32_t gates,
                             uint8_t *out, size_t cap);
/* ---- SF-5 (P0-6 §5 assist) — luật quyết định Trợ lý dùng chung (`textvn_session::assist`) ----
 * `vk` canonical, `ch` ký tự của phím (0 nếu không sinh ký tự), `mods` bit IME_MOD_*.
 * ime_assist_live_key: phím khi bảng gợi ý SỐNG đang hiện (R2-129/P9) — KEEP = phím đi tiếp như
 * thường (bảng giữ), DISMISS = đóng rồi đi tiếp, CLOSE = Esc, RECALL = Ctrl+Shift+G (adapter không có
 * UI gọi lại coi như DISMISS), APPLY_1 + n = Alt+1..3. ime_assist_idle_arms: 1 = hẹn lại timer
 * idle 1 s (R2-154/155). */
#define IME_ALIVE_KEEP    0
#define IME_ALIVE_DISMISS 1
#define IME_ALIVE_CLOSE   2
#define IME_ALIVE_RECALL  3
#define IME_ALIVE_APPLY_1 10
int32_t      ime_assist_live_key(uint32_t vk, uint32_t ch, uint32_t mods);
int32_t      ime_assist_idle_arms(uint32_t vk, uint32_t ch, uint32_t mods, int32_t vi_on);
/* R-3 / AS-050 (E105): hoàn tác 1 bước sau tự sửa cả câu. ime_assist_undo_key: KEEP = phím modifier
 * đứng riêng (giữ trạng thái), CLEAR = phím khác (trạng thái hết hiệu lực), UNDO = phím hoàn tác
 * (`Ctrl+Z`; `mac` != 0 ⇒ `Cmd+Z`; bỏ qua Caps Lock). ime_assist_undo_valid: 1 = còn trong cửa sổ
 * IME_ASSIST_UNDO_WINDOW_MS kể từ lúc áp bản sửa. */
#define IME_AUNDO_KEEP  0
#define IME_AUNDO_CLEAR 1
#define IME_AUNDO_UNDO  2
#define IME_ASSIST_UNDO_WINDOW_MS 5000
int32_t      ime_assist_undo_key(uint32_t vk, uint32_t mods, int32_t mac);
int32_t      ime_assist_undo_valid(uint64_t applied_ms, uint64_t now_ms);
/* SF-10 mục 5 (E108): 1 = app bị tắt Trợ lý riêng theo `assist.per_app` (không phân biệt hoa/thường
 * cả khoá lẫn app id — một luật cho 3 OS). `cfg` = JSON dạng config (đủ hoặc chỉ khối assist);
 * JSON hỏng / NULL ⇒ 0 (fail-open). */
int32_t      ime_assist_app_disabled(const uint8_t *cfg, size_t len, const char *app_id);
/* ---- E116 (SF-14): IMK — PASS khi marked còn mở: 1 = phím sinh chữ (space, dấu câu, chữ; không chord
 * Cmd/Ctrl/Option/Meta) ⇒ chốt marked rồi GIỮ engine (buffer câu còn cho Trợ lý/dự đoán); 0 = reset engine
 * như cũ (điều hướng, F-key, chord). `mods` bit IME_MOD_*. Lỗi nội bộ ⇒ 0. */
int32_t      ime_imk_pass_keeps_sentence(uint32_t vk, uint32_t ch, uint32_t mods);
/* ---- SF-12 (G22): ánh xạ phím Linux một nguồn (`textvn_session::xkb`) ----
 * keysym X11/XKB → (vk, ch) chuẩn P0-2 §1 cho IBus/Fcitx5/phím sống Trợ lý. `toolkit_ch` = Unicode theo
 * bảng của toolkit (ibus_keyval_to_unicode / fcitx::Key::keySymToUnicode; 0 = không biết ⇒ bảng dựng
 * sẵn). Phím đặc biệt (Backspace/Tab/Enter/Escape/KP_Space) bỏ qua toolkit_ch. NULL ⇒ IME_ERR_INVALID_ARG. */
int32_t      ime_keysym_to_vk_ch(uint32_t keysym, uint32_t toolkit_ch, uint32_t *vk, uint32_t *ch);
/* ---- SF-7 (P0-6 §5): bộ chọn Emoji DÙNG CHUNG 3 OS (`textvn_session::emoji::EmojiPicker`) ----
 * Adapter chỉ ánh xạ phím ⇒ IME_EPK_KEY_*, vẽ theo ime_emoji_view_v1, chèn glyph khi nhận
 * IME_EPK_COMMIT. Tìm/MRU qua engine của `inst` (MRU chung với `:shortcode:` + Dream RSI G19).
 * Không callback, không cấp phát chéo; G8: không log ô tìm hay glyph. */
#define IME_EMOJI_PICKER_ABI_VERSION 1u
#define IME_EPK_LAYOUT_GRID 0u  /* lưới 8×5, 120 mục, cuộn trượt (macOS / Windows) */
#define IME_EPK_LAYOUT_LIST 1u  /* danh sách 9/trang, 36 mục, nhảy theo trang (IBus/Fcitx5) */
#define IME_EPK_LAYOUT_BROWSER 2u /* EMOJI-6e: lưới 10x7, toàn nhóm — Bảng Emoji đầy đủ */

#define IME_EPK_KEY_ESCAPE    1u
#define IME_EPK_KEY_ENTER     2u
#define IME_EPK_KEY_TAB       3u
#define IME_EPK_KEY_SHIFT_TAB 4u
#define IME_EPK_KEY_BACKSPACE 5u
#define IME_EPK_KEY_LEFT      6u
#define IME_EPK_KEY_RIGHT     7u
#define IME_EPK_KEY_UP        8u
#define IME_EPK_KEY_DOWN      9u
#define IME_EPK_KEY_CHAR     10u  /* ch = code point Unicode */

/* Kết quả (>= 0); lỗi = IME_ERR_* (< 0). */
#define IME_EPK_NOT_OPEN 0
#define IME_EPK_REDRAW   1
#define IME_EPK_COMMIT   2
#define IME_EPK_CLOSED   3

#define IME_EPK_VIEW_MAX  70  /* GRID 40, LIST 9, BROWSER 10x7 */
#define IME_EPK_TEXT_MAX  32   /* byte glyph / shortcode kể cả NUL */
#define IME_EPK_QUERY_MAX 132  /* 32 ký tự × 4 byte + NUL, làm tròn bội 4 */

typedef struct ime_emoji_picker ime_emoji_picker;

typedef struct {
    uint8_t glyph[IME_EPK_TEXT_MAX];     /* UTF-8 + NUL */
    uint8_t shortcode[IME_EPK_TEXT_MAX]; /* ASCII + NUL */
} ime_emoji_item_v1;

typedef struct {
    uint32_t abi_version;   /* adapter đặt = IME_EMOJI_PICKER_ABI_VERSION trước khi gọi */
    uint32_t open;
    uint32_t category;      /* 0 = Gần đây, 1..7 */
    uint32_t selected;      /* chỉ số trong toàn bộ kết quả */
    uint32_t first_visible; /* chỉ số (toàn bộ) của items[0] */
    uint32_t total;         /* tổng số kết quả đã nạp */
    uint32_t count;         /* số mục hợp lệ trong items */
    uint32_t query_len;     /* byte của query (không tính NUL) */
    uint8_t query[IME_EPK_QUERY_MAX];
    ime_emoji_item_v1 items[IME_EPK_VIEW_MAX];
} ime_emoji_view_v1;

int32_t ime_emoji_picker_new(uint32_t layout, ime_emoji_picker **out);
void    ime_emoji_picker_free(ime_emoji_picker *p);
int32_t ime_emoji_picker_open(ime_emoji_picker *p, const ime_instance *inst);
int32_t ime_emoji_picker_close(ime_emoji_picker *p);
int32_t ime_emoji_picker_switch_category(ime_emoji_picker *p, const ime_instance *inst, uint32_t category);
int32_t ime_emoji_picker_scroll(ime_emoji_picker *p, int32_t rows);
/* IME_EPK_COMMIT ⇒ glyph_out = UTF-8 + NUL, *glyph_len = byte (không NUL); MRU + Dream RSI đã ghi. */
int32_t ime_emoji_picker_key(ime_emoji_picker *p, ime_instance *inst, uint32_t key, uint32_t ch,
                             uint8_t *glyph_out, size_t glyph_cap, size_t *glyph_len);
/* Chọn trực tiếp mục idx (click). Sai chỉ số ⇒ IME_EPK_REDRAW; thiếu chỗ ⇒ lỗi TRƯỚC khi ghi MRU. */
int32_t ime_emoji_picker_pick(ime_emoji_picker *p, ime_instance *inst, uint32_t idx,
                              uint8_t *glyph_out, size_t glyph_cap, size_t *glyph_len);
int32_t ime_emoji_picker_view(const ime_emoji_picker *p, ime_emoji_view_v1 *out);

/* EMOJI-6e: khung chi tiết một glyph cho Bảng Emoji đầy đủ (shortcode + từ khoá VI/EN, một nguồn với tài liệu). */
#define IME_EPK_DETAIL_TEXT_MAX 512
typedef struct {
    uint32_t abi_version; /* = IME_EMOJI_PICKER_ABI_VERSION */
    uint8_t shortcode[IME_EPK_TEXT_MAX];        /* ASCII + NUL, rỗng nếu không có mục */
    uint8_t vi[IME_EPK_DETAIL_TEXT_MAX];         /* UTF-8 + NUL (nửa có dấu) */
    uint8_t en[IME_EPK_DETAIL_TEXT_MAX];         /* UTF-8 + NUL */
} ime_emoji_detail_v1;
int32_t ime_emoji_entry_detail(const uint8_t *glyph, size_t glyph_len, ime_emoji_detail_v1 *out);

/* ---- SF-6 (P0-6 §5 field-detect + ipc) — nhận diện ô nhập & đường dẫn socket dùng chung ---- */
int32_t ime_field_is_terminal_linux(const char *app_id);
int32_t ime_field_classify_linux(const char *app_id, const char *role_name, uint64_t state_flags,
                                 const char *name, const char *description,
                                 uint32_t *out_role, uint32_t *out_secure, int64_t *out_strategy_hint);
int32_t ime_field_is_terminal_mac(const char *bundle_id);
int32_t ime_field_classify_mac(const char *role, const char *subrole, const char *placeholder,
                               const char *description, const char *title, const char *identifier,
                               int32_t secure_input_mode, uint32_t *out_role, uint32_t *out_secure);
int32_t ime_field_normalize_app_id_mac(const char *bundle_id, const char *executable_name,
                                       uint8_t *out, size_t cap);
int32_t ime_ipc_resolve_linux_socket_path(const char *custom_path, const char *xdg_runtime_dir,
                                          const char *xdg_config_home, const char *home,
                                          uint32_t uid, uint8_t *out, size_t cap);
int32_t ime_ipc_resolve_macos_socket_path(const char *custom_path, const char *home,
                                          uint8_t *out, size_t cap);

/* ---- SEL-1 (P0-9 §3 / G22): kiểm tra & áp sửa toàn văn bản bôi đen ---- */
#define IME_DOCUMENT_ABI_VERSION      1u
#define IME_DOCUMENT_MAX_CHARS      200000u
#define IME_DOC_FLAG_AUTO_CAPITALIZE 0x01u
#define IME_DOC_FLAG_FRAGMENT_START  0x02u
#define IME_DOC_FLAG_INCLUDE_SUGGESTIONS 0x04u
#define IME_DOC_STATUS_OK            0u
#define IME_DOC_STATUS_TOO_LONG      1u

typedef struct {
    uint32_t abi_version;
    uint32_t flags;
    uint32_t max_chars;
} ime_document_policy_v1;

typedef struct {
    uint32_t abi_version;
    uint32_t kind;
    uint32_t confidence;
    uint32_t auto_fixable;
    uint32_t has_replacement;
    uint32_t byte_start;
    uint32_t byte_end;
    uint32_t char_start;
    uint32_t char_end;
    uint32_t utf16_start;
    uint32_t utf16_end;
    uint32_t orig_len;
    uint32_t repl_len;
    uint32_t msg_len;
} ime_document_edit_v1;

typedef struct ime_document_report ime_document_report;

/*
 * Kiểm tra toàn bộ `text_utf8` (`text_len` byte UTF-8 hợp lệ) và trả báo cáo qua `out_report`.
 * Caller sở hữu `*out_report` và PHẢI giải phóng bằng `ime_document_report_free`.
 * - `policy == NULL` dùng mặc định (`max_chars = IME_DOCUMENT_MAX_CHARS`, `include_suggestions = true`).
 * - `provider == NULL` dùng bộ kiểm OS gắn trên `inst` (nếu có) hoặc từ điển dựng sẵn.
 * - Hợp đồng luồng `inst`: khi `inst != NULL`, caller PHẢI tuần tự hoá trên đúng luồng sở hữu
 *   `inst` (hoặc giữ mutex); nếu gọi từ luồng khác hãy truyền `inst = NULL`.
 */
int32_t ime_document_check_v1(const uint8_t *text_utf8, size_t text_len,
                              const ime_document_policy_v1 *policy,
                              const ime_os_spell_v1 *provider,
                              const ime_instance *inst,
                              ime_document_report **out_report);
/* Giải phóng báo cáo từ `ime_document_check_v1` (chấp nhận NULL). */
void    ime_document_report_free(ime_document_report *report);
/* Lấy `out_status` (`IME_DOC_STATUS_*`), `out_total_chars` và `out_edit_count` (mỗi con trỏ có thể NULL). */
int32_t ime_document_report_summary(const ime_document_report *report,
                                    uint32_t *out_status,
                                    uint32_t *out_total_chars,
                                    uint32_t *out_edit_count);
/*
 * Đọc mục sửa thứ `index` vào `out_meta` (`abi_version` phải bằng `IME_DOCUMENT_ABI_VERSION`).
 * Các buffer chuỗi (`orig_buf`, `repl_buf`, `msg_buf`) được cắt an toàn theo ranh giới UTF-8 + NUL
 * nếu nhỏ hơn `orig_len`/`repl_len`/`msg_len` (bằng 0 byte nội dung thực được trả trong `out_meta`).
 */
int32_t ime_document_report_get_edit(const ime_document_report *report,
                                     size_t index,
                                     ime_document_edit_v1 *out_meta,
                                     char *orig_buf, size_t orig_cap,
                                     char *repl_buf, size_t repl_cap,
                                     char *msg_buf, size_t msg_cap);
/*
 * Áp sửa theo mẫu 2 bước: truyền `out_buf == NULL` hoặc `out_cap < *out_len` trả `IME_ERR_BUFFER`
 * và ghi số byte UTF-8 (không NUL) cần thiết vào `*out_len`. Trả `IME_ERR_INVALID_ARG` nếu report là `TooLong`.
 * 3 chế độ chọn:
 * - `safe_only != 0`: áp mọi mục `auto_fixable`.
 * - `safe_only == 0 && selected_flags == NULL` (`selected_len == 0`): áp mọi mục có `replacement`.
 * - `safe_only == 0 && selected_flags != NULL`: áp các mục `selected_flags[i] != 0` (len == 0 ⇒ không sửa gì).
 */
int32_t ime_document_report_apply(const ime_document_report *report,
                                  const uint8_t *selected_flags, size_t selected_len,
                                  int32_t safe_only,
                                  uint8_t *out_buf, size_t out_cap,
                                  size_t *out_len);
/*
 * SEL-5 (D12 + Dream RSI): giống `ime_document_report_apply` nhưng đối chiếu thêm
 * `current_utf8[..current_len]` với văn bản gốc lúc kiểm. Khác ⇒ trả `IME_ERR_STALE_SELECTION`
 * (`*out_fixes_applied = 0`). Khi khớp, ghi số lỗi thực sự được sửa vào `*out_fixes_applied`
 * (nếu khác NULL) theo đúng mẫu 2 bước `IME_ERR_BUFFER` / `IME_OK`.
 */
int32_t ime_document_report_apply_checked(const ime_document_report *report,
                                          const uint8_t *current_utf8, size_t current_len,
                                          const uint8_t *selected_flags, size_t selected_len,
                                          int32_t safe_only,
                                          uint8_t *out_buf, size_t out_cap,
                                          size_t *out_len,
                                          uint64_t *out_fixes_applied);

#ifdef __cplusplus
}
#endif
#endif /* TEXTVN_FFI_H */

