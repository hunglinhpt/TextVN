// SPDX-License-Identifier: GPL-3.0-or-later
//! IPC Server cho TextVN Tray (WIN-051 — P0-3 §4 / P1-4 §2).
//!
//! Lắng nghe trên Named Pipe theo phiên `\\.\pipe\textvn-ipc-v1-s<phiên>` và tên cũ
//! `\\.\pipe\textvn-ipc-v1` (R2-109 — DLL TSF bản cũ còn nạp). Quản lý các client kết nối
//! (in-process TSF DLLs, Hook process, CLI probe...), broadcast `ConfigReload` và `StateUpdate`,
//! theo dõi sức khỏe và quản lý watchdog cho tiến trình `textvn-hook.exe`.

use std::collections::VecDeque;
#[cfg(test)]
use std::io::Read;
use std::io::Write;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use std::time::Instant;

#[cfg(any(windows, test))]
use textvn_ipc::{decode_exact_frame, MAX_FRAME_BYTES};
use textvn_ipc::{encode_frame, Message};

use crate::svc::SvcManager;

#[cfg(windows)]
use windows::core::*;
#[cfg(windows)]
use windows::Win32::Foundation::*;
#[cfg(windows)]
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
#[cfg(windows)]
use windows::Win32::Security::{PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES};
#[cfg(windows)]
use windows::Win32::Storage::FileSystem::*;
#[cfg(windows)]
use windows::Win32::System::Pipes::*;
#[cfg(windows)]
use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
#[cfg(windows)]
use windows::Win32::System::Threading::{
    CreateEventW, ResetEvent, SetEvent, WaitForMultipleObjects, WaitForSingleObject, INFINITE,
};
#[cfg(windows)]
use windows::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};

pub const PIPE_NAME: &str = textvn_ipc::PIPE_NAME;
/// Thời hạn chờ một lần ghi frame xuống subscriber (tránh một client treo làm nghẽn broadcast/shutdown).
const WRITE_TIMEOUT: Duration = Duration::from_secs(5);

/// SEC-05 (audit 2026-10-04): SECURITY_ATTRIBUTES cho named pipe với DACL chỉ
/// cấp quyền cho user hiện tại — pipe không DACL là mở cho MỌI user cùng máy
/// (kể cả phiên RDP khác) đọc ConfigReload/StateUpdate và gửi Shutdown giả.
/// R2-26: `sandbox = true` = pipe sandbox — thêm đọc/ghi cho AppContainer + LPAC và nhãn toàn
/// vẹn Low (`textvn_ipc::sandbox::pipe_sddl`); mọi client của pipe này bị hạn chế
/// (`sandbox_policy`). Pipe đầy đủ giữ nguyên DACL cũ — sandbox KHÔNG mở được nó.
/// Trả None khi API lỗi (rơi về DACL mặc định — pipe vẫn chạy, chỉ kém chặt).
#[cfg(windows)]
fn pipe_security(sandbox: bool) -> Option<(SECURITY_ATTRIBUTES, PSECURITY_DESCRIPTOR)> {
    let sid = textvn_ipc::sandbox::current_user_sid_string()?;
    let sddl = HSTRING::from(textvn_ipc::sandbox::pipe_sddl(&sid, sandbox));
    // SAFETY: SD trả cho caller LocalFree SAU khi CreateNamedPipeW đã sao chép descriptor
    // vào kernel.
    unsafe {
        let mut sd = PSECURITY_DESCRIPTOR::default();
        ConvertStringSecurityDescriptorToSecurityDescriptorW(&sddl, SDDL_REVISION_1, &mut sd, None)
            .ok()?;
        Some((
            SECURITY_ATTRIBUTES {
                nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
                lpSecurityDescriptor: sd.0,
                bInheritHandle: FALSE,
            },
            sd,
        ))
    }
}

/// R2-26 — tập lệnh sandbox dùng chung 1 nguồn từ `textvn_ipc::client` (khớp với client).
#[cfg(any(windows, test))]
pub(crate) use textvn_ipc::client::{sandbox_policy, SandboxPolicy};

/// R2-26 — chống làm nghẽn tray từ pipe sandbox (mọi ứng dụng Store của người dùng nối được):
/// tối đa ngần này kết nối sandbox cùng lúc (mỗi kết nối một thread) …
pub(crate) const SANDBOX_MAX_CONNECTIONS: u32 = 32;
/// … và mỗi kết nối tối đa ngần này frame trong một cửa sổ 1 giây (TIP thật gửi vài frame lúc
/// nối + mỗi lần Ctrl+Shift); vượt ⇒ đóng kết nối (spam `ToggleViEn` từng nhân broadcast).
pub(crate) const SANDBOX_MAX_FRAMES_PER_SEC: u32 = 40;

/// Bộ đếm frame theo cửa sổ 1 giây cho một kết nối sandbox. Thuần (đồng hồ truyền vào).
#[derive(Debug)]
pub(crate) struct FrameBudget {
    window_start: Instant,
    used: u32,
}

impl FrameBudget {
    pub(crate) fn new(now: Instant) -> Self {
        Self {
            window_start: now,
            used: 0,
        }
    }

    /// `false` = vượt hạn mức trong cửa sổ hiện tại.
    pub(crate) fn take(&mut self, now: Instant) -> bool {
        if now.saturating_duration_since(self.window_start) >= Duration::from_secs(1) {
            self.window_start = now;
            self.used = 0;
        }
        self.used += 1;
        self.used <= SANDBOX_MAX_FRAMES_PER_SEC
    }
}

/// Client thấy được những khoá trạng thái nào.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Visibility {
    /// Client pipe đầy đủ — mọi khoá.
    All,
    /// Client pipe sandbox — chỉ `*`, `assist` và override của CHÍNH app nó (không lộ danh
    /// sách app người dùng đã tắt cho ứng dụng Store khác).
    Sandbox { own_app: Option<String> },
}

impl Visibility {
    pub(crate) fn sees(&self, key: &str) -> bool {
        match self {
            Visibility::All => true,
            Visibility::Sandbox { own_app } => {
                key == textvn_ipc::client::GLOBAL_APP_ID
                    || key == textvn_ipc::client::ASSIST_APP_ID
                    || own_app
                        .as_deref()
                        .is_some_and(|own| own.eq_ignore_ascii_case(key))
            }
        }
    }
}

/// app_id (tên exe viết thường — cùng quy ước TIP `normalize_app_id`) của tiến trình client.
#[cfg(windows)]
fn client_app_id(pid: u32) -> Option<String> {
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };
    // SAFETY: handle tiến trình mở ra được đóng ngay; buffer/độ dài hợp lệ.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_FORMAT(0),
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
        .is_ok();
        let _ = CloseHandle(process);
        if !ok {
            return None;
        }
        let image = String::from_utf16_lossy(&buf[..(len as usize).min(buf.len())]);
        image
            .rsplit(['\\', '/'])
            .next()
            .filter(|n| !n.is_empty())
            .map(str::to_ascii_lowercase)
    }
}

/// Ghi frame tới toàn bộ subscriber đang Subscribe. Xóa subscriber ghi lỗi
/// (client chết / pipe vỡ) khỏi danh sách.
///
/// **Bẫy deadlock đã repro (2026-09):** một `ReadFile` sync đang pending trên
/// kernel file object của pipe sẽ serialize chặn mọi `WriteFile` trên handle
/// dup (`try_clone`) cùng object — kể cả khi buffer rỗng và client đang chờ
/// đọc. Nên handler KHÔNG BAO GIỜ được block trong `read_message` khi còn
/// subscriber cần broadcast: đọc phải được gate bằng `PeekNamedPipe`
/// (xem `try_read_pipe_frame`).
fn write_frame_to_subscribers(
    subscribers: Arc<Mutex<Vec<ClientSink>>>,
    frame: Vec<u8>,
    state_key: Option<String>,
) {
    // Clone danh sách sink rồi NHẢ mutex TRƯỚC khi ghi: write vào pipe có thể
    // chờ nếu một subscriber bị suspend/ngừng đọc — giữ lock qua write sẽ kẹt toàn bộ
    // broadcast + Subscribe (đường điều khiển trung tâm).
    //
    // E172: kích hoạt writer cho MỌI subscriber song song rồi mới đợi tới hạn chung
    // `WRITE_TIMEOUT`, để một subscriber tắc không chặn `broadcast_shutdown` (200ms)
    // gửi `Message::Shutdown` tới các subscriber khỏe mạnh phía sau.
    const MAX_PENDING: usize = 32;
    type SinkSnapshot = (
        Arc<Mutex<SinkStream>>,
        Arc<AtomicBool>,
        Arc<Mutex<VecDeque<Vec<u8>>>>,
    );
    let sinks: Vec<SinkSnapshot> = subscribers
        .lock()
        .map(|subs| {
            subs.iter()
                // R2-26: StateUpdate của app khác không tới client sandbox.
                .filter(|c| state_key.as_deref().is_none_or(|k| c.visibility.sees(k)))
                .map(|c| {
                    (
                        Arc::clone(&c.stream),
                        Arc::clone(&c.write_busy),
                        Arc::clone(&c.pending),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    let mut dead: Vec<Arc<Mutex<SinkStream>>> = Vec::new();
    let mut pending_wait: Vec<(Arc<Mutex<SinkStream>>, std::sync::mpsc::Receiver<bool>)> =
        Vec::new();
    for (stream, busy, pending) in &sinks {
        let start_writer = if let Ok(mut queue) = pending.lock() {
            if queue.len() >= MAX_PENDING {
                dead.push(Arc::clone(stream));
                continue;
            }
            queue.push_back(frame.clone());
            // Dưới cùng mutex queue: writer không thể thấy queue rỗng và tắt
            // busy giữa lúc broadcast đang enqueue.
            !busy.swap(true, Ordering::AcqRel)
        } else {
            dead.push(Arc::clone(stream));
            continue;
        };
        if !start_writer {
            continue;
        }
        let writer_stream = Arc::clone(stream);
        let writer_busy = Arc::clone(busy);
        let writer_pending = Arc::clone(pending);
        let writer_subscribers = Arc::clone(&subscribers);
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut first = true;
            loop {
                let next = match writer_pending.lock() {
                    Ok(mut queue) => match queue.pop_front() {
                        Some(frame) => frame,
                        None => {
                            writer_busy.store(false, Ordering::Release);
                            break;
                        }
                    },
                    Err(_) => break,
                };
                let ok = match writer_stream.lock() {
                    Ok(mut f) => f.write_all(&next).is_ok() && f.flush().is_ok(),
                    Err(_) => false,
                };
                if first {
                    let _ = tx.send(ok);
                    first = false;
                }
                if !ok {
                    if let Ok(mut subs) = writer_subscribers.lock() {
                        subs.retain(|c| !Arc::ptr_eq(&c.stream, &writer_stream));
                    }
                    break;
                }
            }
        });
        pending_wait.push((Arc::clone(stream), rx));
    }
    let deadline = Instant::now() + WRITE_TIMEOUT;
    for (stream, rx) in pending_wait {
        let left = deadline.saturating_duration_since(Instant::now());
        match rx.recv_timeout(left) {
            Ok(true) => {}
            _ => dead.push(stream),
        }
    }
    if !dead.is_empty() {
        if let Ok(mut subs) = subscribers.lock() {
            subs.retain(|c| !dead.iter().any(|d| Arc::ptr_eq(d, &c.stream)));
        }
    }
}

/// Trạng thái đọc một khung từ pipe.
#[cfg(windows)]
enum PipeFrame {
    Frame(Message),
    /// Pipe vỡ / dữ liệu hỏng framing / máy chủ dừng.
    Eof,
}

/// Header đã tới mà payload không tới trong ngần này ⇒ đóng kết nối (không giữ handler vô hạn).
#[cfg(windows)]
const FRAME_STALL: Duration = Duration::from_secs(5);

/// Handle sự kiện Win32 sở hữu (đóng khi thả).
#[cfg(windows)]
pub(crate) struct WinEvent(HANDLE);

// SAFETY: HANDLE sự kiện dùng được từ mọi luồng (Set/Reset/Wait đều an toàn đa luồng).
#[cfg(windows)]
unsafe impl Send for WinEvent {}
#[cfg(windows)]
unsafe impl Sync for WinEvent {}

#[cfg(windows)]
impl WinEvent {
    /// `manual = true`: sự kiện thủ công (giữ trạng thái đã báo tới khi `reset`).
    fn new(manual: bool) -> Option<Self> {
        // SAFETY: tạo sự kiện vô danh, không thuộc tính bảo mật.
        unsafe { CreateEventW(None, manual, false, PCWSTR::null()) }
            .ok()
            .map(Self)
    }

    fn set(&self) {
        // SAFETY: handle hợp lệ suốt đời `self`.
        let _ = unsafe { SetEvent(self.0) };
    }

    fn reset(&self) {
        // SAFETY: như `set`.
        let _ = unsafe { ResetEvent(self.0) };
    }
}

#[cfg(windows)]
impl Drop for WinEvent {
    fn drop(&mut self) {
        // SAFETY: handle do `CreateEventW` cấp, đóng đúng một lần.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// Handle named pipe (mở với `FILE_FLAG_OVERLAPPED`) dùng chung giữa đầu đọc và đầu ghi;
/// đóng khi bản sao cuối bị thả.
#[cfg(windows)]
pub(crate) struct PipeHandle(HANDLE);

// SAFETY: Read/WriteFile overlapped trên cùng handle từ nhiều luồng là cách dùng chuẩn của
// Win32 (mỗi lời gọi có OVERLAPPED + sự kiện riêng).
#[cfg(windows)]
unsafe impl Send for PipeHandle {}
#[cfg(windows)]
unsafe impl Sync for PipeHandle {}

#[cfg(windows)]
impl Drop for PipeHandle {
    fn drop(&mut self) {
        // SAFETY: handle do `CreateNamedPipeW` cấp, đóng đúng một lần.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// Kết quả một lần chờ đọc.
#[cfg(windows)]
enum ReadWait {
    Data(usize),
    /// Pipe đóng/vỡ, máy chủ dừng, hoặc quá hạn.
    Over,
}

/// Đầu đọc của một client: **chờ theo sự kiện** (overlapped I/O + `WaitForMultipleObjects`),
/// không thăm dò. Khi rảnh luồng ngủ trong kernel, CPU = 0 (mục tiêu PLAN; AUDIT-108 mục B).
///
/// Handle mở overlapped nên một lần đọc đang chờ KHÔNG chặn lần ghi của luồng broadcast —
/// bẫy deadlock của handle đồng bộ (đọc pending serialize mọi `WriteFile`) không còn, và
/// không cần `PeekNamedPipe` canh trước nữa.
#[cfg(windows)]
struct PipeReader {
    pipe: Arc<PipeHandle>,
    event: WinEvent,
    stop: Arc<WinEvent>,
}

#[cfg(windows)]
impl PipeReader {
    fn read_some(&self, buf: &mut [u8], timeout_ms: u32) -> ReadWait {
        if buf.is_empty() {
            return ReadWait::Data(0);
        }
        self.event.reset();
        let mut ov = OVERLAPPED {
            hEvent: self.event.0,
            ..Default::default()
        };
        // SAFETY: `buf` và `ov` sống tới khi thao tác kết thúc (hoàn tất hoặc đã huỷ + đợi bên dưới).
        let started = unsafe { ReadFile(self.pipe.0, Some(buf), None, Some(&mut ov)) };
        if let Err(e) = started {
            if e.code() != ERROR_IO_PENDING.to_hresult() {
                return ReadWait::Over;
            }
            let handles = [self.event.0, self.stop.0];
            // SAFETY: hai handle hợp lệ suốt lời gọi.
            let waited = unsafe { WaitForMultipleObjects(&handles, false, timeout_ms) };
            if waited != WAIT_OBJECT_0 {
                // Dừng máy chủ hoặc quá hạn: huỷ rồi đợi thao tác trả (ov nằm trên stack).
                // SAFETY: huỷ đúng thao tác của `ov`; đợi hoàn tất trước khi `ov`/`buf` hết sống.
                unsafe {
                    let _ = CancelIoEx(self.pipe.0, Some(&ov));
                    let mut n = 0u32;
                    let _ = GetOverlappedResult(self.pipe.0, &ov, &mut n, true);
                }
                return ReadWait::Over;
            }
        }
        let mut n = 0u32;
        // SAFETY: thao tác đã hoàn tất (sự kiện báo hoặc đồng bộ xong).
        match unsafe { GetOverlappedResult(self.pipe.0, &ov, &mut n, false) } {
            Ok(()) if n > 0 => ReadWait::Data(n as usize),
            _ => ReadWait::Over,
        }
    }

    /// Đọc đủ `buf` trước `deadline`.
    fn fill(&self, mut buf: &mut [u8], deadline: Instant) -> bool {
        while !buf.is_empty() {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return false;
            }
            let ms = left.as_millis().clamp(1, u128::from(u32::MAX - 1)) as u32;
            match self.read_some(buf, ms) {
                ReadWait::Data(n) => buf = &mut buf[n..],
                ReadWait::Over => return false,
            }
        }
        true
    }

    /// Đọc một khung. Byte đầu tiên chờ VÔ HẠN (tới khi client gửi, pipe vỡ hoặc máy chủ dừng);
    /// phần còn lại của khung phải về trong `FRAME_STALL`.
    fn read_frame(&self) -> PipeFrame {
        let mut len_buf = [0u8; 4];
        let ReadWait::Data(got) = self.read_some(&mut len_buf, INFINITE) else {
            return PipeFrame::Eof;
        };
        let deadline = Instant::now() + FRAME_STALL;
        if !self.fill(&mut len_buf[got..], deadline) {
            return PipeFrame::Eof;
        }
        let length = u32::from_le_bytes(len_buf) as usize;
        if length == 0 || length > MAX_FRAME_BYTES {
            return PipeFrame::Eof;
        }
        let mut frame = vec![0u8; 4 + length];
        frame[..4].copy_from_slice(&len_buf);
        if !self.fill(&mut frame[4..], deadline) {
            return PipeFrame::Eof;
        }
        match decode_exact_frame(&frame) {
            Ok(m) => PipeFrame::Frame(m),
            Err(_) => PipeFrame::Eof,
        }
    }
}

/// Đầu ghi của một client (overlapped, sự kiện riêng; luôn dùng dưới `Mutex` nên một lần một ghi).
#[cfg(windows)]
pub(crate) struct PipeWriter {
    pipe: Arc<PipeHandle>,
    event: WinEvent,
    stop: Arc<WinEvent>,
}

#[cfg(windows)]
impl Write for PipeWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        self.event.reset();
        let mut ov = OVERLAPPED {
            hEvent: self.event.0,
            ..Default::default()
        };
        // SAFETY: `buf` và `ov` sống tới khi ghi xong hoặc đã huỷ + đợi hoàn tất bên dưới.
        let started = unsafe { WriteFile(self.pipe.0, Some(buf), None, Some(&mut ov)) };
        if let Err(e) = started {
            if e.code() != ERROR_IO_PENDING.to_hresult() {
                return Err(std::io::Error::other(e));
            }
            let timeout_ms = WRITE_TIMEOUT.as_millis().clamp(1, u128::from(u32::MAX - 1)) as u32;
            let handles = [self.event.0, self.stop.0];
            // SAFETY: hai handle hợp lệ suốt lời gọi.
            let waited = unsafe { WaitForMultipleObjects(&handles, false, timeout_ms) };
            if waited != WAIT_OBJECT_0 {
                // E172: quá hạn hoặc máy chủ dừng — huỷ rồi đợi trả trước khi thả stack `ov`.
                // SAFETY: huỷ đúng thao tác của `ov`; đợi hoàn tất trước khi `ov`/`buf` hết sống.
                unsafe {
                    let _ = CancelIoEx(self.pipe.0, Some(&ov));
                    let mut n = 0u32;
                    let _ = GetOverlappedResult(self.pipe.0, &ov, &mut n, true);
                }
                return Err(std::io::Error::new(
                    std::io::ErrorKind::TimedOut,
                    "pipe write timed out or server stopped",
                ));
            }
        }
        let mut n = 0u32;
        // SAFETY: thao tác đã hoàn tất (đồng bộ hoặc qua event báo xong).
        unsafe { GetOverlappedResult(self.pipe.0, &ov, &mut n, false) }
            .map_err(std::io::Error::other)?;
        Ok(n as usize)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Kiểu đầu ghi dùng cho danh sách subscriber.
#[cfg(windows)]
type SinkStream = PipeWriter;
#[cfg(not(windows))]
type SinkStream = std::fs::File;

/// Kênh gửi message broadcast tới một client đã Subscribe.
struct ClientSink {
    stream: Arc<Mutex<SinkStream>>,
    write_busy: Arc<AtomicBool>,
    pending: Arc<Mutex<VecDeque<Vec<u8>>>>,
    /// R2-26: client sandbox chỉ nhận StateUpdate của khoá nó được thấy.
    visibility: Visibility,
}

pub struct IpcServer {
    svc: Arc<SvcManager>,
    start_time: Instant,
    running: Arc<AtomicBool>,
    subscribers: Arc<Mutex<Vec<ClientSink>>>,
    crash_counter: AtomicU32,
    active_clients: AtomicU32,
    hook_pid: AtomicU32,
    /// R2-26: số lệnh client sandbox gửi bị từ chối (chẩn đoán + test).
    sandbox_denied: AtomicU32,
    /// R2-26: số kết nối pipe sandbox đang mở (trần `SANDBOX_MAX_CONNECTIONS`).
    sandbox_active: AtomicU32,
    /// Báo cho mọi luồng đang chờ pipe (accept + từng client) thức dậy để thoát khi `stop()`.
    #[cfg(windows)]
    stop_event: Arc<WinEvent>,
    /// Mỗi tên một vòng accept riêng; subscriber + broadcast dùng chung. `true` = pipe sandbox.
    #[cfg_attr(not(windows), allow(dead_code))]
    pipes: Vec<(String, bool)>,
}

impl IpcServer {
    pub fn new(svc: Arc<SvcManager>) -> Arc<Self> {
        // Vòng 16 (audit A7): pipe theo phiên — hết xung đột đa phiên/RDP.
        // R2-109: phục vụ THÊM tên cũ `PIPE_NAME`. Nâng cấp từ bản <= 0.2.30 không
        // khởi động lại app: app đang mở vẫn nạp DLL TSF cũ (file đã đổi tên
        // .old-*, vẫn map) — DLL đó chỉ biết tên cũ, nên bật/tắt V/E từ khay không
        // tới các app ấy cho tới khi chúng mở lại. Client mới luôn thử pipe phiên
        // trước (`textvn_ipc::candidate_pipe_names`); DACL chỉ cho đúng user nên
        // phiên khác không dùng được instance tên cũ của phiên này.
        // R2-26: + pipe sandbox cho ô tìm kiếm Start / ứng dụng Store (AppContainer).
        #[cfg(windows)]
        let pipes = [
            (textvn_ipc::session_pipe_name(), false),
            (String::from(PIPE_NAME), false),
            (textvn_ipc::sandbox::sandbox_pipe_name(), true),
        ];
        #[cfg(not(windows))]
        let pipes = [(String::from(PIPE_NAME), false)];
        Self::with_pipes(svc, &pipes)
    }

    /// Test dùng tên pipe riêng: `PIPE_NAME` là namespace toàn máy, tray thật
    /// đang chạy giữ nó thì client của test nối vào tray thật (và ToggleViEn
    /// trong test đảo V/E của người dùng).
    #[cfg(all(test, windows))]
    fn with_pipe_name(svc: Arc<SvcManager>, pipe_name: &str) -> Arc<Self> {
        Self::with_pipes(svc, &[(pipe_name.to_string(), false)])
    }

    pub(crate) fn with_pipes(svc: Arc<SvcManager>, pipes: &[(String, bool)]) -> Arc<Self> {
        Arc::new(Self {
            svc,
            start_time: Instant::now(),
            running: Arc::new(AtomicBool::new(false)),
            subscribers: Arc::new(Mutex::new(Vec::new())),
            crash_counter: AtomicU32::new(0),
            active_clients: AtomicU32::new(0),
            hook_pid: AtomicU32::new(0),
            sandbox_denied: AtomicU32::new(0),
            sandbox_active: AtomicU32::new(0),
            #[cfg(windows)]
            stop_event: Arc::new(WinEvent::new(true).expect("CreateEventW (stop) must not fail")),
            pipes: pipes.to_vec(),
        })
    }

    /// R2-26: số lệnh client sandbox gửi bị từ chối từ lúc tray chạy.
    pub fn sandbox_denied(&self) -> u32 {
        self.sandbox_denied.load(Ordering::Acquire)
    }

    pub fn uptime_ms(&self) -> u64 {
        self.start_time.elapsed().as_millis() as u64
    }

    pub fn active_clients(&self) -> u32 {
        self.active_clients.load(Ordering::Acquire)
    }

    pub fn crash_count(&self) -> u32 {
        self.crash_counter.load(Ordering::Acquire)
    }

    pub fn hook_pid(&self) -> u32 {
        self.hook_pid.load(Ordering::Acquire)
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Acquire)
    }

    pub fn stop(&self) {
        // Do not open a synchronous "dummy" pipe connection here. `CreateFile`
        // can wait indefinitely when no instance is currently available, which
        // used to deadlock tray shutdown before it could release the singleton
        // mutex. The server thread observes this flag; process teardown closes
        // its pending pipe handle without blocking the UI thread.
        self.running.store(false, Ordering::SeqCst);
        // Đánh thức mọi luồng đang chờ pipe (vòng accept + từng client): chờ theo sự kiện, không thăm dò.
        #[cfg(windows)]
        self.stop_event.set();
    }

    /// Broadcast thông báo cấu hình thay đổi tới toàn bộ client đang Subscribe (P0-3 §4).
    pub fn broadcast_config_reload(&self, version: u64) {
        let msg = Message::ConfigReload { version };
        self.broadcast_message(&msg);
    }

    /// Broadcast cập nhật trạng thái bật/tắt tới toàn bộ client.
    pub fn broadcast_state_update(&self, app_id: &str, enabled: bool, version: u64) {
        let msg = Message::StateUpdate {
            app_id: app_id.to_string(),
            enabled,
            version,
        };
        self.broadcast_scoped(&msg, Some(app_id.to_string()));
    }

    /// Broadcast thông báo tắt ứng dụng tới toàn bộ client (Hook, TSF).
    ///
    /// Khác với các broadcast thường, lần này đợi worker ghi xong frame (tối đa
    /// 200ms) trước khi trả về: ngay sau đó process sẽ thoát, mà thread vừa
    /// spawn nếu bị kill trước khi kịp flush thì Hook không bao giờ nhận được
    /// Shutdown và thành mồ côi tới tận heartbeat timeout.
    pub fn broadcast_shutdown(&self) {
        let msg = Message::Shutdown;
        let Ok(frame) = encode_frame(&msg) else {
            return;
        };
        let subscribers = self.subscribers.clone();
        let worker = std::thread::spawn(move || {
            write_frame_to_subscribers(subscribers, frame, None);
        });
        let deadline = Instant::now() + Duration::from_millis(200);
        while !worker.is_finished() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(1));
        }
        // Worker kẹt (client chết chiếm pipe buffer) thì detach — đã chờ đủ.
    }

    fn broadcast_message(&self, msg: &Message) {
        self.broadcast_scoped(msg, None);
    }

    /// `state_key = Some(k)`: chỉ client thấy khoá `k` nhận (R2-26).
    fn broadcast_scoped(&self, msg: &Message, state_key: Option<String>) {
        let Ok(frame) = encode_frame(msg) else { return };
        let subscribers = self.subscribers.clone();

        // Named-pipe writes are synchronous and a subscriber can stop consuming
        // at any point.  Never perform one on the tray window thread: doing so
        // would turn a stale Hook/TSF client into a frozen Exit/Settings UI.
        std::thread::spawn(move || {
            write_frame_to_subscribers(subscribers, frame, state_key);
        });
    }

    /// Bắt đầu pipe server loop trên một background thread.
    #[cfg(windows)]
    pub fn start(self: &Arc<Self>) {
        if self.running.swap(true, Ordering::SeqCst) {
            return;
        }
        self.stop_event.reset();

        for (pipe_name, sandbox) in &self.pipes {
            let this = self.clone();
            let pipe_name = pipe_name.clone();
            let sandbox = *sandbox;
            std::thread::spawn(move || {
                this.server_accept_loop(&pipe_name, sandbox);
            });
        }
    }

    #[cfg(windows)]
    fn server_accept_loop(self: Arc<Self>, pipe_name: &str, sandbox: bool) {
        let pipe_name_wide: Vec<u16> = pipe_name.encode_utf16().chain(Some(0)).collect();
        let mut create_failures: u32 = 0;
        // E172: ép FILE_FLAG_FIRST_PIPE_INSTANCE ở lần tạo đầu của pipe theo phiên / sandbox
        // để chặn tiến trình khác chiếm tên pipe trước.
        let mut first_instance = pipe_name != PIPE_NAME;
        // Sự kiện manual-reset cho ConnectNamedPipe overlapped (đúng hợp đồng MSDN OVERLAPPED).
        let Some(connect_event) = WinEvent::new(true) else {
            return;
        };
        let wait_retry = |failures: u32| {
            let delay_ms = create_retry_delay(failures)
                .as_millis()
                .clamp(1, u128::from(u32::MAX - 1)) as u32;
            // SAFETY: stop_event hợp lệ suốt đời `self`; stop() đánh thức tức thì.
            let _ = unsafe { WaitForSingleObject(self.stop_event.0, delay_ms) };
        };

        while self.running.load(Ordering::Acquire) {
            // E172: fail-closed khi tạo DACL thất bại — không bao giờ mở pipe không bảo mật.
            let Some((sa, sd)) = pipe_security(sandbox) else {
                wait_retry(create_failures);
                create_failures = create_failures.saturating_add(1);
                continue;
            };
            let mut open_mode = PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED;
            if first_instance {
                open_mode |= FILE_FLAG_FIRST_PIPE_INSTANCE;
            }
            // SAFETY: descriptor được kernel sao chép khi tạo pipe; LocalFree
            // ngay sau lời gọi (không giữ con trỏ).
            let handle = unsafe {
                CreateNamedPipeW(
                    PCWSTR(pipe_name_wide.as_ptr()),
                    // OVERLAPPED: đọc/ghi chờ theo sự kiện, không thăm dò (AUDIT-108 mục B).
                    open_mode,
                    // Chỉ phục vụ client cục bộ (TSF/Hook/CLI cùng máy).
                    PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                    PIPE_UNLIMITED_INSTANCES,
                    MAX_FRAME_BYTES as u32,
                    MAX_FRAME_BYTES as u32,
                    0,
                    Some(&sa as *const SECURITY_ATTRIBUTES),
                )
            };
            // SAFETY: SD do ConvertStringSecurityDescriptorToSecurityDescriptorW
            // cấp, giải phóng đúng một lần bằng LocalFree.
            let _ = unsafe { LocalFree(Some(HLOCAL(sd.0))) };

            if handle.is_invalid() {
                // AUDIT-108 + E172: chờ trên stop_event theo backoff (dừng được tức thì).
                wait_retry(create_failures);
                create_failures = create_failures.saturating_add(1);
                continue;
            }
            first_instance = false;
            create_failures = 0;

            // Đợi client kết nối theo sự kiện (không thăm dò); `stop()` đánh thức bằng `stop_event`.
            connect_event.reset();
            let mut ov = OVERLAPPED {
                hEvent: connect_event.0,
                ..Default::default()
            };
            // SAFETY: `ov` sống tới khi thao tác kết thúc (hoàn tất hoặc đã huỷ + đợi bên dưới).
            let started = unsafe { ConnectNamedPipe(handle, Some(&mut ov)) };
            let connected = match started {
                Ok(()) => true,
                Err(e) if e.code() == ERROR_PIPE_CONNECTED.to_hresult() => true,
                Err(e) if e.code() == ERROR_IO_PENDING.to_hresult() => {
                    let handles = [connect_event.0, self.stop_event.0];
                    // SAFETY: hai handle hợp lệ suốt lời gọi.
                    let waited = unsafe { WaitForMultipleObjects(&handles, false, INFINITE) };
                    if waited == WAIT_OBJECT_0 {
                        let mut n = 0u32;
                        // SAFETY: sự kiện connect_event vừa báo hoàn tất `ov`.
                        unsafe { GetOverlappedResult(handle, &ov, &mut n, false) }.is_ok()
                    } else {
                        // SAFETY: huỷ đúng thao tác của `ov` rồi đợi nó trả trước khi `ov` hết sống.
                        unsafe {
                            let _ = CancelIoEx(handle, Some(&ov));
                            let mut n = 0u32;
                            let _ = GetOverlappedResult(handle, &ov, &mut n, true);
                        }
                        false
                    }
                }
                Err(_) => false,
            };
            if !self.running.load(Ordering::Acquire) {
                let _ = unsafe { CloseHandle(handle) };
                break;
            }
            if connected {
                let Some(peer_pid) = connected_client_pid(handle) else {
                    let _ = unsafe { CloseHandle(handle) };
                    continue;
                };
                // Đầu đọc và đầu ghi dùng chung một handle overlapped (mỗi bên một sự kiện manual-reset):
                // lần đọc đang chờ không chặn broadcast Shutdown/StateUpdate ghi từ luồng khác.
                let pipe = Arc::new(PipeHandle(handle));
                let (Some(read_event), Some(write_event)) =
                    (WinEvent::new(true), WinEvent::new(true))
                else {
                    continue;
                };
                let reader = PipeReader {
                    pipe: pipe.clone(),
                    event: read_event,
                    stop: self.stop_event.clone(),
                };
                let stream = Arc::new(Mutex::new(PipeWriter {
                    pipe,
                    event: write_event,
                    stop: self.stop_event.clone(),
                }));

                // R2-26: trần kết nối sandbox — quá trần thì đóng ngay (không thread mới).
                if sandbox
                    && self.sandbox_active.fetch_add(1, Ordering::AcqRel) >= SANDBOX_MAX_CONNECTIONS
                {
                    self.sandbox_active.fetch_sub(1, Ordering::AcqRel);
                    self.sandbox_denied.fetch_add(1, Ordering::AcqRel);
                    drop(stream);
                    drop(reader);
                    continue;
                }
                self.active_clients.fetch_add(1, Ordering::SeqCst);
                let this = self.clone();
                let stream_clone = stream.clone();

                std::thread::spawn(move || {
                    this.handle_client_connection(reader, stream_clone, peer_pid, sandbox);
                    this.active_clients.fetch_sub(1, Ordering::SeqCst);
                    if sandbox {
                        this.sandbox_active.fetch_sub(1, Ordering::AcqRel);
                    }
                });
            } else {
                let _ = unsafe { CloseHandle(handle) };
            }
        }
    }

    #[cfg(windows)]
    fn handle_client_connection(
        &self,
        reader: PipeReader,
        stream: Arc<Mutex<SinkStream>>,
        peer_pid: u32,
        sandbox: bool,
    ) {
        let mut subscribed = false;
        // R2-26: client pipe sandbox chỉ thấy `*`, `assist` và app của chính nó.
        let visibility = if sandbox {
            Visibility::Sandbox {
                own_app: client_app_id(peer_pid),
            }
        } else {
            Visibility::All
        };
        let mut budget = FrameBudget::new(Instant::now());

        loop {
            if !self.running.load(Ordering::Acquire) {
                break;
            }

            // Chờ theo sự kiện: luồng ngủ trong kernel tới khi client gửi, pipe vỡ hoặc `stop()`.
            // Mỗi process có TIP giữ MỘT kết nối suốt đời, nên thăm dò (dù thưa) là CPU đánh thức
            // vô ích khi không ai gõ (AUDIT-108 mục B).
            let mut msg = match reader.read_frame() {
                PipeFrame::Eof => break,
                PipeFrame::Frame(m) => m,
            };

            // R2-26: pipe sandbox — bất kỳ ứng dụng Store nào của người dùng cũng nối được, nên
            // chỉ phục vụ tập lệnh tối thiểu (`sandbox_policy`). Lệnh bị từ chối vẫn nhận Ack
            // (client không treo chờ) và không làm gì.
            if sandbox {
                if !budget.take(Instant::now()) {
                    // Spam: đóng kết nối (client thật nối lại sau 500 ms–10 s).
                    self.sandbox_denied.fetch_add(1, Ordering::AcqRel);
                    break;
                }
                let deny = match sandbox_policy(&msg) {
                    SandboxPolicy::Allow => false,
                    SandboxPolicy::RsiOnly => match &msg {
                        Message::StyleUpdate { json } => {
                            match textvn_config::sandbox::style_drain_rsi_only(json) {
                                Some(rsi_only) => {
                                    msg = Message::StyleUpdate { json: rsi_only };
                                    false
                                }
                                None => true,
                            }
                        }
                        _ => true,
                    },
                    SandboxPolicy::Deny => true,
                };
                if deny {
                    self.sandbox_denied.fetch_add(1, Ordering::AcqRel);
                    let ok = stream
                        .lock()
                        .ok()
                        .zip(encode_frame(&Message::Ack).ok())
                        .is_some_and(|(mut file, frame)| {
                            file.write_all(&frame).is_ok() && file.flush().is_ok()
                        });
                    if !ok {
                        break;
                    }
                    continue;
                }
            }

            // PID trong wire protocol chỉ để chẩn đoán. Không bao giờ tin giá trị
            // do client tự khai báo: lấy PID từ named-pipe kernel handle để tránh
            // client giả mạo subscriber khác rồi gỡ nhầm subscription của họ.
            match &msg {
                Message::Hello { pid, .. } | Message::Subscribe { pid } if *pid != peer_pid => {
                    break;
                }
                _ => {}
            }

            let response = match msg {
                Message::Hello { pid, .. } => {
                    debug_assert_eq!(pid, peer_pid);
                    Some(self.build_snapshot_for(&visibility))
                }
                Message::GetSnapshot => Some(self.build_snapshot_for(&visibility)),
                Message::Subscribe { pid } => {
                    subscribed = true;
                    debug_assert_eq!(pid, peer_pid);
                    // R2-114: một luồng panic khi giữ lock không được chặn mọi client
                    // Subscribe về sau (poison) — dùng tiếp dữ liệu bên trong.
                    let mut subs = self.subscribers.lock().unwrap_or_else(|e| e.into_inner());
                    if !subs.iter().any(|c| Arc::ptr_eq(&c.stream, &stream)) {
                        subs.push(ClientSink {
                            stream: stream.clone(),
                            write_busy: Arc::new(AtomicBool::new(false)),
                            pending: Arc::new(Mutex::new(VecDeque::new())),
                            visibility: visibility.clone(),
                        });
                    }
                    Some(Message::Ack)
                }
                Message::ToggleViEn { app_id, enabled } => {
                    // Phát state thật sau khi lưu: persist lỗi → state cũ giữ nguyên
                    // (review R3 minor 8), TSF áp StateUpdate không so version.
                    let (actual, ver) = if app_id == "*" {
                        // Debounce chéo nguồn (E11): TIP in-process và LL hook cùng
                        // bắn một lần bấm — nguồn sau trong 250ms bị bỏ qua (chỉ
                        // phản hồi state hiện tại, không toggle lần hai).
                        if crate::try_claim_global_toggle() {
                            let r = self.svc.set_global_enabled(enabled);
                            crate::notify_tray_state_changed();
                            r
                        } else {
                            (self.svc.is_global_enabled(), self.svc.state_version())
                        }
                    } else {
                        let v = self.svc.set_app_enabled(&app_id, enabled);
                        (self.svc.is_app_enabled(&app_id), v)
                    };
                    self.broadcast_state_update(&app_id, actual, ver);
                    // Trả SNAPSHOT (state chuẩn) thay vì Ack: TIP gửi giá trị
                    // tuyệt đối tính từ state CỤC BỘ của nó — nếu lệch với tray
                    // (bấm đôi trong 250ms, tray restart…) thì response này
                    // kéo TIP về đúng state thật ngay (báo cáo 0.2.9 "icon E
                    // mà vẫn gõ tiếng Việt").
                    Some(self.build_snapshot_for(&visibility))
                }
                Message::ToggleGlobal => {
                    if crate::try_claim_global_toggle() {
                        let (enabled, ver) = self.svc.toggle_global_enabled();
                        self.broadcast_state_update("*", enabled, ver);
                        crate::notify_tray_state_changed();
                    }
                    // Trùng lần bấm — nguồn khác đã toggle trong 250ms: trả
                    // state chuẩn (snapshot) để TIP tự kéo về đúng.
                    Some(self.build_snapshot_for(&visibility))
                }
                Message::ToggleAssist { enabled } => {
                    let (actual, ver) = self.svc.set_assist_enabled(enabled);
                    self.broadcast_state_update("assist", actual, ver);
                    Some(self.build_snapshot_for(&visibility))
                }
                Message::AssistNotification { title, message } => {
                    // Kill-switch chặn cả kênh thông báo assist cũ (D20).
                    crate::assist::notify_simple(&self.svc, &title, &message);
                    Some(Message::Ack)
                }
                Message::AssistReport { issues, auto_fixed } => {
                    // Kill-switch + `assist.mode` + chống spam nằm trong
                    // `crate::assist::notify_report` (logic thuần, đã test).
                    crate::assist::notify_report(&self.svc, &issues, auto_fixed);
                    Some(Message::Ack)
                }
                Message::StyleUpdate { json } => {
                    // P7 (vòng 57): merge dữ liệu học vào config + persist +
                    // bump version và broadcast ConfigReload tới mọi adapter. Drain chỉ có số đo
                    // Dream RSI được gom/ghi âm thầm — KHÔNG reload (reload reset từ đang gõ).
                    if let Ok(Some(ver)) = crate::style_merge::merge_from_json(&self.svc, &json) {
                        self.broadcast_config_reload(ver);
                    }
                    Some(Message::Ack)
                }
                Message::ToggleMath => {
                    if let Ok((enabled, ver)) = self.svc.toggle_math_enabled() {
                        self.broadcast_config_reload(ver);
                        crate::notify_tray_state_changed();
                        let msg = if enabled {
                            crate::ui_strings_generated::TOAST_MATH_ON_HINT_WIN
                        } else {
                            crate::ui_strings_generated::TOAST_MATH_OFF_WIN
                        };
                        crate::assist::notify_simple(
                            &self.svc,
                            crate::ui_strings_generated::TOAST_MATH_TITLE_WIN,
                            msg,
                        );
                    }
                    Some(Message::Ack)
                }
                Message::CycleMathMode => {
                    if let Ok((mode, ver)) = self.svc.cycle_math_output_mode() {
                        self.broadcast_config_reload(ver);
                        crate::notify_tray_state_changed();
                        let label = match mode {
                            textvn_config::MathOutputMode::AutoByApp => {
                                crate::ui_strings_generated::MATH_MODE_AUTO_WIN
                            }
                            textvn_config::MathOutputMode::Normal => {
                                crate::ui_strings_generated::MATH_MODE_NORMAL_WIN
                            }
                            textvn_config::MathOutputMode::Latex => {
                                crate::ui_strings_generated::MATH_MODE_LATEX_WIN
                            }
                            textvn_config::MathOutputMode::UnicodeMath => {
                                crate::ui_strings_generated::MATH_MODE_UNICODEMATH_WIN
                            }
                            textvn_config::MathOutputMode::Typst => "Typst",
                        };
                        crate::assist::notify_simple(
                            &self.svc,
                            crate::ui_strings_generated::TOAST_MATH_TITLE_WIN,
                            &crate::ui_strings_generated::ui_fmt(
                                crate::ui_strings_generated::MATH_MODE_TOAST_WIN,
                                &[("label", label)],
                            ),
                        );
                    }
                    Some(Message::Ack)
                }
                Message::OpenEmojiPicker => {
                    crate::notify_open_emoji_picker();
                    Some(Message::Ack)
                }
                Message::Ping => Some(Message::Pong {
                    uptime_ms: self.uptime_ms(),
                }),
                Message::CrashReport { .. } => {
                    self.crash_counter.fetch_add(1, Ordering::Relaxed);
                    Some(Message::Ack)
                }
                Message::Shutdown => {
                    crate::notify_tray_exit_requested();
                    Some(Message::Ack)
                }
                _ => None,
            };

            if let Some(resp) = response {
                if let Ok(mut file) = stream.lock() {
                    if let Ok(frame) = encode_frame(&resp) {
                        if file.write_all(&frame).is_err() || file.flush().is_err() {
                            break;
                        }
                    }
                }
            }
        }

        if subscribed {
            let mut subs = self.subscribers.lock().unwrap_or_else(|e| e.into_inner());
            // Nhiều pipe từ CÙNG PID (TSF trong một app) có thể Subscribe.
            // Chỉ gỡ connection đã đóng, không gỡ nhầm pipe còn sống.
            subs.retain(|c| !Arc::ptr_eq(&c.stream, &stream));
        }
    }

    #[cfg(test)]
    fn build_snapshot(&self) -> Message {
        self.build_snapshot_for(&Visibility::All)
    }

    /// Snapshot theo quyền thấy của client (R2-26: client sandbox không thấy override app khác).
    fn build_snapshot_for(&self, visibility: &Visibility) -> Message {
        // `"*"` = công tắc toàn cục (cùng khóa với StateUpdate). Thiếu khóa này,
        // client kết nối sau khi người dùng tắt tiếng Việt vẫn gõ tiếng Việt.
        let mut state = self.svc.app_states();
        state.retain(|app, _| visibility.sees(app));
        state.insert("*".into(), self.svc.is_global_enabled());
        state.insert("assist".into(), self.svc.is_assist_enabled());
        Message::Snapshot {
            config_version: self.svc.config_version(),
            state,
            appdb_version: 1,
            channel: "stable".into(),
        }
    }
}

/// AUDIT-108: độ trễ trước lần tạo lại pipe thứ `failures + 1` — 50 ms nhân đôi, trần 30 s.
/// Lần lỗi đầu vẫn nhanh (pipe vừa bị đóng), lỗi kéo dài (tên do phiên khác giữ) không đánh thức CPU.
#[must_use]
pub fn create_retry_delay(failures: u32) -> Duration {
    const BASE_MS: u64 = 50;
    const MAX_MS: u64 = 30_000;
    let ms = BASE_MS.saturating_mul(1u64 << failures.min(20));
    Duration::from_millis(ms.min(MAX_MS))
}

/// PID được kernel liên kết với đầu client của named pipe. Đây là bằng chứng
/// cục bộ đáng tin cậy hơn các trường `pid` trong IPC message.
#[cfg(windows)]
fn connected_client_pid(pipe: HANDLE) -> Option<u32> {
    let mut pid = 0u32;
    let mut client_session = 0u32;
    let mut my_session = 0u32;
    // SAFETY: `pipe` là server handle còn mở sau ConnectNamedPipe và các biến nhận nằm trên stack.
    unsafe {
        GetNamedPipeClientProcessId(pipe, &mut pid).ok()?;
        GetNamedPipeClientSessionId(pipe, &mut client_session).ok()?;
        ProcessIdToSessionId(std::process::id(), &mut my_session).ok()?;
    }
    (pid != 0 && client_session == my_session).then_some(pid)
}

#[cfg(test)]
fn read_message<R: Read>(reader: &mut R) -> std::io::Result<Message> {
    let mut len_buf = [0u8; 4];
    reader.read_exact(&mut len_buf)?;
    let length = u32::from_le_bytes(len_buf) as usize;

    if length > MAX_FRAME_BYTES {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "Frame size exceeds maximum allowed bytes",
        ));
    }

    let mut frame = vec![0u8; 4 + length];
    frame[..4].copy_from_slice(&len_buf);
    reader.read_exact(&mut frame[4..])?;

    decode_exact_frame(&frame)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, format!("{e:?}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// R2-26: pipe sandbox chỉ cho đọc trạng thái + Ctrl+Shift toàn cục; tự học chỉ còn bộ đếm.
    #[test]
    fn sandbox_policy_allows_only_minimal_commands() {
        use SandboxPolicy::*;
        let allow = [
            Message::Hello {
                pid: 1,
                abi: 1,
                version: "x".into(),
            },
            Message::Subscribe { pid: 1 },
            Message::GetSnapshot,
            Message::Ping,
            Message::Pong { uptime_ms: 0 },
            Message::ToggleGlobal,
            Message::ToggleViEn {
                app_id: "*".into(),
                enabled: false,
            },
        ];
        for m in &allow {
            assert_eq!(sandbox_policy(m), Allow, "{m:?}");
        }
        assert_eq!(
            sandbox_policy(&Message::StyleUpdate { json: "{}".into() }),
            RsiOnly
        );
        let deny = [
            Message::Shutdown,
            Message::ToggleViEn {
                app_id: "chrome.exe".into(),
                enabled: false,
            },
            Message::ToggleAssist { enabled: false },
            Message::ToggleMath,
            Message::CycleMathMode,
            Message::OpenEmojiPicker,
            Message::AssistNotification {
                title: "t".into(),
                message: "m".into(),
            },
            Message::ConfigReload { version: 1 },
            Message::Ack,
        ];
        for m in &deny {
            assert_eq!(sandbox_policy(m), Deny, "{m:?}");
        }
    }

    /// R2-26: hạn mức frame mỗi giây của kết nối sandbox — reset theo cửa sổ.
    #[test]
    fn sandbox_frame_budget_resets_every_second() {
        let t0 = Instant::now();
        let mut b = FrameBudget::new(t0);
        for _ in 0..SANDBOX_MAX_FRAMES_PER_SEC {
            assert!(b.take(t0));
        }
        assert!(
            !b.take(t0 + Duration::from_millis(500)),
            "vượt hạn mức trong 1 s"
        );
        assert!(b.take(t0 + Duration::from_millis(1000)), "cửa sổ mới");
    }

    /// R2-26: client sandbox chỉ thấy `*`, `assist` và app của chính nó (không phân biệt hoa).
    #[test]
    fn sandbox_visibility_hides_other_apps() {
        let v = Visibility::Sandbox {
            own_app: Some("searchhost.exe".into()),
        };
        assert!(v.sees("*") && v.sees("assist") && v.sees("SearchHost.exe"));
        assert!(!v.sees("chrome.exe") && !v.sees("zalo.exe"));
        let none = Visibility::Sandbox { own_app: None };
        assert!(none.sees("*") && !none.sees("searchhost.exe"));
        assert!(Visibility::All.sees("chrome.exe"));

        let temp_dir =
            std::env::temp_dir().join(format!("textvn_ipc_vis_test_{}", std::process::id()));
        let svc = SvcManager::new(Some(temp_dir.clone()));
        svc.set_app_enabled("chrome.exe", false);
        svc.set_app_enabled("searchhost.exe", false);
        let server = IpcServer::new(svc);
        let Message::Snapshot { state, .. } = server.build_snapshot_for(&v) else {
            panic!("snapshot");
        };
        assert_eq!(state.get("searchhost.exe"), Some(&false));
        assert!(!state.contains_key("chrome.exe"));
        assert!(state.contains_key("*") && state.contains_key("assist"));
        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn server_builds_valid_snapshot() {
        let temp_dir = std::env::temp_dir().join(format!("textvn_ipc_test_{}", std::process::id()));
        let svc = SvcManager::new(Some(temp_dir.clone()));
        let server = IpcServer::new(svc.clone());

        svc.set_app_enabled("chrome.exe", false);

        let snap = server.build_snapshot();
        match snap {
            Message::Snapshot {
                config_version,
                state,
                appdb_version,
                channel,
            } => {
                assert_eq!(config_version, svc.config_version());
                assert_eq!(state.get("chrome.exe"), Some(&false));
                assert_eq!(state.get("*"), Some(&svc.is_global_enabled()));
                assert_eq!(state.get("assist"), Some(&svc.is_assist_enabled()));
                assert_eq!(appdb_version, 1);
                assert_eq!(channel, "stable");
            }
            _ => panic!("Expected Snapshot message"),
        }

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn frame_encoding_and_read_message_roundtrip() {
        let msg = Message::Ping;
        let frame = encode_frame(&msg).unwrap();
        let mut cursor = std::io::Cursor::new(frame);
        let decoded = read_message(&mut cursor).unwrap();
        assert_eq!(decoded, Message::Ping);

        let reload_msg = Message::ConfigReload { version: 42 };
        let frame2 = encode_frame(&reload_msg).unwrap();
        let mut cursor2 = std::io::Cursor::new(frame2);
        let decoded2 = read_message(&mut cursor2).unwrap();
        assert_eq!(decoded2, Message::ConfigReload { version: 42 });
    }

    #[test]
    fn crash_counter_increments_atomically() {
        let temp_dir =
            std::env::temp_dir().join(format!("textvn_crash_test_{}", std::process::id()));
        let svc = SvcManager::new(Some(temp_dir.clone()));
        let server = IpcServer::new(svc);

        assert_eq!(server.crash_count(), 0);
        server.crash_counter.fetch_add(1, Ordering::SeqCst);
        assert_eq!(server.crash_count(), 1);

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    /// Tên pipe riêng cho từng test — không bao giờ nối vào tray thật đang
    /// chạy trên máy dev (giữ `PIPE_NAME`), các test cũng chạy song song được.
    #[cfg(windows)]
    fn test_pipe_name(tag: &str) -> String {
        format!(r"\\.\pipe\textvn-ipc-test-{}-{tag}", std::process::id())
    }

    #[test]
    #[cfg(windows)]
    fn server_starts_and_stops_cleanly() {
        let pipe = test_pipe_name("startstop");
        let temp_dir =
            std::env::temp_dir().join(format!("textvn_startstop_test_{}", std::process::id()));
        let svc = SvcManager::new(Some(temp_dir.clone()));
        let server = IpcServer::with_pipe_name(svc, &pipe);

        assert!(!server.is_running());
        server.start();
        assert!(server.is_running());

        // Cho pipe loop vao ConnectNamedPipe
        std::thread::sleep(Duration::from_millis(50));

        // Stop phai unblock va chuyen is_running ve false sach se
        server.stop();
        assert!(!server.is_running());
        // Unblock pending ConnectNamedPipe so the worker thread observes running=false and terminates
        let _ = textvn_ipc::pipe_client_options().open(&pipe);
        std::thread::sleep(Duration::from_millis(50));

        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    /// Broadcast phải thực sự tới được subscriber qua named pipe.
    /// Regression: WIP shutdown từng gửi Ack nhưng frame broadcast không tới
    /// client khiến hook mồ côi sau khi tray thoát.
    #[test]
    #[cfg(windows)]
    fn broadcast_reaches_subscriber() {
        use std::io::Write as _;

        let pipe = test_pipe_name("bcast");
        let temp_dir =
            std::env::temp_dir().join(format!("textvn_bcast_test_{}", std::process::id()));
        let svc = SvcManager::new(Some(temp_dir.clone()));
        let server = IpcServer::with_pipe_name(svc, &pipe);
        server.start();
        std::thread::sleep(Duration::from_millis(100));

        let (tx, rx) = std::sync::mpsc::channel();
        let client_pipe = pipe.clone();
        let client = std::thread::spawn(move || {
            let mut file = None;
            for _ in 0..20 {
                if let Ok(f) = textvn_ipc::pipe_client_options().open(&client_pipe) {
                    file = Some(f);
                    break;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            let mut file = file.expect("client pipe open");
            let pid = std::process::id();
            let sub = encode_frame(&Message::Subscribe { pid }).unwrap();
            file.write_all(&sub).unwrap();
            file.flush().unwrap();

            let ack = read_message(&mut file).expect("ack frame");
            tx.send(ack).unwrap();
            let update = read_message(&mut file).expect("broadcast frame");
            tx.send(update).unwrap();
        });

        let ack = rx
            .recv_timeout(Duration::from_secs(3))
            .expect("Ack within 3s");
        assert_eq!(ack, Message::Ack);

        server.broadcast_state_update("*", false, 2);
        let update = rx
            .recv_timeout(Duration::from_secs(3))
            .expect("StateUpdate broadcast within 3s");
        match update {
            Message::StateUpdate {
                app_id,
                enabled,
                version,
            } => {
                assert_eq!(app_id, "*");
                assert!(!enabled);
                assert_eq!(version, 2);
            }
            other => panic!("expected StateUpdate, got {other:?}"),
        }

        client.join().unwrap();
        server.stop();
        let _ = textvn_ipc::pipe_client_options().open(&pipe);
        std::thread::sleep(Duration::from_millis(50));
        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    /// R2-109: một server phục vụ NHIỀU tên — pipe phiên + tên cũ cho DLL TSF bản cũ
    /// còn nạp trong app đang mở sau khi nâng cấp. Client nối qua tên nào cũng phải
    /// Subscribe được và nhận CÙNG broadcast.
    #[test]
    #[cfg(windows)]
    fn serves_every_pipe_name() {
        use std::io::Write as _;

        let names = [test_pipe_name("multi-a"), test_pipe_name("multi-b")];
        let temp_dir =
            std::env::temp_dir().join(format!("textvn_multi_test_{}", std::process::id()));
        let svc = SvcManager::new(Some(temp_dir.clone()));
        let pipes: Vec<(String, bool)> = names.iter().map(|n| (n.clone(), false)).collect();
        let server = IpcServer::with_pipes(svc, &pipes);
        server.start();
        std::thread::sleep(Duration::from_millis(100));

        let (tx, rx) = std::sync::mpsc::channel();
        let clients: Vec<_> = names
            .iter()
            .cloned()
            .map(|name| {
                let tx = tx.clone();
                std::thread::spawn(move || {
                    let mut file = None;
                    for _ in 0..20 {
                        if let Ok(f) = textvn_ipc::pipe_client_options().open(&name) {
                            file = Some(f);
                            break;
                        }
                        std::thread::sleep(Duration::from_millis(50));
                    }
                    let mut file = file.expect("client pipe open");
                    let sub = encode_frame(&Message::Subscribe {
                        pid: std::process::id(),
                    })
                    .unwrap();
                    file.write_all(&sub).unwrap();
                    file.flush().unwrap();
                    tx.send(read_message(&mut file).expect("ack frame"))
                        .unwrap();
                    tx.send(read_message(&mut file).expect("broadcast frame"))
                        .unwrap();
                })
            })
            .collect();

        for _ in &names {
            let ack = rx
                .recv_timeout(Duration::from_secs(3))
                .expect("Ack within 3s");
            assert_eq!(ack, Message::Ack);
        }
        server.broadcast_config_reload(7);
        for _ in &names {
            let update = rx
                .recv_timeout(Duration::from_secs(3))
                .expect("broadcast within 3s on every pipe name");
            assert_eq!(update, Message::ConfigReload { version: 7 });
        }

        for client in clients {
            client.join().unwrap();
        }
        server.stop();
        for name in &names {
            let _ = textvn_ipc::pipe_client_options().open(name);
        }
        std::thread::sleep(Duration::from_millis(50));
        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    /// ToggleViEn("*") phải trả SNAPSHOT (state chuẩn) chứ không chỉ Ack —
    /// TIP nhận snapshot để tự kéo về đúng state khi bị debounce bỏ qua.
    #[cfg(windows)]
    #[test]
    fn toggle_global_responds_with_authoritative_snapshot() {
        use std::io::Write as _;
        // E82/G23: không chồng cửa sổ chống dội toàn cục với test khác (sandbox_e2e).
        let _toggle_lock = crate::GLOBAL_TOGGLE_TEST_LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        let pipe = test_pipe_name("tgl");
        let temp_dir = std::env::temp_dir().join(format!("textvn_tgl_test_{}", std::process::id()));
        let svc = SvcManager::new(Some(temp_dir.clone()));
        let server = IpcServer::with_pipe_name(svc, &pipe);
        server.start();
        std::thread::sleep(Duration::from_millis(100));

        let client_pipe = pipe.clone();
        let client = std::thread::spawn(move || {
            let mut file = None;
            for _ in 0..20 {
                if let Ok(f) = textvn_ipc::pipe_client_options().open(&client_pipe) {
                    file = Some(f);
                    break;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            let mut file = file.expect("client pipe open");
            let pid = std::process::id();
            let sub = encode_frame(&Message::Subscribe { pid }).unwrap();
            file.write_all(&sub).unwrap();
            file.flush().unwrap();
            let _ = read_message(&mut file).expect("ack");
            let toggle = encode_frame(&Message::ToggleViEn {
                app_id: "*".into(),
                enabled: false,
            })
            .unwrap();
            file.write_all(&toggle).unwrap();
            file.flush().unwrap();
            read_message(&mut file).expect("snapshot response")
        });

        let resp = client.join().expect("client thread");
        match resp {
            Message::Snapshot { state, .. } => {
                assert!(
                    state.contains_key("*"),
                    "snapshot phải chứa global state '*'"
                );
            }
            other => panic!("expected Snapshot, got {other:?}"),
        }
        server.stop();
        let _ = textvn_ipc::pipe_client_options().open(&pipe);
        std::thread::sleep(Duration::from_millis(50));
        // E183: thư mục cấu hình tạm theo pid phải xoá khi xong (mỗi lần chạy test để lại một thư mục).
        let _ = std::fs::remove_dir_all(&temp_dir);
        assert!(
            !temp_dir.exists(),
            "E183: thư mục tạm của test phải được xoá"
        );
    }

    /// AUDIT-108 dương: lần lỗi đầu thử lại nhanh (50 ms), tăng gấp đôi mỗi lần.
    /// âm: lỗi kéo dài không còn đánh thức 20 lần/giây; biên: trần 30 s, không tràn với số lỗi lớn.
    #[test]
    fn audit108_tao_pipe_loi_gian_nhip_thu_lai() {
        assert_eq!(create_retry_delay(0), Duration::from_millis(50));
        assert_eq!(create_retry_delay(1), Duration::from_millis(100));
        assert_eq!(create_retry_delay(4), Duration::from_millis(800));
        assert!(create_retry_delay(8) >= Duration::from_secs(10));
        assert_eq!(create_retry_delay(10), Duration::from_secs(30));
        assert_eq!(create_retry_delay(u32::MAX), Duration::from_secs(30));
    }

    /// Mở một client đồng bộ tới `pipe` (thử lại tới 1 s) và gửi một khung.
    #[cfg(windows)]
    fn test_client(pipe: &str) -> std::fs::File {
        for _ in 0..40 {
            if let Ok(f) = textvn_ipc::pipe_client_options().open(pipe) {
                return f;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        panic!("cannot connect to pipe {pipe}");
    }

    #[cfg(windows)]
    fn send_frame(file: &mut std::fs::File, msg: &Message) {
        use std::io::Write as _;
        file.write_all(&encode_frame(msg).unwrap()).unwrap();
        file.flush().unwrap();
    }

    /// AUDIT-108 mục B (dương): chờ theo sự kiện, không thăm dò — client im lặng lâu rồi gửi vẫn
    /// được phục vụ NGAY (không còn nhịp 250 ms), và nhiều khung liên tiếp đều được trả lời.
    #[test]
    #[cfg(windows)]
    fn event_wait_serves_after_long_idle_without_poll_delay() {
        let pipe = test_pipe_name("evidle");
        let dir = std::env::temp_dir().join(format!("textvn_evidle_{}", std::process::id()));
        let server = IpcServer::with_pipe_name(SvcManager::new(Some(dir.clone())), &pipe);
        server.start();
        let mut c = test_client(&pipe);
        send_frame(&mut c, &Message::Ping);
        assert!(matches!(read_message(&mut c), Ok(Message::Pong { .. })));
        std::thread::sleep(Duration::from_millis(800)); // rảnh: luồng handler ngủ trong kernel
        for _ in 0..5 {
            let t = Instant::now();
            send_frame(&mut c, &Message::Ping);
            assert!(matches!(read_message(&mut c), Ok(Message::Pong { .. })));
            assert!(
                t.elapsed() < Duration::from_millis(150),
                "reply after idle must be immediate, measured {:?}",
                t.elapsed()
            );
        }
        server.stop();
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// (biên) Một khung dài hơn buffer một lần đọc + khung gửi từng mảnh (2 byte rồi phần còn lại)
    /// vẫn ghép đúng — chờ sự kiện không được làm mất khung bị chia.
    #[test]
    #[cfg(windows)]
    fn event_wait_reassembles_split_frames() {
        use std::io::Write as _;
        let pipe = test_pipe_name("evsplit");
        let dir = std::env::temp_dir().join(format!("textvn_evsplit_{}", std::process::id()));
        let server = IpcServer::with_pipe_name(SvcManager::new(Some(dir.clone())), &pipe);
        server.start();
        let mut c = test_client(&pipe);
        let frame = encode_frame(&Message::Ping).unwrap();
        c.write_all(&frame[..2]).unwrap();
        c.flush().unwrap();
        std::thread::sleep(Duration::from_millis(200));
        c.write_all(&frame[2..frame.len() - 1]).unwrap();
        c.flush().unwrap();
        std::thread::sleep(Duration::from_millis(200));
        c.write_all(&frame[frame.len() - 1..]).unwrap();
        c.flush().unwrap();
        assert!(matches!(read_message(&mut c), Ok(Message::Pong { .. })));
        server.stop();
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// (âm) Header gửi rồi ngừng: handler đóng kết nối sau `FRAME_STALL` thay vì giữ luồng vô hạn;
    /// khung quá cỡ cũng bị đóng ngay.
    #[test]
    #[cfg(windows)]
    fn event_wait_closes_stalled_and_oversized_frames() {
        use std::io::Write as _;
        let pipe = test_pipe_name("evstall");
        let dir = std::env::temp_dir().join(format!("textvn_evstall_{}", std::process::id()));
        let server = IpcServer::with_pipe_name(SvcManager::new(Some(dir.clone())), &pipe);
        server.start();

        // Quá cỡ: đóng ngay.
        let mut big = test_client(&pipe);
        big.write_all(&u32::MAX.to_le_bytes()).unwrap();
        big.flush().unwrap();
        assert!(
            read_message(&mut big).is_err(),
            "oversized frame must be closed"
        );

        // Header cho 100 byte nhưng không gửi payload.
        let mut stalled = test_client(&pipe);
        stalled.write_all(&100u32.to_le_bytes()).unwrap();
        stalled.flush().unwrap();
        let t = Instant::now();
        assert!(
            read_message(&mut stalled).is_err(),
            "stalled frame must be closed"
        );
        let waited = t.elapsed();
        assert!(
            waited >= FRAME_STALL - Duration::from_millis(500)
                && waited < FRAME_STALL + Duration::from_secs(3),
            "close after ~{FRAME_STALL:?}, measured {waited:?}"
        );
        server.stop();
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// (biên) `stop()` đánh thức handler đang chờ vô hạn: client còn nối mà luồng vẫn thoát
    /// (`active_clients` về 0) và pipe đóng — trước đây phải đợi nhịp thăm dò.
    #[test]
    #[cfg(windows)]
    fn event_wait_stop_wakes_idle_handlers() {
        let pipe = test_pipe_name("evstop");
        let dir = std::env::temp_dir().join(format!("textvn_evstop_{}", std::process::id()));
        let server = IpcServer::with_pipe_name(SvcManager::new(Some(dir.clone())), &pipe);
        server.start();
        let mut a = test_client(&pipe);
        let mut b = test_client(&pipe);
        for c in [&mut a, &mut b] {
            send_frame(c, &Message::Ping);
            assert!(matches!(read_message(c), Ok(Message::Pong { .. })));
        }
        assert_eq!(server.active_clients(), 2);
        server.stop();
        let t = Instant::now();
        while server.active_clients() != 0 && t.elapsed() < Duration::from_secs(2) {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(server.active_clients(), 0, "stop() must wake every handler");
        assert!(read_message(&mut a).is_err(), "pipe must close after stop");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// (âm) Client đóng kết nối: handler thoát ngay (không treo chờ), `active_clients` về 0.
    #[test]
    #[cfg(windows)]
    fn event_wait_client_close_releases_handler() {
        let pipe = test_pipe_name("evclose");
        let dir = std::env::temp_dir().join(format!("textvn_evclose_{}", std::process::id()));
        let server = IpcServer::with_pipe_name(SvcManager::new(Some(dir.clone())), &pipe);
        server.start();
        let mut c = test_client(&pipe);
        send_frame(&mut c, &Message::Ping);
        assert!(matches!(read_message(&mut c), Ok(Message::Pong { .. })));
        assert_eq!(server.active_clients(), 1);
        drop(c);
        let t = Instant::now();
        while server.active_clients() != 0 && t.elapsed() < Duration::from_secs(2) {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(server.active_clients(), 0);
        server.stop();
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Đo thủ công (chạy riêng: `cargo test -p textvn-tray event_wait_idle_cpu -- --ignored
    /// --nocapture`): 30 client rảnh trong 3 giây ⇒ CPU tiến trình gần 0 (trước: ~0,4 % một lõi).
    #[test]
    #[cfg(windows)]
    #[ignore = "CPU measurement must run alone"]
    fn event_wait_idle_cpu() {
        use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
        fn cpu_100ns() -> u64 {
            let (mut c, mut e, mut k, mut u) = (
                windows::Win32::Foundation::FILETIME::default(),
                windows::Win32::Foundation::FILETIME::default(),
                windows::Win32::Foundation::FILETIME::default(),
                windows::Win32::Foundation::FILETIME::default(),
            );
            unsafe { GetProcessTimes(GetCurrentProcess(), &mut c, &mut e, &mut k, &mut u) }
                .unwrap();
            let f = |t: windows::Win32::Foundation::FILETIME| {
                (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime)
            };
            f(k) + f(u)
        }
        let pipe = test_pipe_name("evcpu");
        let dir = std::env::temp_dir().join(format!("textvn_evcpu_{}", std::process::id()));
        let server = IpcServer::with_pipe_name(SvcManager::new(Some(dir.clone())), &pipe);
        server.start();
        let mut clients: Vec<_> = (0..30).map(|_| test_client(&pipe)).collect();
        for c in &mut clients {
            send_frame(c, &Message::Ping);
            assert!(matches!(read_message(c), Ok(Message::Pong { .. })));
        }
        std::thread::sleep(Duration::from_millis(300));
        let before = cpu_100ns();
        std::thread::sleep(Duration::from_secs(3));
        let used_ms = (cpu_100ns() - before) / 10_000;
        println!("process CPU with 30 idle clients over 3 s: {used_ms} ms");
        assert!(
            used_ms < 15,
            "idle must be ~0 CPU, measured {used_ms} ms/3 s"
        );
        server.stop();
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// E172 (dương/biên): subscriber #1 tắc luồng ghi không được chặn `broadcast_shutdown`
    /// (hạn 200 ms) gửi `Message::Shutdown` tới subscriber #2 khoẻ mạnh.
    #[test]
    #[cfg(windows)]
    fn e172_stalled_subscriber_does_not_block_shutdown_to_healthy_peer() {
        let pipe = test_pipe_name("e172_stall");
        let dir = std::env::temp_dir().join(format!("textvn_e172_stall_{}", std::process::id()));
        let server = IpcServer::with_pipe_name(SvcManager::new(Some(dir.clone())), &pipe);
        server.start();

        let mut stalled = test_client(&pipe);
        send_frame(
            &mut stalled,
            &Message::Subscribe {
                pid: std::process::id(),
            },
        );
        assert!(matches!(read_message(&mut stalled), Ok(Message::Ack)));

        let mut healthy = test_client(&pipe);
        send_frame(
            &mut healthy,
            &Message::Subscribe {
                pid: std::process::id(),
            },
        );
        assert!(matches!(read_message(&mut healthy), Ok(Message::Ack)));

        // Giữ mutex stream của subscriber #1 để mô phỏng luồng ghi đang kẹt trong kernel WriteFile.
        let stalled_stream = server
            .subscribers
            .lock()
            .unwrap()
            .first()
            .map(|c| Arc::clone(&c.stream))
            .expect("must have stalled subscriber");
        let hold = std::thread::spawn(move || {
            let _guard = stalled_stream.lock().unwrap();
            std::thread::sleep(Duration::from_millis(600));
        });
        std::thread::sleep(Duration::from_millis(30));

        let t = Instant::now();
        server.broadcast_shutdown();
        let got = read_message(&mut healthy);
        assert!(
            matches!(got, Ok(Message::Shutdown)),
            "healthy subscriber must still receive Shutdown quickly, got {got:?}"
        );
        assert!(
            t.elapsed() < Duration::from_secs(1),
            "shutdown must not wait sequentially on stalled subscriber"
        );

        server.stop();
        let _ = hold.join();
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// E172 (âm/biên): khi pipe phiên bị chiếm giữ (`FILE_FLAG_FIRST_PIPE_INSTANCE` khiến tạo pipe
    /// lỗi), `IpcServer` không chiếm quyền và `stop()` đánh thức vòng retry ngay (không ngủ 30 s).
    #[test]
    #[cfg(windows)]
    fn e172_stop_wakes_create_retry_immediately() {
        let pipe = test_pipe_name("e172_squat");
        let pipe_w: Vec<u16> = pipe.encode_utf16().chain(Some(0)).collect();
        let holder = unsafe {
            CreateNamedPipeW(
                PCWSTR(pipe_w.as_ptr()),
                PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT,
                PIPE_UNLIMITED_INSTANCES,
                1024,
                1024,
                0,
                None,
            )
        };
        assert!(
            !holder.is_invalid(),
            "test holder must create first pipe instance"
        );

        let dir = std::env::temp_dir().join(format!("textvn_e172_squat_{}", std::process::id()));
        let server = IpcServer::with_pipe_name(SvcManager::new(Some(dir.clone())), &pipe);
        server.start();
        // Đủ lâu để vào pha retry backoff sau lỗi CreateNamedPipeW nhiều lần.
        std::thread::sleep(Duration::from_millis(250));
        let t = Instant::now();
        server.stop();
        assert!(
            t.elapsed() < Duration::from_millis(200),
            "stop() must wake create retry immediately"
        );
        assert!(!server.is_running());

        let _ = unsafe { CloseHandle(holder) };
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// E172 (dương): client cùng phiên vượt qua kiểm tra `GetNamedPipeClientSessionId`
    /// trong `connected_client_pid` và trao đổi Ping/Pong thành công.
    #[test]
    #[cfg(windows)]
    fn e172_connected_client_session_matches_self() {
        let pipe = test_pipe_name("e172_sess");
        let dir = std::env::temp_dir().join(format!("textvn_e172_sess_{}", std::process::id()));
        let server = IpcServer::with_pipe_name(SvcManager::new(Some(dir.clone())), &pipe);
        server.start();

        let mut c = test_client(&pipe);
        send_frame(&mut c, &Message::Ping);
        assert!(matches!(read_message(&mut c), Ok(Message::Pong { .. })));

        server.stop();
        let _ = std::fs::remove_dir_all(&dir);
    }
}
