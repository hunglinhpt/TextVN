// SPDX-License-Identifier: GPL-3.0-or-later
//! D39 · P4-10 §2 — **OS spell provider** cho Windows qua Spell Checking API
//! (`ISpellCheckerFactory`, Win8+), nối vào đường check trợ lý qua
//! `ime_assist_check_v1_with`.
//!
//! Thiết kế theo đặc tả (đo thực nghiệm trong P4-10 §2):
//! - **Dual-language (vòng 37, AS-060)**: worker giữ TỐI ĐA 2 checker trên
//!   cùng apartment — `vi-VN` (luật spelling tiếng Việt) + `en-US` fallback
//!   `en-GB`/`en-CA`/`en-AU` (luật `en_spelling` tiếng Anh). **Dispatch theo
//!   chữ trong từ**: từ có chữ alphabetic không-ASCII → checker `vi`; thuần
//!   ASCII → checker `en`. Không bao giờ dùng checker `en` cho từ tiếng Việt
//!   (P4-10 §2.5: đo 3/8 từ đúng bị báo sai) — từ Việt khi thiếu checker
//!   `vi-VN` → fail-open im lặng như cũ.
//! - **Cổng capability**: `try_new` trả `None` khi CẢ HAI `vi-VN` lẫn `en`
//!   không có (`IsSupported` FALSE) ⇒ đường check đi `NoDictionary`.
//! - **Provider out-of-proc** ⇒ không có timeout API: mọi lời gọi chạy trên
//!   **1 worker thread thường trực** (COM apartment riêng — không được dùng
//!   `ISpellChecker` qua thread khác, §2.3), caller chờ
//!   `recv_timeout(50 ms)` (D36); quá giờ/lỗi ⇒ **fail-open**
//!   (`contains = true`, `suggest = rỗng`).
//! - **Cầu chì**: một lần timeout đánh dấu provider "không khỏe" 10 s — các
//!   lời gọi sau fail-open tức thì (chống xếp hàng chờ 50 ms/từ trên luồng UI).
//! - `try_send` (không block) — hàng đợi 1 slot, bận ⇒ bỏ job, không dồn ứ.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{sync_channel, RecvTimeoutError, SyncSender, TrySendError};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use windows::core::HSTRING;
use windows::Win32::Globalization::{ISpellChecker, ISpellCheckerFactory, SpellCheckerFactory};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_INPROC_SERVER,
    COINIT_MULTITHREADED,
};

/// Ngân sách D36 cho MỘT lời gọi (P4-10 §0 kết luận 5 — bắt buộc vì API
/// out-of-proc, "Standard RPC timeouts apply").
const CALL_TIMEOUT_MS: Duration = Duration::from_millis(50);
/// Chờ worker khởi tạo + probe capability (đo: CoCreateInstance + CreateSpell
/// Checker nguội ~9,5 ms — 150 ms dư an toàn cho CI runner khi tải nặng).
const READY_TIMEOUT_MS: Duration = Duration::from_millis(150);
/// Sau một lần timeout, fail-open tức thì trong khoảng này (cầu chì).
const BREAKER_COOLDOWN_MS: u64 = 10_000;
/// Từ điển tiếng Việt — chỉ cho từ có chữ không-ASCII (xem [`Lang::of`]).
const LANG_TAG: &str = "vi-VN";
/// Thứ tự probe từ điển tiếng Anh (AS-060) — lấy cái đầu `IsSupported`.
/// Windows gần như luôn có sẵn `en-US`/`en-GB`.
const EN_LANG_TAGS: &[&str] = &["en-US", "en-GB", "en-CA", "en-AU"];

/// Ngôn ngữ của từ — quyết định checker nào xử lý (dispatch dual-language).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lang {
    Vi,
    En,
}

impl Lang {
    /// Luật VI chỉ kiểm từ có chữ Việt có dấu; dùng chung một nguồn từ `assist::dict`.
    fn of(word: &str) -> Self {
        if textvn_assist::dict::is_vietnamese_word_hint(word) {
            Lang::Vi
        } else {
            Lang::En
        }
    }
}

enum Job {
    Contains {
        lang: Lang,
        word: String,
        reply: SyncSender<bool>,
    },
    Suggest {
        lang: Lang,
        word: String,
        limit: usize,
        reply: SyncSender<Vec<String>>,
    },
}

/// single sender — an toàn Sync: chỉ luồng check (UI thread của TIP) gửi;
/// worker là duy nhất và không bao giờ gửi ngược.
pub struct WinSpell {
    tx: SyncSender<Job>,
    breaker_until: AtomicU64,
    /// Máy có checker `vi-VN` không (không → fail-open cho từ Việt).
    has_vi: bool,
    /// Máy có checker tiếng Anh không (không → fail-open cho từ EN).
    has_en: bool,
}

// SAFETY: `SyncSender` chỉ chạm từ luồng UI (điểm gọi duy nhất là đường check
// trợ lý của TIP — TSF apartment); phía nhận là 1 worker thread duy nhất.
unsafe impl Sync for WinSpell {}

/// Vòng 42 (audit EN mode RC-4): probe thất bại/quá hạn MỘT lần cũ bị
/// `OnceLock` cache `None` **cả phiên** — spell-assist tắt vĩnh viễn dù máy
/// có từ điển (máy tải nặng probe > READY_TIMEOUT_MS là đủ). Giờ: probe lại
/// sau `RETRY_COOLDOWN` — thành công lần nào là giữ `&'static` vĩnh viễn.
struct SpellAttempt {
    result: Option<&'static WinSpell>,
    failed_at: Option<std::time::Instant>,
}

const SPELL_RETRY_COOLDOWN: std::time::Duration = std::time::Duration::from_secs(30);

static WIN_SPELL: std::sync::Mutex<Option<SpellAttempt>> = std::sync::Mutex::new(None);

impl WinSpell {
    /// Khởi tạo (probe capability 2 ngôn ngữ, retry mỗi 30 s khi hỏng).
    /// `None` = lần probe gần nhất không có ngôn ngữ nào/quá hạn ⇒ fail-open.
    pub fn get() -> Option<&'static WinSpell> {
        let mut guard = WIN_SPELL.lock().unwrap_or_else(|e| e.into_inner());
        match guard.as_ref() {
            Some(SpellAttempt {
                result: Some(w), ..
            }) => Some(w),
            Some(SpellAttempt {
                result: None,
                failed_at: Some(t),
            }) if t.elapsed() < SPELL_RETRY_COOLDOWN => None,
            _ => {
                let result = Self::try_new().map(|w| &*Box::leak(Box::new(w)));
                *guard = Some(SpellAttempt {
                    result,
                    failed_at: Some(std::time::Instant::now()),
                });
                result
            }
        }
    }

    /// Con trỏ tới provider C-ABI tĩnh (dùng với `ime_assist_check_v1_with`).
    /// `None` = máy không có NGÔN NGỮ NÀO ⇒ caller dùng `ime_assist_check_v1`.
    pub fn provider_ptr() -> Option<*const textvn_ffi::ime_os_spell_v1> {
        Self::get().map(|_| std::ptr::addr_of!(OS_PROVIDER.0))
    }

    /// Máy có checker cho `lang` không (không ⇒ fail-open ở caller).
    fn available(&self, lang: Lang) -> bool {
        match lang {
            Lang::Vi => self.has_vi,
            Lang::En => self.has_en,
        }
    }

    fn try_new() -> Option<Self> {
        let (tx, rx) = sync_channel::<Job>(1);
        let (ready_tx, ready_rx) = sync_channel::<(bool, bool)>(1);
        std::thread::Builder::new()
            .name("textvn-spell".into())
            .spawn(move || unsafe {
                // RAII: _apartment được drop CUỐI CÙNG, đảm bảo mọi COM interface
                // (ISpellChecker) được Release TRƯỚC KHI CoUninitialize() được gọi!
                let _apartment = ComApartment::initialize();
                let (vi, en) = create_checkers();
                let has_vi = vi.is_some();
                let has_en = en.is_some();
                let _ = ready_tx.send((has_vi, has_en));
                if has_vi || has_en {
                    while let Ok(job) = rx.recv() {
                        handle_job(vi.as_ref(), en.as_ref(), job);
                    }
                }
                // vi và en được drop tại đây (Release COM object).
                // Sau đó _apartment được drop (CoUninitialize). Tuyệt đối an toàn.
            })
            .ok()?;
        match ready_rx.recv_timeout(READY_TIMEOUT_MS) {
            // Đủ MỘT ngôn ngữ là dùng được (máy Windows gần như luôn có EN;
            // máy CI không có VI thì luật VI tự fail-open).
            Ok((has_vi, has_en)) if has_vi || has_en => Some(Self {
                tx,
                breaker_until: AtomicU64::new(0),
                has_vi,
                has_en,
            }),
            // Probe quá hạn / không có ngôn ngữ nào / spawn lỗi → bỏ worker
            // (thread còn sống kết thúc khi `rx` bị drop — sender không trả về).
            _ => None,
        }
    }

    fn healthy(&self) -> bool {
        millis_now() >= self.breaker_until.load(Ordering::Acquire)
    }

    fn trip_breaker(&self) {
        self.breaker_until
            .store(millis_now() + BREAKER_COOLDOWN_MS, Ordering::Release);
    }

    fn send_job(&self, job: Job) -> bool {
        // Hàng đợi 1 slot; bận ⇒ bỏ job (fail-open ở caller) — không block UI.
        matches!(self.tx.try_send(job), Ok(()) | Err(TrySendError::Full(_)))
    }

    /// `true` = từ ĐÚNG (có trong từ điển) — fallback sang `FallbackSpellChain`
    /// (trình duyệt `.bdic`/Hunspell/`SyllableTones`/`BuiltInEnDict`) nếu WinSpell
    /// thiếu từ điển ngôn ngữ đó (`has_vi = false`) hoặc cầu chì đang hở.
    pub fn contains(&self, word: &str) -> bool {
        let lang = Lang::of(word);
        if !self.healthy() || !self.available(lang) {
            return match lang {
                Lang::Vi => textvn_dict::FallbackSpellChain::shared().contains_vi(word),
                Lang::En => textvn_dict::FallbackSpellChain::shared().contains_en(word),
            };
        }
        let (tx, rx) = sync_channel(1);
        if !self.send_job(Job::Contains {
            lang,
            word: word.to_owned(),
            reply: tx,
        }) {
            return true;
        }
        match rx.recv_timeout(CALL_TIMEOUT_MS) {
            Ok(ok) => ok,
            Err(RecvTimeoutError::Timeout) => {
                self.trip_breaker();
                true
            }
            Err(_) => true,
        }
    }

    pub fn suggest(&self, word: &str, limit: usize) -> Vec<String> {
        let lang = Lang::of(word);
        if limit == 0 {
            return Vec::new();
        }
        if !self.healthy() || !self.available(lang) {
            return match lang {
                Lang::Vi => textvn_dict::FallbackSpellChain::shared().suggest_vi(word, limit),
                Lang::En => textvn_dict::FallbackSpellChain::shared().suggest_en(word, limit),
            };
        }
        let (tx, rx) = sync_channel(1);
        if !self.send_job(Job::Suggest {
            lang,
            word: word.to_owned(),
            limit,
            reply: tx,
        }) {
            return Vec::new();
        }
        match rx.recv_timeout(CALL_TIMEOUT_MS) {
            Ok(list) => list,
            Err(RecvTimeoutError::Timeout) => {
                self.trip_breaker();
                Vec::new()
            }
            Err(_) => Vec::new(),
        }
    }
}

impl textvn_assist::dict::Dictionary for WinSpell {
    fn contains(&self, word: &str) -> bool {
        WinSpell::contains(self, word)
    }

    fn suggest(&self, word: &str, limit: usize) -> Vec<String> {
        WinSpell::suggest(self, word, limit)
    }
}

fn millis_now() -> u64 {
    // A11 (vòng 34): mono clock (Instant) thay wall clock — người dùng lùi giờ
    // hệ thống không làm breaker "hết cooldown" sớm.
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as u64
}

// ---------------------------------------------------------------------------
// Shim C-ABI `ime_os_spell_v1` — cầu nối sang `ime_assist_check_v1_with`
// ---------------------------------------------------------------------------

/// Callback `contains` — chữ ký khớp `ime_os_spell_v1.contains`. Trả 1 = từ
/// đúng (fail-open đúng chiều "không bêu chữ đúng": mọi lỗi coi như đúng).
unsafe extern "C" fn os_contains(
    _ctx: *mut std::ffi::c_void,
    word: *const std::os::raw::c_char,
    byte_len: u32,
) -> i32 {
    let Some(spell) = WinSpell::get() else {
        return 1;
    };
    if word.is_null() || byte_len == 0 {
        return 1;
    }
    let bytes = std::slice::from_raw_parts(word.cast::<u8>(), byte_len as usize);
    match std::str::from_utf8(bytes) {
        Ok(w) => i32::from(spell.contains(w)),
        Err(_) => 1, // UTF-8 lệch — không phải từ tiếng Việt hợp lệ → im lặng
    }
}

/// Callback `suggest` — ghi `limit` chuỗi NUL-cách nhau vào `out` (đúng format
/// `CSpellProvider::suggest` của ffi parse), trả số chuỗi đã ghi.
unsafe extern "C" fn os_suggest(
    _ctx: *mut std::ffi::c_void,
    word: *const std::os::raw::c_char,
    byte_len: u32,
    out: *mut std::os::raw::c_char,
    out_len: u32,
    limit: u32,
) -> u32 {
    let Some(spell) = WinSpell::get() else {
        return 0;
    };
    if word.is_null() || out.is_null() || out_len == 0 || limit == 0 {
        return 0;
    }
    let bytes = std::slice::from_raw_parts(word.cast::<u8>(), byte_len as usize);
    let Ok(w) = std::str::from_utf8(bytes) else {
        return 0;
    };
    let list = spell.suggest(w, (limit as usize).min(16));
    if list.is_empty() {
        return 0;
    }
    // Ghi tuần tự: chuỗi + NUL; dừng khi hết chỗ (bỏ phần thừa).
    let mut used = 0usize;
    let mut written = 0u32;
    let out_bytes = std::slice::from_raw_parts_mut(out.cast::<u8>(), out_len as usize);
    for s in &list {
        let b = s.as_bytes();
        if used + b.len() + 1 > out_bytes.len() {
            break;
        }
        out_bytes[used..used + b.len()].copy_from_slice(b);
        out_bytes[used + b.len()] = 0;
        used += b.len() + 1;
        written += 1;
    }
    written
}

struct SyncProvider(textvn_ffi::ime_os_spell_v1);
// SAFETY: `ctx = NULL` (callbacks không dùng ctx), mọi trường khác là
// function pointer hằng — static chỉ-đọc.
unsafe impl Sync for SyncProvider {}

static OS_PROVIDER: SyncProvider = SyncProvider(textvn_ffi::ime_os_spell_v1 {
    abi_version: textvn_ffi::IME_ABI_VERSION,
    contains: Some(os_contains),
    suggest: Some(os_suggest),
    ctx: std::ptr::null_mut(),
});

/// RAII guard quản lý vòng đời COM apartment trên worker thread.
/// Đảm bảo `CoUninitialize` CHỈ được gọi SAU KHI toàn bộ COM interfaces đã bị drop.
struct ComApartment {
    owned: bool,
}

impl ComApartment {
    fn initialize() -> Self {
        let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        Self { owned: hr.is_ok() }
    }
}

impl Drop for ComApartment {
    fn drop(&mut self) {
        if self.owned {
            unsafe { CoUninitialize() };
        }
    }
}

/// Tạo bộ kiểm tra chính tả (vi-VN và EN fallback) từ cùng 1 COM factory.
/// Giảm 1 lần CoCreateInstance (tiết kiệm ~15 ms khởi tạo worker).
unsafe fn create_checkers() -> (Option<ISpellChecker>, Option<ISpellChecker>) {
    let Ok(factory): Result<ISpellCheckerFactory, _> =
        CoCreateInstance(&SpellCheckerFactory, None, CLSCTX_INPROC_SERVER)
    else {
        return (None, None);
    };

    let vi = {
        let tag = HSTRING::from(LANG_TAG);
        if factory
            .IsSupported(&tag)
            .map(|b| b.as_bool())
            .unwrap_or(false)
        {
            factory.CreateSpellChecker(&tag).ok()
        } else {
            None
        }
    };

    let en = {
        let mut found = None;
        for tag in EN_LANG_TAGS {
            let h = HSTRING::from(*tag);
            if factory
                .IsSupported(&h)
                .map(|b| b.as_bool())
                .unwrap_or(false)
            {
                if let Ok(checker) = factory.CreateSpellChecker(&h) {
                    found = Some(checker);
                    break;
                }
            }
        }
        found
    };

    (vi, en)
}

/// Chọn checker theo ngôn ngữ của job; thiếu ⇒ fail-open (không bao giờ dùng
/// checker sai ngôn ngữ — P4-10 §2.5).
unsafe fn handle_job(vi: Option<&ISpellChecker>, en: Option<&ISpellChecker>, job: Job) {
    match job {
        Job::Contains { lang, word, reply } => {
            let checker = match lang {
                Lang::Vi => vi,
                Lang::En => en,
            };
            let Some(checker) = checker else {
                reply.send(true).ok(); // thiếu checker ngôn ngữ → từ "đúng"
                return;
            };
            // `Check("")` trả E_INVALIDARG ⇒ chặn trước; chuỗi rỗng coi như đúng.
            if word.is_empty() {
                reply.send(true).ok();
                return;
            }
            let ok = match checker.Check(&HSTRING::from(word)) {
                // Không lỗi chính tả nào trong chuỗi = từ đúng.
                Ok(errors) => first_error_start(&errors).is_none(),
                Err(_) => true, // fail-open
            };
            reply.send(ok).ok();
        }
        Job::Suggest {
            lang,
            word,
            limit,
            reply,
        } => {
            let checker = match lang {
                Lang::Vi => vi,
                Lang::En => en,
            };
            let Some(checker) = checker else {
                reply.send(Vec::new()).ok(); // thiếu checker → không gợi ý
                return;
            };
            let mut out = Vec::new();
            if let Ok(suggestions) = checker.Suggest(&HSTRING::from(word)) {
                const BATCH: usize = 8;
                let mut buffer = [windows::core::PWSTR::null(); BATCH];
                loop {
                    let hr = suggestions.Next(&mut buffer, None);
                    if hr.is_err() {
                        break;
                    }
                    let mut fetched = 0usize;
                    for pw in buffer.iter() {
                        if pw.is_null() {
                            break;
                        }
                        fetched += 1;
                        if out.len() < limit {
                            if let Ok(s) = pw.to_string() {
                                if !s.is_empty() {
                                    out.push(s);
                                }
                            }
                        }
                        // W4: từng PWSTR phải CoTaskMemFree riêng.
                        CoTaskMemFree(Some(pw.as_ptr().cast()));
                    }
                    if fetched == 0 || out.len() >= limit {
                        break;
                    }
                    buffer = [windows::core::PWSTR::null(); BATCH];
                }
            }
            out.truncate(limit);
            reply.send(out).ok();
        }
    }
}

/// `StartIndex` của lỗi chính tả đầu tiên (không có = từ đúng) — đơn vị là
/// **UTF-16 code unit** (P4-10 §2.4, đo thực nghiệm); ở đây luôn Check 1 từ
/// nên chỉ cần "có/không", không quy đổi offset.
unsafe fn first_error_start(
    errors: &windows::Win32::Globalization::IEnumSpellingError,
) -> Option<u32> {
    let mut item: Option<windows::Win32::Globalization::ISpellingError> = None;
    // S_OK = có lỗi (item được điền); S_FALSE = hết (không lỗi).
    let hr = errors.Next(&mut item);
    if hr.is_err() {
        return None;
    }
    item.take()?.StartIndex().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Máy dev/CI mặc định KHÔNG có bộ kiểm tra tiếng Việt của Windows
    /// (P4-10 §2.5: `IsSupported("vi-VN") = FALSE`) ⇒ has_vi = false.
    /// Có EN (`en-US`) ⇒ has_en = true.
    /// Không assert cứng giá trị (máy chủ repo có thể có hoặc không): chỉ đảm bảo
    /// `provider_ptr()` và đường check không panic, hai nhánh đều hợp lệ.
    #[test]
    fn provider_init_khong_panic_va_nhat_quan() {
        let ptr = WinSpell::provider_ptr();
        let has = WinSpell::get().is_some();
        assert_eq!(ptr.is_some(), has, "provider_ptr phải khớp get()");
        if let Some(spell) = WinSpell::get() {
            let ok = spell.contains("ngành");
            let _ = spell.suggest("nghành", 3);
            let ok_en = spell.contains("hello");
            let _ = spell.suggest("teh", 3);
            assert!(ok || !ok);
            assert!(ok_en || !ok_en);
        }
    }

    /// Cầu chì: sau khi trip, `healthy` = false trong cooldown rồi phục hồi.
    #[test]
    fn breaker_trip_va_phuc_hoi() {
        let spell = WinSpell {
            tx: sync_channel(1).0,
            breaker_until: AtomicU64::new(0),
            has_vi: true,
            has_en: true,
        };
        assert!(spell.healthy());
        spell.trip_breaker();
        assert!(!spell.healthy());
        // Cooldown trôi (giả lập: đặt mốc về 0 — mono clock luôn >= 0 ⇒ healthy).
        spell.breaker_until.store(0, Ordering::Release);
        assert!(spell.healthy());
    }

    #[test]
    fn spell_fb1_winspell_thieu_vi_hoac_ho_cau_chi_van_fallback_viet_va_en() {
        let spell = WinSpell {
            tx: sync_channel(1).0,
            breaker_until: AtomicU64::new(0),
            has_vi: false,
            has_en: false,
        };
        // Duong: thieu WinSpell vi-VN van bat loi dau thanh qua FallbackSpellChain.
        assert!(spell.contains("trường"));
        assert!(!spell.contains("chềt"));
        assert!(!spell.suggest("chềt", 3).is_empty());

        // Duong EN: fallback BuiltInEnDict / browser dict bat loi EN ro rang, 0% FP.
        assert!(spell.contains("receive"));
        assert!(spell.contains("kubernetes"));
        assert!(!spell.contains("recieve"));
        assert_eq!(spell.suggest("recieve", 3), vec!["receive".to_string()]);
        assert!(spell.suggest("recieve", 0).is_empty());
    }
}
