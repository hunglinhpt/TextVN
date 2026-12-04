// SPDX-License-Identifier: GPL-3.0-or-later
//! `cargo board` / `cargo xtask board` — bảng điều phối nhiều agent (G21, `coordination/README.md`).
//!
//! Crate **độc lập với build sản phẩm** (BOARD-1, E83): KHÔNG phụ thuộc `textvn-core` hay crate
//! nào khác — chỉ `std` — nên WIP dở của một agent không chặn điều phối của mọi agent nữa
//! (`cargo run -p textvn-board -- status`, hoặc `cargo install --path board` một lần rồi gọi
//! `cargo board status`). `cargo xtask board` vẫn dùng chung thư viện này (G22 — một nguồn).
//!
//! Một tệp DUY NHẤT `coordination/board.jsonl`, **append-only**, mỗi dòng một sự kiện JSON phẳng
//! (mọi giá trị là chuỗi). Được git theo dõi với `merge=union` (`.gitattributes`) ⇒ agent trên
//! máy khác thấy sau khi push và hai bên cùng nối dòng không bao giờ xung đột; agent chung một
//! checkout thấy NGAY. Mọi lệnh ghi giữ **khoá tệp độc quyền của OS** (`File::lock`) trong suốt
//! đọc-kiểm-ghi ⇒ hai agent không thể cùng nhận một task.
//!
//! Trạng thái (ai giữ task, tệp nào đang được giữ chỗ, thư chưa đọc, ai giữ khoá phát hành) được
//! TÍNH từ chuỗi sự kiện — không sửa dòng cũ. Không crate ngoài (chính sách crate này: chỉ `std`).

use std::collections::BTreeMap;
use std::fs::OpenOptions;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Đường dẫn mặc định (tính từ gốc repo — xtask chạy ở gốc như mọi lệnh khác).
pub const BOARD_PATH: &str = "coordination/board.jsonl";
/// Lease mặc định (giờ) của giữ chỗ tệp / khoá phát hành. Task KHÔNG còn lease giờ — xem G25.
pub const RESERVE_LEASE_H: u64 = 4;
pub const RM_LEASE_H: u64 = 6;
/// G25 (chủ repo 2026-11-29): một BLOCK làm việc = 30 phút. Người giữ task phải `report`
/// (đang làm gì · ở đâu · tình hình) trong vòng một block kể từ lúc nhận / lần báo cáo trước;
/// không báo cáo ⇒ agent khác được tiếp quản. Cần thêm thời gian ⇒ `extend` xin block kế.
pub const BLOCK_SECS: u64 = 30 * 60;
/// G25: tối đa 3 block (90 phút) mỗi lượt nhận; hết thì `release` kèm tiến độ (không tự gia hạn).
pub const MAX_BLOCKS: u64 = 3;
/// G25 có hiệu lực từ mốc này. Task nhận TRƯỚC mốc được tính như nhận đúng mốc (ân hạn một
/// block để kịp báo cáo) — luật mới không cướp việc đang làm ngay lúc ra đời.
pub const G25_EPOCH: u64 = 1795950391;
/// G25: mỗi trường báo cáo phải có nội dung thật (không phải `1`/`ok`).
pub const REPORT_MIN_CHARS: usize = 8;
/// Kế hoạch có thẻ task `**<TASK> · … (…, Dep: A, B)**` — nguồn DoR cho `claim` (E95).
pub const PLAN_PATH: &str = "docs/10-shared/P0-7-TASKS-ARM-SF.md";
/// G27 mở rộng (chủ repo 2026-12-02): nhánh dài hạn — KHÔNG cần khai báo, không bao giờ dọn.
/// Mọi nhánh khác (remote + local, kể cả nhánh bot tạo) muốn tồn tại phải `branch-keep` (lý do · giữ
/// tới khi nào · khi nào kiểm lại); xong / hết việc ⇒ xoá nhánh + `branch-drop`.
pub const PROTECTED_BRANCHES: [&str; 2] = ["main", "approved"];
/// Một khai báo giữ nhánh tối đa 7 ngày — cần lâu hơn thì khai báo lại (để lại dấu vết, buộc xem lại).
pub const BRANCH_KEEP_MAX_SECS: u64 = 7 * 86_400;

pub type Event = BTreeMap<String, String>;

// ---------------------------------------------------------------- JSON phẳng (chuỗi)

pub fn encode(ev: &Event) -> String {
    let mut out = String::from("{");
    for (i, (k, v)) in ev.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        push_str(&mut out, k);
        out.push(':');
        push_str(&mut out, v);
    }
    out.push('}');
    out
}

fn push_str(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Đọc một object JSON phẳng chỉ có giá trị chuỗi. Dòng không hợp lệ ⇒ `None` (bỏ qua, cảnh báo).
pub fn decode(line: &str) -> Option<Event> {
    let mut it = line.trim().chars().peekable();
    let mut ev = Event::new();
    skip_ws(&mut it);
    if it.next()? != '{' {
        return None;
    }
    skip_ws(&mut it);
    if it.peek() == Some(&'}') {
        it.next();
        return Some(ev);
    }
    loop {
        skip_ws(&mut it);
        let k = read_str(&mut it)?;
        skip_ws(&mut it);
        if it.next()? != ':' {
            return None;
        }
        skip_ws(&mut it);
        let v = read_str(&mut it)?;
        ev.insert(k, v);
        skip_ws(&mut it);
        match it.next()? {
            ',' => continue,
            '}' => break,
            _ => return None,
        }
    }
    skip_ws(&mut it);
    it.next().is_none().then_some(ev)
}

fn skip_ws(it: &mut std::iter::Peekable<std::str::Chars<'_>>) {
    while it.peek().is_some_and(|c| c.is_whitespace()) {
        it.next();
    }
}

fn read_str(it: &mut std::iter::Peekable<std::str::Chars<'_>>) -> Option<String> {
    if it.next()? != '"' {
        return None;
    }
    let mut s = String::new();
    loop {
        match it.next()? {
            '"' => return Some(s),
            '\\' => match it.next()? {
                '"' => s.push('"'),
                '\\' => s.push('\\'),
                '/' => s.push('/'),
                'n' => s.push('\n'),
                'r' => s.push('\r'),
                't' => s.push('\t'),
                'b' => s.push('\u{8}'),
                'f' => s.push('\u{c}'),
                'u' => {
                    let hi = read_hex4(it)?;
                    let cp = if (0xD800..0xDC00).contains(&hi) {
                        if it.next()? != '\\' || it.next()? != 'u' {
                            return None;
                        }
                        let lo = read_hex4(it)?;
                        if !(0xDC00..0xE000).contains(&lo) {
                            return None;
                        }
                        0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00)
                    } else {
                        hi
                    };
                    s.push(char::from_u32(cp)?);
                }
                _ => return None,
            },
            c => s.push(c),
        }
    }
}

fn read_hex4(it: &mut std::iter::Peekable<std::str::Chars<'_>>) -> Option<u32> {
    let mut v = 0u32;
    for _ in 0..4 {
        v = v * 16 + it.next()?.to_digit(16)?;
    }
    Some(v)
}

// ---------------------------------------------------------------- thời gian

pub fn now_epoch() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// `YYYY-MM-DDTHH:MM:SSZ` từ giây Unix (thuật toán civil-from-days, không crate ngoài).
pub fn iso_utc(epoch: u64) -> String {
    let days = (epoch / 86_400) as i64;
    let rem = epoch % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

/// Khoảng thời gian `30m` / `6h` / `2d` ⇒ giây (> 0). Thiếu đơn vị, số 0, số âm, chữ lạ ⇒ `None`.
#[must_use]
pub fn parse_span(s: &str) -> Option<u64> {
    let s = s.trim();
    let unit = s.chars().last()?;
    let num = &s[..s.len() - unit.len_utf8()];
    if num.is_empty() || !num.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let mul = match unit {
        'm' => 60,
        'h' => 3600,
        'd' => 86_400,
        _ => return None,
    };
    num.parse::<u64>().ok()?.checked_mul(mul).filter(|&v| v > 0)
}

// ---------------------------------------------------------------- trạng thái tính từ sự kiện

/// G27 mở rộng: khai báo giữ một nhánh — ai, vì sao, giữ tới khi nào, khi nào kiểm lại.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchKeep {
    pub agent: String,
    pub task: String,
    pub reason: String,
    pub since: u64,
    /// Hết hạn giữ — qua mốc này nhánh phải đã xoá hoặc được khai báo lại.
    pub until: u64,
    /// Mốc kiểm lại (≤ `until`): người khai báo xem nhánh đã xong để xoá / chốt chưa.
    pub recheck: u64,
}

/// Phân loại một nhánh khi soát dọn (G27 mở rộng). Hàm thuần — test được không cần git.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BranchVerdict {
    /// `main` / `approved`.
    Protected,
    /// Đã nằm trọn trong `origin/main` ⇒ xoá nhánh (+ `branch-drop` nếu có khai báo).
    Merged,
    /// Chưa khai báo giữ ⇒ khai báo (`branch-keep`) hoặc xoá.
    Undeclared,
    /// Khai báo đã hết hạn ⇒ xoá hoặc khai báo lại.
    Expired,
    /// Tới mốc kiểm lại ⇒ người khai báo xem xoá / chốt được chưa, hoặc khai báo lại.
    RecheckDue,
    /// Còn hạn, chưa tới mốc kiểm lại.
    Kept,
}

#[must_use]
pub fn branch_verdict(st: &State, branch: &str, merged: bool, now: u64) -> BranchVerdict {
    if PROTECTED_BRANCHES.contains(&branch) {
        return BranchVerdict::Protected;
    }
    if merged {
        return BranchVerdict::Merged;
    }
    match st.branch_keeps.get(branch) {
        None => BranchVerdict::Undeclared,
        Some(k) if now >= k.until => BranchVerdict::Expired,
        Some(k) if now >= k.recheck => BranchVerdict::RecheckDue,
        Some(_) => BranchVerdict::Kept,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Claim {
    pub agent: String,
    pub since: u64,
    /// Hạn báo cáo kế tiếp (G25) = min(lần báo cáo cuối + 1 block, hết block đã cấp). Qua mốc này
    /// mà chưa báo cáo ⇒ agent khác được `claim` (tiếp quản). Với khoá phát hành: lease giờ.
    pub expires: u64,
    pub msg: String,
    /// G25: mốc bắt đầu tính block (= lúc nhận; task nhận trước `G25_EPOCH` tính từ mốc đó).
    pub window_start: u64,
    /// G25: số block đã cấp (1 khi nhận; `extend` +1; tối đa `MAX_BLOCKS`).
    pub blocks: u64,
    /// G25: lần báo cáo gần nhất (lúc nhận cũng tính là báo cáo đầu).
    pub last_report: u64,
    /// G25: nội dung báo cáo gần nhất "đang làm · ở đâu · tình hình".
    pub report: String,
}

impl Claim {
    fn task_claim(agent: String, t: u64, msg: String) -> Self {
        let start = t.max(G25_EPOCH);
        let mut c = Claim {
            agent,
            since: t,
            expires: 0,
            msg,
            window_start: start,
            blocks: 1,
            last_report: start,
            report: String::new(),
        };
        c.refresh();
        c
    }

    /// G25: hết toàn bộ thời gian đã cấp.
    pub fn deadline(&self) -> u64 {
        self.window_start + self.blocks * BLOCK_SECS
    }

    fn refresh(&mut self) {
        self.expires = (self.last_report + BLOCK_SECS).min(self.deadline());
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reservation {
    pub agent: String,
    pub path: String,
    pub task: String,
    pub expires: u64,
}

#[derive(Debug, Default, Clone)]
pub struct State {
    /// task → người giữ (kể cả đã hết hạn — `expires` cho biết).
    pub claims: BTreeMap<String, Claim>,
    /// task → trạng thái cuối khi nhả (`done`/`abandoned`/`blocked`) + commit.
    pub finished: BTreeMap<String, (String, String)>,
    pub reservations: Vec<Reservation>,
    pub rm_lock: Option<Claim>,
    /// agent → vị trí (trong `events` đã sắp) của lần `ack` cuối — thư đứng SAU mới là chưa đọc
    /// (so theo vị trí, không theo giây: thư tới cùng giây sau `ack` vẫn hiện).
    pub last_ack: BTreeMap<String, usize>,
    /// G27 mở rộng: nhánh → khai báo giữ lại còn ghi nhận (kể cả đã quá hạn — `until` cho biết).
    pub branch_keeps: BTreeMap<String, BranchKeep>,
    pub events: Vec<Event>,
}

fn field<'a>(ev: &'a Event, k: &str) -> &'a str {
    ev.get(k).map(String::as_str).unwrap_or("")
}

fn epoch_of(ev: &Event) -> u64 {
    field(ev, "epoch").parse().unwrap_or(0)
}

fn lease_secs(ev: &Event, default_h: u64) -> u64 {
    field(ev, "lease_h")
        .parse::<u64>()
        .unwrap_or(default_h)
        .clamp(1, 72)
        * 3600
}

/// Chuẩn hoá đường dẫn tệp để so giữ chỗ: `\` → `/`, bỏ `./` đầu.
pub fn norm_path(p: &str) -> String {
    let s = p.replace('\\', "/");
    s.trim_start_matches("./").to_string()
}

/// `pattern` giữ chỗ cho `path`? Hỗ trợ: đúng tên, thư mục kết thúc `/`, đuôi `*`.
pub fn path_matches(pattern: &str, path: &str) -> bool {
    let (pat, p) = (norm_path(pattern), norm_path(path));
    if let Some(prefix) = pat.strip_suffix('*') {
        p.starts_with(prefix)
    } else if pat.ends_with('/') {
        p.starts_with(&pat)
    } else {
        p == pat
    }
}

pub fn derive(mut events: Vec<Event>) -> State {
    // merge=union có thể xen dòng của hai máy — sắp ổn định theo thời gian (cùng giây giữ thứ tự tệp).
    events.sort_by_key(epoch_of);
    let mut st = State::default();
    for (idx, ev) in events.iter().enumerate() {
        let t = epoch_of(ev);
        let agent = field(ev, "agent").to_string();
        let task = field(ev, "task").to_string();
        match field(ev, "kind") {
            "claim" => {
                st.finished.remove(&task);
                // E109: tiếp quản ⇒ giữ chỗ của chủ cũ cho task này hết hiệu lực (không chờ lease giờ).
                if let Some(prev) = st.claims.get(&task).filter(|c| c.agent != agent) {
                    let prev = prev.agent.clone();
                    st.reservations
                        .retain(|r| !(r.agent == prev && r.task == task));
                }
                st.claims.insert(
                    task,
                    Claim::task_claim(agent, t, field(ev, "msg").to_string()),
                );
            }
            // G25: `report` (và `heartbeat` — tên cũ) = báo cáo trong block; `extend` = báo cáo + xin
            // thêm một block (tối đa `MAX_BLOCKS`).
            "heartbeat" | "report" | "extend" => {
                if let Some(c) = st.claims.get_mut(&task).filter(|c| c.agent == agent) {
                    c.last_report = t.max(c.window_start);
                    if field(ev, "kind") == "extend" {
                        c.blocks = (c.blocks + 1).min(MAX_BLOCKS);
                    }
                    let parts = [field(ev, "doing"), field(ev, "where"), field(ev, "state")];
                    if parts.iter().any(|p| !p.is_empty()) {
                        c.report = parts.join(" · ");
                    }
                    c.refresh();
                }
                for r in st.reservations.iter_mut().filter(|r| r.agent == agent) {
                    r.expires = r.expires.max(t + RESERVE_LEASE_H * 3600);
                }
            }
            "handoff" => {
                if let Some(c) = st.claims.get_mut(&task) {
                    *c = Claim::task_claim(
                        field(ev, "to").to_string(),
                        t,
                        field(ev, "msg").to_string(),
                    );
                }
            }
            "release" => {
                st.claims.remove(&task);
                st.finished.insert(
                    task.clone(),
                    (
                        field(ev, "status").to_string(),
                        field(ev, "commit").to_string(),
                    ),
                );
                // E109: task đã nhả ⇒ MỌI giữ chỗ gắn với nó hết hiệu lực (kể cả của chủ cũ trước khi bị
                // tiếp quản) — trước đây chỉ bỏ của người nhả, phần còn lại "sống lại" theo lease giờ.
                st.reservations.retain(|r| r.task != task);
            }
            "reserve" => {
                for p in field(ev, "paths").split(';').filter(|p| !p.is_empty()) {
                    st.reservations
                        .retain(|r| !(r.agent == agent && r.path == norm_path(p)));
                    st.reservations.push(Reservation {
                        agent: agent.clone(),
                        path: norm_path(p),
                        task: task.clone(),
                        expires: t + lease_secs(ev, RESERVE_LEASE_H),
                    });
                }
            }
            "unreserve" => {
                let paths: Vec<String> = field(ev, "paths")
                    .split(';')
                    .filter(|p| !p.is_empty())
                    .map(norm_path)
                    .collect();
                st.reservations.retain(|r| {
                    !(r.agent == agent && (paths.is_empty() || paths.contains(&r.path)))
                });
            }
            "rm-lock" => {
                st.rm_lock = Some(Claim {
                    agent,
                    since: t,
                    expires: t + lease_secs(ev, RM_LEASE_H),
                    msg: field(ev, "msg").to_string(),
                    window_start: t,
                    blocks: 0,
                    last_report: t,
                    report: String::new(),
                });
            }
            "rm-unlock" => {
                if st.rm_lock.as_ref().is_some_and(|l| l.agent == agent) {
                    st.rm_lock = None;
                }
            }
            "ack" => {
                st.last_ack.insert(agent, idx);
            }
            "branch-keep" => {
                let branch = field(ev, "branch");
                if !branch.is_empty() {
                    st.branch_keeps.insert(
                        branch.to_string(),
                        BranchKeep {
                            agent,
                            task,
                            reason: field(ev, "msg").to_string(),
                            since: t,
                            until: field(ev, "until_epoch").parse().unwrap_or(t),
                            recheck: field(ev, "recheck_epoch").parse().unwrap_or(t),
                        },
                    );
                }
            }
            "branch-drop" => {
                st.branch_keeps.remove(field(ev, "branch"));
            }
            _ => {}
        }
    }
    st.events = events;
    st
}

/// Thư chưa đọc của `agent` (gửi riêng hoặc `*`, không tính thư chính mình gửi).
pub fn inbox<'a>(st: &'a State, agent: &str) -> Vec<&'a Event> {
    let after = st.last_ack.get(agent).map(|i| i + 1).unwrap_or(0);
    st.events
        .iter()
        .skip(after)
        .filter(|e| {
            matches!(
                field(e, "kind"),
                "notify" | "handoff" | "review-request" | "rm-lock" | "rm-unlock"
            ) || (field(e, "kind") == "claim" && !field(e, "takeover_from").is_empty())
        })
        .filter(|e| field(e, "agent") != agent)
        .filter(|e| {
            let to = field(e, "to");
            to == agent || to == "*" || to.is_empty()
        })
        .collect()
}

/// G26 (pub/sub): sự kiện cần agent PHẢN HỒI — thư gửi riêng mình hoặc `*` (notify, handoff, review-request,
/// rm-lock/rm-unlock) và tiếp quản task của mình (`claim` có `takeover_from` = mình).
#[must_use]
pub fn needs_reply(e: &Event, agent: &str) -> bool {
    if field(e, "agent") == agent {
        return false;
    }
    let kind = field(e, "kind");
    let to = field(e, "to");
    let addressed = to == agent || to == "*" || to.is_empty();
    (matches!(
        kind,
        "notify" | "handoff" | "review-request" | "rm-lock" | "rm-unlock"
    ) && addressed)
        || (kind == "claim" && field(e, "takeover_from") == agent)
}

/// G26: con trỏ của `board watch` — số dòng đã thấy + dòng cuối (phát hiện tệp bị viết lại, vd. `git checkout`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WatchCursor {
    pub seen: usize,
    pub last: String,
}

impl WatchCursor {
    /// Con trỏ ở cuối `lines` (chỉ sự kiện SAU thời điểm này mới đánh thức).
    #[must_use]
    pub fn at_end(lines: &[&str]) -> Self {
        Self {
            seen: lines.len(),
            last: lines.last().map(|l| (*l).to_owned()).unwrap_or_default(),
        }
    }

    #[must_use]
    pub fn encode(&self) -> String {
        format!("{}\n{}\n", self.seen, self.last)
    }

    #[must_use]
    pub fn decode(text: &str) -> Option<Self> {
        let mut it = text.splitn(2, '\n');
        let seen = it.next()?.trim().parse().ok()?;
        let last = it
            .next()
            .unwrap_or_default()
            .trim_end_matches('\n')
            .to_owned();
        Some(Self { seen, last })
    }
}

/// G26: các dòng sự kiện MỚI so với `cursor` (append-only). Tệp bị viết lại (dòng ở vị trí con trỏ khác) ⇒ coi các
/// sự kiện có `ts` mới hơn dòng cuối đã thấy là mới (không đánh thức lại cả lịch sử).
#[must_use]
pub fn new_lines<'a>(lines: &[&'a str], cursor: &WatchCursor) -> Vec<&'a str> {
    let intact =
        cursor.seen == 0 || (cursor.seen <= lines.len() && lines[cursor.seen - 1] == cursor.last);
    if intact {
        return lines[cursor.seen.min(lines.len())..].to_vec();
    }
    let last_ts = decode(&cursor.last)
        .map(|e| field(&e, "ts").to_owned())
        .unwrap_or_default();
    lines
        .iter()
        .copied()
        .filter(|l| decode(l).is_some_and(|e| field(&e, "ts") > last_ts.as_str()))
        .collect()
}

/// G26: trong các dòng mới, sự kiện đánh thức `agent`: của agent KHÁC (mọi thay đổi board — pub/sub), hoặc chỉ thư
/// cần phản hồi khi `inbox_only`.
#[must_use]
pub fn wake_events(lines: &[&str], agent: &str, inbox_only: bool) -> Vec<Event> {
    lines
        .iter()
        .filter_map(|l| decode(l))
        .filter(|e| field(e, "agent") != agent)
        .filter(|e| !inbox_only || needs_reply(e, agent))
        .collect()
}

/// Đường dẫn con trỏ `board watch` của `agent` (ngoài repo — không bao giờ bị commit).
fn watch_cursor_path(agent: &str) -> PathBuf {
    let safe: String = agent
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    std::env::temp_dir()
        .join("textvn-board-watch")
        .join(format!("{safe}.cursor"))
}

fn board_lines_text() -> Result<String, String> {
    match std::fs::read_to_string(board_path()) {
        Ok(s) => Ok(s),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(format!("đọc {}: {e}", board_path().display())),
    }
}

/// `board watch`: chờ (poll `--interval` giây, tối đa `--timeout`) tới khi board có sự kiện mới đánh thức mình, in
/// chúng (đánh dấu `[CẦN PHẢN HỒI]`), lưu con trỏ, thoát — agent chạy NỀN lệnh này và chạy lại ngay sau khi xử lý.
fn cmd_watch(agent: &str, a: &Args) -> Result<(), String> {
    if agent.is_empty() {
        return Err("board watch: cần --agent <id> (hoặc TEXTVN_AGENT)".into());
    }
    let num = |k: &str, d: u64| a.flags.get(k).and_then(|v| v.parse().ok()).unwrap_or(d);
    let timeout = num("timeout", 1500);
    let interval = num("interval", 5).max(1);
    let inbox_only = a.flags.contains_key("inbox");
    let cpath = watch_cursor_path(agent);
    let text = board_lines_text()?;
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    let mut cursor = std::fs::read_to_string(&cpath)
        .ok()
        .and_then(|t| WatchCursor::decode(&t))
        .filter(|_| !a.flags.contains_key("from-now"))
        .unwrap_or_else(|| WatchCursor::at_end(&lines));
    let start = std::time::Instant::now();
    loop {
        let text = board_lines_text()?;
        let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
        let fresh = new_lines(&lines, &cursor);
        let wake = wake_events(&fresh, agent, inbox_only);
        cursor = WatchCursor::at_end(&lines);
        if !wake.is_empty() {
            if let Some(dir) = cpath.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            std::fs::write(&cpath, cursor.encode())
                .map_err(|e| format!("ghi con trỏ watch: {e}"))?;
            let replies = wake.iter().filter(|e| needs_reply(e, agent)).count();
            println!(
                "== board watch `{agent}`: {} sự kiện mới, {replies} cần phản hồi (G26: ack + trả lời ≤ 10')",
                wake.len()
            );
            for e in &wake {
                if needs_reply(e, agent) {
                    print!("[CẦN PHẢN HỒI] ");
                }
                print_event(e);
            }
            println!("== xử lý xong ⇒ chạy lại: cargo board watch --agent {agent}");
            return Ok(());
        }
        if start.elapsed().as_secs() >= timeout {
            if let Some(dir) = cpath.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(&cpath, cursor.encode());
            println!(
                "== board watch `{agent}`: hết {timeout}s, không có gì mới — báo cáo G25 nếu đang giữ task, rồi chạy lại"
            );
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_secs(interval));
    }
}

/// Tệp nào trong `paths` đang được agent KHÁC giữ chỗ (lease còn hạn) tại `now`.
pub fn guard_conflicts(
    st: &State,
    agent: &str,
    paths: &[String],
    now: u64,
) -> Vec<(String, Reservation)> {
    let mut out = Vec::new();
    for p in paths {
        for r in &st.reservations {
            if r.agent != agent && reservation_live(st, r, now) && path_matches(&r.path, p) {
                out.push((norm_path(p), r.clone()));
            }
        }
    }
    out
}

/// Giữ chỗ còn hiệu lực? G25: giữ chỗ gắn với một task ĐANG được nhận thì sống theo task — người
/// giữ quá hạn báo cáo, hoặc task đã bị người khác tiếp quản ⇒ tệp được giải phóng theo.
pub fn reservation_live(st: &State, r: &Reservation, now: u64) -> bool {
    if r.expires <= now {
        return false;
    }
    match st.claims.get(&r.task) {
        Some(c) if c.agent == r.agent => c.expires > now,
        Some(_) => false,
        None => true,
    }
}

/// G25: báo cáo phải nói đang làm gì, ở đâu, tình hình — mỗi phần có nội dung thật.
fn check_report_fields(ev: &Event) -> Result<(), String> {
    for (k, what) in [
        ("doing", "đang làm gì"),
        ("where", "ở đâu (tệp/commit/worktree)"),
        ("state", "tình hình cụ thể (xong gì, còn gì, vướng gì)"),
    ] {
        let v = field(ev, k).trim();
        if v.chars().count() < REPORT_MIN_CHARS {
            return Err(format!(
                "G25: báo cáo cần --{k} \"<{what}>\" (≥ {REPORT_MIN_CHARS} ký tự) — \
                 board report <TASK> --doing .. --where .. --state .."
            ));
        }
    }
    Ok(())
}

/// Kiểm một lệnh ghi theo trạng thái hiện tại; `Ok(event)` = được phép ghi.
pub fn validate(st: &State, mut ev: Event, now: u64) -> Result<Event, String> {
    let agent = field(&ev, "agent").to_string();
    let task = field(&ev, "task").to_string();
    if agent.is_empty() {
        return Err("thiếu --agent (hoặc biến TEXTVN_AGENT)".into());
    }
    match field(&ev, "kind") {
        "claim" => {
            if task.is_empty() {
                return Err("claim cần mã task".into());
            }
            if let Some(c) = st.claims.get(&task) {
                if c.agent != agent && c.expires > now {
                    return Err(format!(
                        "task {task} đang do `{}` giữ (block {}/{MAX_BLOCKS}, hạn báo cáo {}) — G25: chỉ \
                         tiếp quản được khi quá hạn báo cáo; hoặc `board notify --to {}` xin giao lại",
                        c.agent,
                        c.blocks,
                        iso_utc(c.expires),
                        c.agent
                    ));
                }
                if c.agent == agent {
                    return Err(format!(
                        "task {task} đang do chính `{agent}` giữ (block {}/{MAX_BLOCKS}) — G25: dùng \
                         `board report` / `board extend`; hết {MAX_BLOCKS} block thì `release` kèm tiến độ \
                         rồi mới claim lại",
                        c.blocks
                    ));
                }
                // G25: tiếp quản task quá hạn báo cáo — ghi rõ của ai, nhận từ lúc nào (người cũ thấy
                // trong inbox).
                ev.insert("takeover_from".into(), c.agent.clone());
                ev.insert("takeover_since".into(), iso_utc(c.since));
                ev.insert("to".into(), c.agent.clone());
            }
        }
        "heartbeat" | "report" | "extend" | "release" | "handoff" => {
            let Some(c) = st.claims.get(&task) else {
                return Err(format!("task {task} chưa ai nhận"));
            };
            if c.agent != agent {
                return Err(format!(
                    "task {task} do `{}` giữ, không phải `{agent}`",
                    c.agent
                ));
            }
            if field(&ev, "kind") == "handoff" && field(&ev, "to").is_empty() {
                return Err("handoff cần --to <agent>".into());
            }
            if field(&ev, "kind") == "release"
                && !matches!(
                    field(&ev, "status"),
                    "done" | "abandoned" | "blocked" | "partial"
                )
            {
                return Err("release cần --status done|abandoned|blocked|partial".into());
            }
            let kind = field(&ev, "kind").to_string();
            if matches!(kind.as_str(), "heartbeat" | "report" | "extend") {
                check_report_fields(&ev)?;
                if kind == "extend" {
                    if c.blocks >= MAX_BLOCKS {
                        return Err(format!(
                            "G25: task {task} đã dùng hết {MAX_BLOCKS} block ({} phút) — `board release {task} \
                             --status partial|blocked --msg \"<tiến độ, bước kế>\"`, rồi claim lại hoặc để \
                             agent khác tiếp quản",
                            MAX_BLOCKS * BLOCK_SECS / 60
                        ));
                    }
                    if field(&ev, "msg").trim().is_empty() {
                        return Err("G25: extend cần --msg \"<vì sao cần thêm thời gian>\"".into());
                    }
                } else if now > c.deadline() {
                    return Err(format!(
                        "G25: task {task} đã hết block đã cấp ({}) — `board extend` (còn {} block) \
                         hoặc `release`",
                        iso_utc(c.deadline()),
                        MAX_BLOCKS.saturating_sub(c.blocks)
                    ));
                }
            }
        }
        "reserve" => {
            let paths: Vec<String> = field(&ev, "paths")
                .split(';')
                .filter(|p| !p.is_empty())
                .map(str::to_string)
                .collect();
            if paths.is_empty() {
                return Err("reserve cần ít nhất một đường dẫn".into());
            }
            let clash = guard_conflicts(st, &agent, &paths, now);
            if let Some((p, r)) = clash.first() {
                return Err(format!(
                    "`{p}` đang được `{}` giữ chỗ (task {}) tới {}",
                    r.agent,
                    r.task,
                    iso_utc(r.expires)
                ));
            }
        }
        "rm-lock" => {
            if let Some(l) = &st.rm_lock {
                if l.agent != agent && l.expires > now {
                    return Err(format!(
                        "khoá phát hành đang do `{}` giữ tới {} ({})",
                        l.agent,
                        iso_utc(l.expires),
                        l.msg
                    ));
                }
            }
        }
        "notify" | "review-request" => {
            if field(&ev, "msg").is_empty() {
                return Err("cần --msg".into());
            }
        }
        // E152: `board note "alloc E.."` (cách AGENTS.md/R21 hướng dẫn) từng ghi một sự kiện RỖNG — chữ
        // vị trí bị bỏ âm thầm. Ghi chú không nội dung là vô nghĩa ⇒ từ chối.
        "note" => {
            if field(&ev, "msg").trim().is_empty() {
                return Err(
                    "note cần nội dung: board note \"<nội dung>\" hoặc --msg \"<nội dung>\"".into(),
                );
            }
        }
        "unreserve" | "ack" | "rm-unlock" | "review-done" => {}
        "branch-keep" => {
            let branch = field(&ev, "branch").to_string();
            if branch.is_empty() {
                return Err("branch-keep cần tên nhánh: board branch-keep <nhánh> --msg .. --until .. --recheck ..".into());
            }
            if PROTECTED_BRANCHES.contains(&branch.as_str()) {
                return Err(format!(
                    "`{branch}` là nhánh dài hạn ({}) — không cần khai báo",
                    PROTECTED_BRANCHES.join(", ")
                ));
            }
            if field(&ev, "msg").trim().chars().count() < REPORT_MIN_CHARS {
                return Err(format!(
                    "G27: branch-keep cần --msg \"<lý do còn giữ nhánh>\" (≥ {REPORT_MIN_CHARS} ký tự)"
                ));
            }
            let until = parse_span(field(&ev, "until")).ok_or(
                "G27: branch-keep cần --until <30m|6h|2d> — giữ nhánh thêm bao lâu (tối đa 7d)",
            )?;
            if until > BRANCH_KEEP_MAX_SECS {
                return Err(format!(
                    "G27: --until tối đa {}d mỗi lần khai báo — cần lâu hơn thì khai báo lại khi gần hết hạn",
                    BRANCH_KEEP_MAX_SECS / 86_400
                ));
            }
            let recheck = parse_span(field(&ev, "recheck")).ok_or(
                "G27: branch-keep cần --recheck <30m|6h|2d> — khi nào kiểm lại để xoá / chốt nhánh",
            )?;
            if recheck > until {
                return Err(
                    "G27: --recheck phải ≤ --until (kiểm lại trước khi hết hạn giữ)".into(),
                );
            }
            if let Some(k) = st.branch_keeps.get(&branch) {
                if k.agent != agent && k.until > now {
                    return Err(format!(
                        "nhánh `{branch}` đang do `{}` khai báo giữ tới {} ({}) — `board notify --to {}` xin giao lại",
                        k.agent,
                        iso_utc(k.until),
                        k.reason,
                        k.agent
                    ));
                }
            }
            ev.insert("until_epoch".into(), (now + until).to_string());
            ev.insert("recheck_epoch".into(), (now + recheck).to_string());
        }
        "branch-drop" => {
            let branch = field(&ev, "branch").to_string();
            match st.branch_keeps.get(&branch) {
                None => return Err(format!("nhánh `{branch}` không có khai báo giữ")),
                Some(k) if k.agent != agent && k.until > now => {
                    return Err(format!(
                        "khai báo giữ `{branch}` của `{}` còn hạn tới {} — chỉ người khai báo bỏ được (hoặc chờ quá hạn)",
                        k.agent,
                        iso_utc(k.until)
                    ));
                }
                Some(_) => {}
            }
        }
        other => return Err(format!("loại sự kiện lạ `{other}`")),
    }
    ev.insert("epoch".into(), now.to_string());
    ev.insert("ts".into(), iso_utc(now));
    Ok(ev)
}

/// Phụ thuộc của `task` theo thẻ trong kế hoạch: dòng `**<task> · … Dep: A, B)**`.
/// `None` = không có thẻ (task ngoài kế hoạch); `Some([])` = `Dep: —` hoặc không có task nào.
/// Chỉ nhận mã task dạng `CHỮ-…` (bỏ chú thích như "secrets Apple").
pub fn task_deps(plan: &str, task: &str) -> Option<Vec<String>> {
    let head = format!("**{task} · ");
    let line = plan.lines().find(|l| l.trim_start().starts_with(&head))?;
    let Some(i) = line.find("Dep:") else {
        return Some(Vec::new());
    };
    let rest = &line[i + 4..];
    let rest = rest.split(')').next().unwrap_or(rest);
    Some(
        rest.split(',')
            .map(str::trim)
            .filter(|t| {
                t.contains('-')
                    && t.chars().next().is_some_and(|c| c.is_ascii_uppercase())
                    && t.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
            })
            .map(str::to_string)
            .collect(),
    )
}

/// DoR (E95): mọi phụ thuộc phải đã `release --status done`. Trả danh sách còn thiếu.
pub fn missing_deps(st: &State, deps: &[String]) -> Vec<String> {
    deps.iter()
        .filter(|d| {
            st.finished
                .get(*d)
                .is_none_or(|(status, _)| status != "done")
        })
        .cloned()
        .collect()
}

/// Cờ hợp lệ của từng lệnh (E95: cờ lạ như `--dry-run` từng bị bỏ qua im lặng ⇒ ghi thật).
fn allowed_flags(sub: &str) -> &'static [&'static str] {
    match sub {
        "log" => &["n"],
        "claim" => &["msg", "dor-override"],
        "heartbeat" | "report" | "extend" => &["doing", "where", "state", "msg"],
        "release" => &["status", "commit", "msg"],
        "handoff" => &["to", "msg"],
        "reserve" => &["task", "lease", "msg"],
        "unreserve" => &["task", "msg"],
        "notify" | "review-request" | "review-done" | "note" => &["to", "msg", "commit", "task"],
        "ack" | "rm-lock" | "rm-unlock" => &["msg", "lease"],
        "watch" => &["timeout", "interval", "inbox", "from-now"],
        "branch-keep" => &["task", "msg", "until", "recheck"],
        "branch-drop" => &["msg"],
        "branches" => &["local", "no-fetch"],
        _ => &[],
    }
}

// ---------------------------------------------------------------- I/O + CLI

fn board_path() -> PathBuf {
    std::env::var_os("TEXTVN_BOARD")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(BOARD_PATH))
}

/// E110: dòng sự kiện trùng y hệt trong board (append-only ⇒ một sự kiện chỉ được ghi MỘT lần).
/// Trả các dòng xuất hiện ≥ 2 lần (mỗi dòng một lần, theo thứ tự gặp lần thứ hai).
pub fn duplicate_lines(text: &str) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    let mut dup = Vec::new();
    for line in text
        .lines()
        .map(str::trim_end)
        .filter(|l| !l.trim().is_empty())
    {
        if !seen.insert(line) && !dup.iter().any(|d: &String| d == line) {
            dup.push(line.to_string());
        }
    }
    dup
}

/// E110: bản `board.jsonl` ĐÃ STAGE (cái sẽ vào commit — có thể khác tệp đang làm việc khi dựng index tay).
fn staged_board_text() -> Option<String> {
    let out = std::process::Command::new("git")
        .args(["show", &format!(":{BOARD_PATH}")])
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

fn parse_all(text: &str) -> Vec<Event> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        match decode(line) {
            Some(ev) => out.push(ev),
            None => eprintln!("board: bỏ qua dòng {} không hợp lệ", i + 1),
        }
    }
    out
}

fn read_state() -> Result<State, String> {
    let path = board_path();
    let text = match std::fs::File::open(&path) {
        Ok(mut f) => {
            f.lock_shared()
                .map_err(|e| format!("khoá đọc {}: {e}", path.display()))?;
            let mut s = String::new();
            f.read_to_string(&mut s).map_err(|e| e.to_string())?;
            s
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("mở {}: {e}", path.display())),
    };
    Ok(derive(parse_all(&text)))
}

/// Đọc–kiểm–ghi dưới MỘT khoá độc quyền (không có cửa sổ tranh chấp giữa hai agent).
/// E123: hai sự kiện giống hệt nhau trong cùng một giây (vd. `extend` hai lần liền) thành hai DÒNG giống hệt ⇒
/// vi phạm bất biến E110 (append-only: mỗi dòng một lần) và guard chặn mọi commit board sau đó. Dòng sắp ghi trùng một
/// dòng đã có ⇒ thêm `seq` = số nhỏ nhất làm nó khác (sự kiện vẫn được ghi, không mất).
#[must_use]
pub fn unique_event(mut ev: Event, existing: &str) -> Event {
    let lines: std::collections::HashSet<&str> = existing.lines().map(str::trim_end).collect();
    let mut seq = 1u32;
    while lines.contains(encode(&ev).as_str()) {
        seq += 1;
        ev.insert("seq".into(), seq.to_string());
    }
    ev
}

/// BOARD-BAK (E141): hợp các dòng của bản sao `mirror` mà `file` đang THIẾU (board bị `git stash` /
/// `checkout` / `reset --hard` gỡ dòng chưa commit) vào lại `file`, GIỮ thứ tự của cả hai: dòng thiếu
/// đứng ngay sau dòng gần nhất phía trước nó (theo bản sao) mà `file` còn giữ — nên board khôi phục
/// = bản trước khi mất + các dòng ghi sau đó (so với bản đã commit vẫn chỉ là nối thêm).
/// Trả `(văn bản, số dòng khôi phục)`; không thiếu dòng nào ⇒ trả NGUYÊN `file` (không ghi lại tệp).
#[must_use]
pub fn merge_mirror(file: &str, mirror: &str) -> (String, usize) {
    let file_lines: Vec<&str> = file
        .lines()
        .map(str::trim_end)
        .filter(|l| !l.is_empty())
        .collect();
    let mut pos: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    for (i, l) in file_lines.iter().enumerate() {
        pos.entry(l).or_insert(i);
    }
    // anchor (None = đầu tệp) → các dòng thiếu theo thứ tự bản sao.
    let mut groups: BTreeMap<Option<usize>, Vec<&str>> = BTreeMap::new();
    let mut taken = std::collections::HashSet::new();
    let mut anchor = None;
    let mut restored = 0usize;
    for l in mirror.lines().map(str::trim_end).filter(|l| !l.is_empty()) {
        if let Some(&i) = pos.get(l) {
            anchor = Some(i);
        } else if taken.insert(l) {
            groups.entry(anchor).or_default().push(l);
            restored += 1;
        }
    }
    if restored == 0 {
        return (file.to_owned(), 0);
    }
    let mut out = String::with_capacity(file.len() + mirror.len());
    let mut put = |l: &str| {
        out.push_str(l);
        out.push('\n');
    };
    groups.get(&None).into_iter().flatten().for_each(|l| put(l));
    for (i, l) in file_lines.iter().enumerate() {
        put(l);
        groups
            .get(&Some(i))
            .into_iter()
            .flatten()
            .for_each(|m| put(m));
    }
    (out, restored)
}

/// BOARD-BAK: bản sao board nằm trong thư mục git chung (`git rev-parse --git-common-dir`) — `stash` /
/// `checkout` / `reset --hard` của BẤT KỲ worktree nào không đụng tới, mọi worktree cùng dùng một bản.
/// `TEXTVN_BOARD_MIRROR` đặt đường dẫn khác (rỗng = tắt); `TEXTVN_BOARD` (board khác/test) ⇒ tắt.
fn mirror_path() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("TEXTVN_BOARD_MIRROR") {
        return (!p.is_empty()).then(|| PathBuf::from(p));
    }
    if std::env::var_os("TEXTVN_BOARD").is_some() {
        return None;
    }
    let dir = git_out(&["rev-parse", "--git-common-dir"])?;
    Some(
        PathBuf::from(dir.trim())
            .join("textvn-board")
            .join("board.jsonl"),
    )
}

/// Board đã khoá ghi + văn bản ĐÃ HỢP bản sao (+ bản sao đã khoá, nếu có).
struct LockedBoard {
    file: std::fs::File,
    text: String,
    mirror: Option<std::fs::File>,
    restored: usize,
}

fn open_locked(path: &std::path::Path) -> Result<std::fs::File, String> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    // KHÔNG `append(true)`: Windows mở chế độ append thiếu FILE_WRITE_DATA ⇒ `set_len` (khôi phục) bị từ chối.
    let f = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
        .map_err(|e| format!("mở {}: {e}", path.display()))?;
    f.lock()
        .map_err(|e| format!("khoá ghi {}: {e}", path.display()))?;
    Ok(f)
}

fn read_all(f: &mut std::fs::File) -> Result<String, String> {
    let mut s = String::new();
    f.seek(SeekFrom::Start(0)).map_err(|e| e.to_string())?;
    f.read_to_string(&mut s).map_err(|e| e.to_string())?;
    Ok(s)
}

/// Khoá board (rồi bản sao — luôn đúng thứ tự này ⇒ không deadlock), hợp dòng thiếu và ghi lại board
/// nếu có dòng được khôi phục. Bản sao hỏng/không mở được ⇒ chạy như trước (chỉ cảnh báo).
fn lock_board_merged(
    path: &std::path::Path,
    mirror: Option<&std::path::Path>,
) -> Result<LockedBoard, String> {
    let mut file = open_locked(path)?;
    let text = read_all(&mut file)?;
    let mut mirror = mirror.and_then(|p| match open_locked(p) {
        Ok(f) => Some(f),
        Err(e) => {
            eprintln!("board: BOARD-BAK bỏ qua bản sao ({e})");
            None
        }
    });
    let mirror_text = match mirror.as_mut().map(read_all) {
        Some(Ok(s)) => s,
        _ => String::new(),
    };
    let (text, restored) = merge_mirror(&text, &mirror_text);
    if restored > 0 {
        file.set_len(0).map_err(|e| e.to_string())?;
        file.seek(SeekFrom::Start(0)).map_err(|e| e.to_string())?;
        file.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
        file.flush().map_err(|e| e.to_string())?;
        eprintln!(
            "board: BOARD-BAK khôi phục {restored} dòng sự kiện bị gỡ khỏi {} (E141 — stash/checkout/reset \
             trong checkout dùng chung?) — nhớ commit board",
            path.display()
        );
    }
    Ok(LockedBoard {
        file,
        text,
        mirror,
        restored,
    })
}

/// Ghi đè bản sao bằng `full` (luôn là tập cha của bản sao cũ: board đã hợp + dòng mới).
fn save_mirror(mirror: &mut Option<std::fs::File>, full: &str) {
    let Some(m) = mirror.as_mut() else {
        return;
    };
    let r = m
        .set_len(0)
        .and_then(|()| m.seek(SeekFrom::Start(0)).map(|_| ()))
        .and_then(|()| m.write_all(full.as_bytes()))
        .and_then(|()| m.flush());
    if let Err(e) = r {
        eprintln!("board: BOARD-BAK không ghi được bản sao ({e}) — sự kiện vẫn đã ghi vào board");
    }
}

fn append_at(
    path: &std::path::Path,
    mirror: Option<&std::path::Path>,
    ev: Event,
    now: u64,
) -> Result<Event, String> {
    let mut b = lock_board_merged(path, mirror)?;
    let st = derive(parse_all(&b.text));
    let ev = unique_event(validate(&st, ev, now)?, &b.text);
    let mut line = encode(&ev);
    line.push('\n');
    if !b.text.is_empty() && !b.text.ends_with('\n') {
        line.insert(0, '\n');
    }
    b.file.seek(SeekFrom::End(0)).map_err(|e| e.to_string())?;
    b.file
        .write_all(line.as_bytes())
        .map_err(|e| e.to_string())?;
    b.file.flush().map_err(|e| e.to_string())?;
    save_mirror(&mut b.mirror, &format!("{}{line}", b.text));
    Ok(ev)
}

fn append(ev: Event) -> Result<Event, String> {
    append_at(&board_path(), mirror_path().as_deref(), ev, now_epoch())
}

/// `board restore`: hợp bản sao vào board ngay (không ghi sự kiện) + làm mới bản sao. Trả số dòng khôi phục.
fn restore_at(path: &std::path::Path, mirror: Option<&std::path::Path>) -> Result<usize, String> {
    let mut b = lock_board_merged(path, mirror)?;
    save_mirror(&mut b.mirror, &b.text);
    Ok(b.restored)
}

/// Số dòng bản sao có mà board đang thiếu (chỉ đọc — `status` cảnh báo).
fn missing_vs_mirror() -> usize {
    let (Some(m), Ok(text)) = (mirror_path(), board_lines_text()) else {
        return 0;
    };
    std::fs::read_to_string(m)
        .map(|mt| merge_mirror(&text, &mt).1)
        .unwrap_or(0)
}

struct Args {
    positional: Vec<String>,
    flags: BTreeMap<String, String>,
}

fn parse_args(args: &[String]) -> Args {
    let mut positional = Vec::new();
    let mut flags = BTreeMap::new();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if let Some(name) = a.strip_prefix("--") {
            if name.is_empty() {
                positional.extend(args[i + 1..].iter().cloned());
                break;
            }
            let value = args.get(i + 1).filter(|v| !v.starts_with("--")).cloned();
            if value.is_some() {
                i += 1;
            }
            flags.insert(name.to_string(), value.unwrap_or_else(|| "1".into()));
        } else {
            positional.push(a.clone());
        }
        i += 1;
    }
    Args { positional, flags }
}

fn agent_of(a: &Args) -> String {
    a.flags
        .get("agent")
        .cloned()
        .or_else(|| std::env::var("TEXTVN_AGENT").ok())
        .unwrap_or_default()
}

/// DoR của `claim` (E95): phụ thuộc trong thẻ kế hoạch phải đã done; vượt chỉ khi có
/// `--dor-override` kèm `--msg <lý do>` (ghi vào sự kiện để ai cũng thấy).
fn check_dor(task: &str, a: &Args, e: &mut Event) -> Result<(), String> {
    let plan_path = std::env::var_os("TEXTVN_PLAN")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(PLAN_PATH));
    let Ok(plan) = std::fs::read_to_string(&plan_path) else {
        return Ok(()); // không có kế hoạch (repo khác/test) ⇒ không kiểm được, như trước
    };
    let Some(deps) = task_deps(&plan, task) else {
        return Ok(());
    };
    let missing = missing_deps(&read_state()?, &deps);
    if missing.is_empty() {
        return Ok(());
    }
    if a.flags.contains_key("dor-override") {
        if a.flags
            .get("msg")
            .is_none_or(|m| m.trim().is_empty() || m == "1")
        {
            return Err("--dor-override cần --msg <lý do> (ghi lên board)".into());
        }
        e.insert("dor_override".into(), missing.join(","));
        return Ok(());
    }
    Err(format!(
        "claim {task}: chưa đạt DoR — phụ thuộc chưa done: {} (E95). \
         Chờ `release --status done`, hoặc --dor-override --msg <lý do> nếu chủ repo cho phép",
        missing.join(", ")
    ))
}

/// E152: `board note "<nội dung>"` — chữ vị trí là nội dung ghi chú khi không có `--msg`.
fn note_positional_msg(sub: &str, e: &mut Event, positional: &[String]) {
    if sub == "note" && !e.contains_key("msg") && !positional.is_empty() {
        e.insert("msg".into(), positional.join(" "));
    }
}

fn ev(kind: &str, agent: &str) -> Event {
    let mut e = Event::new();
    e.insert("kind".into(), kind.into());
    e.insert("agent".into(), agent.into());
    e
}

fn copy_flags(e: &mut Event, a: &Args, keys: &[&str]) {
    for k in keys {
        if let Some(v) = a.flags.get(*k) {
            let key = if *k == "lease" { "lease_h" } else { k };
            e.insert(key.into(), v.clone());
        }
    }
}

fn print_event(e: &Event) {
    println!("{}", event_line(e));
}

/// Một dòng đọc được của sự kiện — G25: báo cáo hiện đủ "làm · ở · tình hình", tiếp quản hiện của ai.
fn event_line(e: &Event) -> String {
    let kind = field(e, "kind");
    let mut line = format!("{}  {:<14} {:<10}", field(e, "ts"), field(e, "agent"), kind);
    for k in ["task", "to", "status", "commit", "paths", "branch"] {
        if !field(e, k).is_empty() {
            line.push_str(&format!(" {k}={}", field(e, k)));
        }
    }
    if let (Ok(u), Ok(r)) = (
        field(e, "until_epoch").parse::<u64>(),
        field(e, "recheck_epoch").parse::<u64>(),
    ) {
        line.push_str(&format!(
            " giữ tới {} · kiểm lại {}",
            iso_utc(u),
            iso_utc(r)
        ));
    }
    if !field(e, "takeover_from").is_empty() {
        line.push_str(&format!(
            " TIẾP QUẢN từ `{}` (nhận {})",
            field(e, "takeover_from"),
            field(e, "takeover_since")
        ));
    }
    let report: Vec<String> = [("doing", "làm"), ("where", "ở"), ("state", "tình hình")]
        .iter()
        .filter(|(k, _)| !field(e, k).is_empty())
        .map(|(k, label)| format!("{label}: {}", field(e, k)))
        .collect();
    if !report.is_empty() {
        line.push_str(&format!(" | {}", report.join(" · ")));
    }
    if !field(e, "msg").is_empty() {
        line.push_str(&format!(" — {}", field(e, "msg")));
    }
    line
}

fn print_status(st: &State, now: u64) {
    println!("== Khoá phát hành (G20)");
    match &st.rm_lock {
        Some(l) if l.expires > now => {
            println!("  `{}` giữ tới {} — {}", l.agent, iso_utc(l.expires), l.msg)
        }
        _ => println!("  (trống)"),
    }
    println!("== Task đang nhận");
    if st.claims.is_empty() {
        println!("  (không có)");
    }
    for (task, c) in &st.claims {
        let stale = if c.expires <= now {
            " [QUÁ HẠN BÁO CÁO — agent khác được tiếp quản (G25)]"
        } else {
            ""
        };
        println!(
            "  {task:<10} `{}` nhận {} · block {}/{MAX_BLOCKS} · báo cáo cuối {} · hạn báo cáo {} · hết giờ {}{stale}{}",
            c.agent,
            iso_utc(c.since),
            c.blocks,
            iso_utc(c.last_report),
            iso_utc(c.expires),
            iso_utc(c.deadline()),
            if c.msg.is_empty() {
                String::new()
            } else {
                format!(" — {}", c.msg)
            }
        );
        if !c.report.is_empty() {
            println!("  {:<10} báo cáo: {}", "", c.report);
        }
    }
    println!("== Tệp đang giữ chỗ");
    let live: Vec<_> = st
        .reservations
        .iter()
        .filter(|r| reservation_live(st, r, now))
        .collect();
    if live.is_empty() {
        println!("  (không có)");
    }
    for r in live {
        println!(
            "  {:<48} `{}` task {} tới {}",
            r.path,
            r.agent,
            r.task,
            iso_utc(r.expires)
        );
    }
    println!("== Nhánh khai báo giữ lại (G27 — ngoài main/approved)");
    if st.branch_keeps.is_empty() {
        println!("  (không có)");
    }
    for (branch, k) in &st.branch_keeps {
        let flag = match branch_verdict(st, branch, false, now) {
            BranchVerdict::Expired => " [QUÁ HẠN — xoá nhánh hoặc khai báo lại]",
            BranchVerdict::RecheckDue => " [TỚI HẠN KIỂM LẠI — xoá/chốt hoặc khai báo lại]",
            _ => "",
        };
        println!(
            "  {branch:<28} `{}` task {} · giữ tới {} · kiểm lại {}{flag} — {}",
            k.agent,
            if k.task.is_empty() { "-" } else { &k.task },
            iso_utc(k.until),
            iso_utc(k.recheck),
            k.reason
        );
    }
    println!("== Task đã nhả gần đây");
    for (task, (status, commit)) in st.finished.iter().rev().take(10) {
        println!("  {task:<10} {status} {commit}");
    }
}

/// BOARD-1b — tham số của binary `cargo-board`. Cargo gọi lệnh con ngoài theo quy ước
/// `cargo-board board <lệnh> …` (argv[1] = tên lệnh con), nên `cargo board status` từng báo
/// "lệnh con lạ `board`". Bỏ đúng MỘT `board` đứng đầu; chạy thẳng `cargo-board status` hay
/// `cargo run -p textvn-board -- status` giữ nguyên.
pub fn cargo_subcommand_args(argv_after_exe: Vec<String>) -> Vec<String> {
    let mut a = argv_after_exe;
    if a.first().map(String::as_str) == Some("board") {
        a.remove(0);
    }
    a
}

pub fn cli(args: &[String]) -> Result<(), String> {
    let sub = args.first().map(String::as_str).unwrap_or("status");
    let a = parse_args(args.get(1..).unwrap_or(&[]));
    if !matches!(sub, "help" | "--help") {
        let allowed = allowed_flags(sub);
        if let Some(bad) = a
            .flags
            .keys()
            .find(|k| k.as_str() != "agent" && !allowed.contains(&k.as_str()))
        {
            return Err(format!(
                "board {sub}: cờ lạ `--{bad}` (E95 — không ghi gì). Cờ hợp lệ: --agent{}",
                allowed
                    .iter()
                    .map(|f| format!(", --{f}"))
                    .collect::<String>()
            ));
        }
    }
    let agent = agent_of(&a);
    let now = now_epoch();
    let task = a.positional.first().cloned().unwrap_or_default();
    let write = |mut e: Event| -> Result<(), String> {
        if !task.is_empty() && !e.contains_key("task") {
            e.insert("task".into(), task.clone());
        }
        let written = append(e)?;
        print_event(&written);
        Ok(())
    };
    match sub {
        "status" => {
            let lost = missing_vs_mirror();
            if lost > 0 {
                println!(
                    "!! BOARD-BAK: board THIẾU {lost} dòng so với bản sao (E141 — stash/checkout/reset?) \
                     ⇒ `board restore` (lệnh ghi kế tiếp cũng tự khôi phục), rồi commit board"
                );
            }
            print_status(&read_state()?, now);
            if !agent.is_empty() {
                let st = read_state()?;
                let unread = inbox(&st, &agent);
                println!(
                    "== Hộp thư `{agent}`: {} chưa đọc (`board inbox`)",
                    unread.len()
                );
            }
            Ok(())
        }
        "log" => {
            let st = read_state()?;
            let n: usize = a.flags.get("n").and_then(|v| v.parse().ok()).unwrap_or(30);
            let skip = st.events.len().saturating_sub(n);
            st.events.iter().skip(skip).for_each(print_event);
            Ok(())
        }
        "inbox" => {
            let st = read_state()?;
            let unread = inbox(&st, &agent);
            if unread.is_empty() {
                println!("(không có thư mới)");
            }
            unread.into_iter().for_each(print_event);
            Ok(())
        }
        "claim" | "heartbeat" | "report" | "extend" | "release" | "handoff" => {
            let mut e = ev(sub, &agent);
            copy_flags(
                &mut e,
                &a,
                &["msg", "status", "commit", "to", "doing", "where", "state"],
            );
            if sub == "claim" {
                check_dor(&task, &a, &mut e)?;
            }
            write(e)
        }
        "reserve" | "unreserve" => {
            let mut e = ev(sub, &agent);
            let paths: Vec<String> = a.positional.iter().map(|p| norm_path(p)).collect();
            e.insert("paths".into(), paths.join(";"));
            if let Some(t) = a.flags.get("task") {
                e.insert("task".into(), t.clone());
            }
            copy_flags(&mut e, &a, &["lease", "msg"]);
            let written = append(e)?;
            print_event(&written);
            Ok(())
        }
        "guard" => {
            let st = read_state()?;
            let clash = guard_conflicts(&st, &agent, &a.positional, now);
            // E110: commit có board ⇒ bản stage không được có dòng sự kiện trùng (dựng index tay từng nhân đôi 9 dòng).
            if a.positional
                .iter()
                .any(|p| p.replace('\\', "/") == BOARD_PATH)
            {
                if let Some(text) = staged_board_text() {
                    let dup = duplicate_lines(&text);
                    if !dup.is_empty() {
                        for d in dup.iter().take(5) {
                            eprintln!(
                                "GUARD E110: dòng trùng: {}",
                                d.chars().take(120).collect::<String>()
                            );
                        }
                        return Err(format!(
                            "{BOARD_PATH} đã stage có {} dòng sự kiện trùng — dựng lại index (E110), KHÔNG commit",
                            dup.len()
                        ));
                    }
                }
            }
            for (p, r) in &clash {
                eprintln!(
                    "GUARD: `{p}` đang được `{}` giữ chỗ (task {}) tới {}",
                    r.agent,
                    r.task,
                    iso_utc(r.expires)
                );
            }
            if clash.is_empty() {
                println!("guard: OK ({} tệp)", a.positional.len());
                Ok(())
            } else {
                Err(format!(
                    "{} tệp đang bị agent khác giữ chỗ — KHÔNG commit",
                    clash.len()
                ))
            }
        }
        "notify" | "review-request" | "review-done" | "note" => {
            let mut e = ev(sub, &agent);
            copy_flags(&mut e, &a, &["to", "msg", "commit"]);
            if let Some(t) = a.flags.get("task") {
                e.insert("task".into(), t.clone());
            }
            note_positional_msg(sub, &mut e, &a.positional);
            let written = append(e)?;
            print_event(&written);
            Ok(())
        }
        "ack" | "rm-lock" | "rm-unlock" => {
            let mut e = ev(sub, &agent);
            copy_flags(&mut e, &a, &["msg", "lease"]);
            if sub != "ack" {
                e.insert("to".into(), "*".into());
            }
            let written = append(e)?;
            print_event(&written);
            Ok(())
        }
        "watch" => cmd_watch(&agent, &a),
        "branch-keep" | "branch-drop" => {
            let mut e = ev(sub, &agent);
            e.insert(
                "branch".into(),
                a.positional.first().cloned().unwrap_or_default(),
            );
            copy_flags(&mut e, &a, &["msg", "until", "recheck"]);
            if let Some(t) = a.flags.get("task") {
                e.insert("task".into(), t.clone());
            }
            let written = append(e)?;
            print_event(&written);
            Ok(())
        }
        "branches" => cmd_branches(&a, now),
        "restore" => {
            let n = restore_at(&board_path(), mirror_path().as_deref())?;
            println!(
                "board restore: khôi phục {n} dòng từ bản sao BOARD-BAK{}",
                if n > 0 { " — nhớ commit board" } else { "" }
            );
            Ok(())
        }
        "help" | "--help" => {
            print!("{}", usage());
            Ok(())
        }
        other => Err(format!("board: lệnh con lạ `{other}`\n\n{}", usage())),
    }
}

/// Chạy `git <args>`; trả stdout khi thành công.
fn git_out(args: &[&str]) -> Option<String> {
    let out = std::process::Command::new("git").args(args).output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// `board branches [--local] [--no-fetch]` — G27 mở rộng: soát mọi nhánh ngoài `main`/`approved`.
/// Chỉ ĐỌC + gợi ý — không tự xoá (xoá nhánh là thao tác ra ngoài, người làm tự chạy sau khi kiểm).
fn cmd_branches(a: &Args, now: u64) -> Result<(), String> {
    if !a.flags.contains_key("no-fetch") {
        let _ = git_out(&["fetch", "-q", "--prune", "origin"]);
    }
    let st = read_state()?;
    let mut refs: Vec<(String, String)> = Vec::new(); // (nhãn hiển thị, ref git)
    let list = git_out(&[
        "for-each-ref",
        "--format=%(refname:short)",
        "refs/remotes/origin/",
    ])
    .ok_or("không đọc được nhánh remote (git for-each-ref)")?;
    for r in list.lines().map(str::trim).filter(|r| !r.is_empty()) {
        let name = r.trim_start_matches("origin/");
        if name == "HEAD" || name == "origin" {
            continue;
        }
        refs.push((name.to_string(), r.to_string()));
    }
    if a.flags.contains_key("local") {
        let local = git_out(&["for-each-ref", "--format=%(refname:short)", "refs/heads/"])
            .unwrap_or_default();
        for r in local.lines().map(str::trim).filter(|r| !r.is_empty()) {
            refs.push((format!("(local) {r}"), r.to_string()));
        }
    }
    // Nhánh local đang checkout ở worktree nào (nhánh mới 0 commit trông như "đã vào main").
    let mut checked_out: BTreeMap<String, String> = BTreeMap::new();
    let mut cur_path = String::new();
    for l in git_out(&["worktree", "list", "--porcelain"])
        .unwrap_or_default()
        .lines()
    {
        if let Some(p) = l.strip_prefix("worktree ") {
            cur_path = p.to_string();
        } else if let Some(b) = l.strip_prefix("branch refs/heads/") {
            checked_out.insert(b.to_string(), cur_path.clone());
        }
    }
    let mut need = 0usize;
    let mut seen = std::collections::BTreeSet::new();
    println!("== Nhánh ngoài main/approved (G27): khai báo giữ · đã vào main · việc cần làm");
    for (label, git_ref) in &refs {
        let name = label.trim_start_matches("(local) ");
        seen.insert(name.to_string());
        let merged = git_out(&["merge-base", "--is-ancestor", git_ref, "origin/main"]).is_some();
        let verdict = branch_verdict(&st, name, merged, now);
        let in_wt = label
            .starts_with("(local) ")
            .then(|| checked_out.get(name))
            .flatten();
        let action = match verdict {
            BranchVerdict::Protected => continue,
            BranchVerdict::Merged if in_wt.is_some() => {
                "ĐANG CHECKOUT, chưa có commit riêng ⇒ còn làm: branch-keep; xong: gỡ worktree + xoá nhánh"
            }
            BranchVerdict::Merged => "ĐÃ VÀO MAIN ⇒ xoá nhánh (+ branch-drop nếu có khai báo)",
            BranchVerdict::Undeclared => {
                "CHƯA KHAI BÁO ⇒ branch-keep (lý do · --until · --recheck) hoặc xoá nếu đã xong"
            }
            BranchVerdict::Expired => "QUÁ HẠN GIỮ ⇒ xoá nhánh hoặc khai báo lại",
            BranchVerdict::RecheckDue => "TỚI HẠN KIỂM LẠI ⇒ xoá/chốt hoặc khai báo lại",
            BranchVerdict::Kept => "giữ (còn hạn)",
        };
        if verdict != BranchVerdict::Kept {
            need += 1;
        }
        let keep = st
            .branch_keeps
            .get(name)
            .map(|k| {
                format!(
                    " · `{}` giữ tới {} kiểm lại {} — {}",
                    k.agent,
                    iso_utc(k.until),
                    iso_utc(k.recheck),
                    k.reason
                )
            })
            .unwrap_or_default();
        let wt = in_wt
            .map(|p| format!(" [worktree {p}]"))
            .unwrap_or_default();
        println!("  {label:<40} {action}{keep}{wt}");
    }
    for (branch, k) in &st.branch_keeps {
        if !seen.contains(branch) {
            need += 1;
            println!(
                "  {branch:<40} KHAI BÁO MỒ CÔI (nhánh không còn) ⇒ `board branch-drop {branch}` (`{}`)",
                k.agent
            );
        }
    }
    println!("== {need} nhánh cần xử lý");
    Ok(())
}

pub fn usage() -> &'static str {
    "cargo board <lệnh> [--agent <id>]   (hoặc đặt TEXTVN_AGENT) — G21, coordination/README.md\n  \
     (= `cargo xtask board …` khi workspace build được; = `cargo run -p textvn-board -- …` khi WIP hỏng)\n  \
     status                       khoá phát hành · task đang nhận · tệp giữ chỗ · số thư chưa đọc\n  \
     inbox | ack                  xem thư gửi mình/`*` chưa đọc | đánh dấu đã đọc tới giờ\n  \
     claim <TASK> [--msg ..]      nhận task = block 1/3 (30'); từ chối nếu agent khác giữ và chưa quá hạn\n  \
                                  báo cáo, hoặc Dep: trong P0-7 chưa done (--dor-override --msg <lý do>)\n  \
     report <TASK> --doing .. --where .. --state ..   G25: báo cáo ≤ 30' một lần (đang làm gì · ở đâu ·\n  \
                                  tình hình); quá 30' không báo cáo ⇒ agent khác được tiếp quản\n  \
     extend <TASK> --doing .. --where .. --state .. --msg <lý do>   xin block kế (tối đa 3 = 90')\n  \
     handoff <TASK> --to <agent> --msg ..     giao lại task (người nhận thấy trong inbox)\n  \
     release <TASK> --status done|abandoned|blocked|partial [--commit <sha>] [--msg ..]\n  \
     reserve <path...> --task <TASK> [--lease 4]   giữ chỗ tệp/thư mục (`dir/`, `prefix*`)\n  \
     unreserve [path...]          bỏ giữ chỗ (không đường dẫn = bỏ hết của mình)\n  \
     guard <path...>              exit 1 nếu tệp đang bị agent khác giữ chỗ (chạy trước commit)\n  \
     notify --to <agent|*> --msg .. [--task T]  gửi thông báo · review-request / review-done tương tự\n  \
     rm-lock --msg vX.Y.Z | rm-unlock          khoá/nhả quyền chạy quy trình phát hành (một agent)\n  \
     log [--n 30]                 30 sự kiện cuối\n  \
     branch-keep <nhánh> --msg <lý do> --until <6h|2d> --recheck <2h|1d> [--task T]   G27: giữ nhánh\n  \
                                  ngoài main/approved (tối đa 7d mỗi lần; recheck ≤ until); khai báo lại = gia hạn\n  \
     branch-drop <nhánh>          bỏ khai báo (đã xoá / đã xong nhánh)\n  \
     branches [--local] [--no-fetch]   soát nhánh: chưa khai báo / quá hạn / tới hạn kiểm lại / đã vào main\n  \
     restore                      BOARD-BAK (E141): hợp lại dòng bị stash/checkout/reset gỡ khỏi board từ\n  \
                                  bản sao trong .git (mọi lệnh ghi cũng tự làm; `status` cảnh báo khi thiếu)\n  \
     watch [--inbox] [--timeout 1500] [--interval 5] [--from-now]   G26 pub/sub: chạy NỀN, thoát khi board có\n  \
                                  sự kiện mới của agent khác (--inbox: chỉ thư cần phản hồi); xử lý rồi chạy lại\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e95_task_deps_from_plan_card() {
        let plan = "**SF-2 · toggle (L, Dep: SF-1b, SF-1f)**\n\
                    **SF-3 · compose (L, Dep: SF-2)** — text\n\
                    **ARM-L1 · CI (M, Dep: —)**\n\
                    **ARM-M3 · Notarization (S, Dep: secrets Apple)** — chờ\n";
        assert_eq!(
            task_deps(plan, "SF-2"),
            Some(vec!["SF-1b".into(), "SF-1f".into()])
        );
        assert_eq!(task_deps(plan, "SF-3"), Some(vec!["SF-2".into()]));
        assert_eq!(task_deps(plan, "ARM-L1"), Some(vec![]));
        assert_eq!(task_deps(plan, "ARM-M3"), Some(vec![]));
        assert_eq!(task_deps(plan, "SF-30"), None);
    }

    #[test]
    fn e95_missing_deps_needs_release_done() {
        let ev = |pairs: &[(&str, &str)]| -> Event {
            pairs
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect()
        };
        let st = derive(vec![
            ev(&[
                ("kind", "claim"),
                ("agent", "a"),
                ("task", "SF-1b"),
                ("epoch", "1"),
            ]),
            ev(&[
                ("kind", "release"),
                ("agent", "a"),
                ("task", "SF-1b"),
                ("status", "done"),
                ("epoch", "2"),
            ]),
            ev(&[
                ("kind", "claim"),
                ("agent", "a"),
                ("task", "SF-1f"),
                ("epoch", "3"),
            ]),
            ev(&[
                ("kind", "release"),
                ("agent", "a"),
                ("task", "SF-1f"),
                ("status", "blocked"),
                ("epoch", "4"),
            ]),
            ev(&[
                ("kind", "claim"),
                ("agent", "b"),
                ("task", "SF-2"),
                ("epoch", "5"),
            ]),
        ]);
        let deps = vec!["SF-1b".to_string(), "SF-1f".to_string(), "SF-2".to_string()];
        assert_eq!(
            missing_deps(&st, &deps),
            vec!["SF-1f".to_string(), "SF-2".to_string()]
        );
    }

    #[test]
    fn e95_unknown_flag_rejected_before_write() {
        // Không có tệp board nào bị chạm: lỗi trả về trước khi đọc/ghi.
        let v = |xs: &[&str]| xs.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let err = cli(&v(&["claim", "SF-3", "--dry-run", "--agent", "x"])).unwrap_err();
        assert!(err.contains("--dry-run"), "{err}");
        let err = cli(&v(&["release", "SF-3", "--status", "done", "--to", "y"])).unwrap_err();
        assert!(err.contains("--to"), "{err}");
        assert!(allowed_flags("claim").contains(&"dor-override"));
    }

    #[test]
    fn board_1b_cargo_external_subcommand_argv() {
        let v = |xs: &[&str]| xs.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        // `cargo board status --agent a` ⇒ cargo-board nhận ["board","status","--agent","a"].
        assert_eq!(
            cargo_subcommand_args(v(&["board", "status", "--agent", "a"])),
            v(&["status", "--agent", "a"])
        );
        // Gọi thẳng binary / `cargo run -p textvn-board -- status`: giữ nguyên.
        assert_eq!(cargo_subcommand_args(v(&["status"])), v(&["status"]));
        assert_eq!(cargo_subcommand_args(v(&[])), v(&[]));
        // Chỉ bỏ MỘT `board` đứng đầu.
        assert_eq!(cargo_subcommand_args(v(&["board", "board"])), v(&["board"]));
    }

    fn e(pairs: &[(&str, &str)]) -> Event {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn json_roundtrip_with_vietnamese_quotes_and_control_chars() {
        let ev = e(&[
            ("agent", "claude-opus-c4c5"),
            ("msg", "Đã xong \"SF-1a\" \\ path C:\\x\nline2\ttab"),
            ("kind", "note"),
        ]);
        let line = encode(&ev);
        assert!(!line.contains('\n'), "một sự kiện = một dòng");
        assert_eq!(decode(&line).unwrap(), ev);
        assert_eq!(
            decode(r#"{"msg":"\u0110\u1eaf\ud83d\ude00"}"#).unwrap()["msg"],
            "Đắ😀"
        );
        assert!(decode("{\"a\":1}").is_none(), "chỉ nhận giá trị chuỗi");
        assert!(decode("{\"a\":\"b\"} rác").is_none());
        assert_eq!(decode("{}").unwrap(), Event::new());
    }

    #[test]
    fn iso_utc_known_values() {
        assert_eq!(iso_utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(iso_utc(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(iso_utc(1_798_416_000), "2026-12-28T00:00:00Z");
    }

    fn claim(agent: &str, task: &str, t: u64) -> Event {
        e(&[
            ("kind", "claim"),
            ("agent", agent),
            ("task", task),
            ("epoch", &t.to_string()),
        ])
    }

    /// Sau mốc G25 (mọi test G25 chạy ở thời điểm này trở đi).
    const T0: u64 = G25_EPOCH + 10_000;

    fn report(agent: &str, task: &str, t: u64, kind: &str) -> Event {
        e(&[
            ("kind", kind),
            ("agent", agent),
            ("task", task),
            ("doing", "viết test G25 cho board"),
            ("where", "board/src/lib.rs (worktree audit2)"),
            ("state", "xong derive, còn status + docs"),
            ("msg", "cần thêm block để viết docs"),
            ("epoch", &t.to_string()),
        ])
    }

    /// E152 P/N/B: ghi chú phải có nội dung; chữ vị trí được nhận làm nội dung.
    #[test]
    fn e152_note_chu_vi_tri_la_noi_dung_va_note_rong_bi_tu_choi() {
        let st = derive(vec![]);
        // Dương: `board note "alloc E151"` ⇒ msg = chữ vị trí.
        let mut n = ev("note", "a");
        note_positional_msg("note", &mut n, &["alloc".into(), "E151".into()]);
        assert_eq!(field(&n, "msg"), "alloc E151");
        assert!(validate(&st, n, T0).is_ok());
        // Âm: không nội dung (sự cố 11:59:24Z) ⇒ từ chối, không ghi sự kiện rỗng.
        assert!(validate(&st, ev("note", "a"), T0).is_err());
        let blank = e(&[("kind", "note"), ("agent", "a"), ("msg", "   ")]);
        assert!(validate(&st, blank, T0).is_err());
        // Biên: có --msg thì chữ vị trí KHÔNG ghi đè; lệnh khác không bị đổi.
        let mut m = e(&[("kind", "note"), ("agent", "a"), ("msg", "từ --msg")]);
        note_positional_msg("note", &mut m, &["khác".into()]);
        assert_eq!(field(&m, "msg"), "từ --msg");
        let mut other = ev("notify", "a");
        note_positional_msg("notify", &mut other, &["x".into()]);
        assert_eq!(field(&other, "msg"), "");
    }

    #[test]
    fn claim_is_exclusive_until_report_is_overdue() {
        let st = derive(vec![claim("a", "SF-1a", T0)]);
        let try_b = e(&[("kind", "claim"), ("agent", "b"), ("task", "SF-1a")]);
        assert!(validate(&st, try_b.clone(), T0 + BLOCK_SECS - 1).is_err());
        let ok = validate(&st, try_b, T0 + BLOCK_SECS).expect("quá 30' không báo cáo ⇒ tiếp quản");
        assert_eq!(field(&ok, "takeover_from"), "a");
        assert_eq!(field(&ok, "to"), "a", "chủ cũ thấy trong inbox");
        let again = e(&[("kind", "claim"), ("agent", "a"), ("task", "SF-1a")]);
        assert!(
            validate(&st, again, T0 + 60).is_err(),
            "G25: chính chủ không được claim lại để reset block — dùng report/extend"
        );
    }

    #[test]
    fn heartbeat_extends_and_handoff_transfers_ownership() {
        let st = derive(vec![
            claim("a", "T", T0),
            report("a", "T", T0 + 600, "heartbeat"),
        ]);
        assert_eq!(
            st.claims["T"].expires,
            T0 + BLOCK_SECS,
            "báo cáo không vượt quá block đã cấp"
        );
        let ho = e(&[
            ("kind", "handoff"),
            ("agent", "a"),
            ("task", "T"),
            ("to", "b"),
            ("epoch", &(T0 + 700).to_string()),
        ]);
        let st = derive(vec![claim("a", "T", T0), ho]);
        assert_eq!(st.claims["T"].agent, "b");
        assert_eq!(
            st.claims["T"].blocks, 1,
            "người nhận giao lại bắt đầu block 1"
        );
        let mut b_hb = report("b", "T", 0, "heartbeat");
        b_hb.remove("epoch");
        assert!(validate(&st, b_hb, T0 + 800).is_ok());
        let mut a_hb = report("a", "T", 0, "heartbeat");
        a_hb.remove("epoch");
        assert!(
            validate(&st, a_hb, T0 + 800).is_err(),
            "đã giao thì không còn quyền"
        );
    }

    /// E110: board có dòng trùng y hệt ⇒ phát hiện (guard từ chối bản stage); dòng khác nhau 1 ký tự thì không.
    #[test]
    fn e110_duplicate_board_lines_are_detected() {
        let a = r#"{"agent":"a","epoch":"1","kind":"note","msg":"x"}"#;
        let b = r#"{"agent":"a","epoch":"2","kind":"note","msg":"x"}"#;
        assert!(duplicate_lines(&format!("{a}\n{b}\n")).is_empty());
        assert_eq!(
            duplicate_lines(&format!("{a}\n{b}\n{a}\n{a}\n")),
            vec![a.to_string()]
        );
        assert_eq!(
            duplicate_lines(&format!("{a}\r\n{a}\n\n")),
            vec![a.to_string()],
            "CRLF/dòng trống"
        );
    }

    /// E109: tiếp quản rồi nhả task ⇒ giữ chỗ cũ của chủ trước KHÔNG sống lại theo lease giờ.
    #[test]
    fn e109_reservations_of_taken_over_or_released_task_stay_dead() {
        let res_a = e(&[
            ("kind", "reserve"),
            ("agent", "a"),
            ("task", "T"),
            ("paths", "core/src/lib.rs"),
            ("epoch", &(T0 + 5).to_string()),
        ]);
        let take = e(&[
            ("kind", "claim"),
            ("agent", "b"),
            ("task", "T"),
            ("epoch", &(T0 + BLOCK_SECS + 1).to_string()),
        ]);
        let p = vec!["core/src/lib.rs".to_string()];
        let st = derive(vec![claim("a", "T", T0), res_a.clone(), take.clone()]);
        assert!(
            st.reservations.iter().all(|r| r.agent != "a"),
            "tiếp quản xoá giữ chỗ chủ cũ"
        );
        let rel = e(&[
            ("kind", "release"),
            ("agent", "b"),
            ("task", "T"),
            ("status", "done"),
            ("epoch", &(T0 + BLOCK_SECS + 60).to_string()),
        ]);
        // Agent thứ ba giữ chỗ dưới cùng nhãn task khi b đang làm ⇒ b nhả task thì cũng hết.
        let res_c = e(&[
            ("kind", "reserve"),
            ("agent", "c"),
            ("task", "T"),
            ("paths", "core/src/lib.rs"),
            ("epoch", &(T0 + BLOCK_SECS + 10).to_string()),
        ]);
        let st = derive(vec![claim("a", "T", T0), res_a, take, res_c, rel]);
        assert!(
            guard_conflicts(&st, "d", &p, T0 + BLOCK_SECS + 120).is_empty(),
            "task đã nhả ⇒ không còn giữ chỗ nào sống lại: {:?}",
            st.reservations
        );
    }

    /// G25: dòng log/inbox hiện đủ nội dung báo cáo + nguồn tiếp quản (người đọc board thấy tình hình thật).
    #[test]
    fn g25_event_line_shows_report_and_takeover() {
        let r = report("a", "T", T0, "report");
        let line = event_line(&r);
        for want in [
            "làm: viết test G25",
            "ở: board/src/lib.rs",
            "tình hình: xong derive",
        ] {
            assert!(line.contains(want), "{line}");
        }
        let st = derive(vec![claim("a", "T", T0)]);
        let take = e(&[("kind", "claim"), ("agent", "b"), ("task", "T")]);
        let taken = validate(&st, take, T0 + BLOCK_SECS).unwrap();
        assert!(
            event_line(&taken).contains("TIẾP QUẢN từ `a`"),
            "{}",
            event_line(&taken)
        );
    }

    /// G25: báo cáo bắt buộc đủ "đang làm gì · ở đâu · tình hình" (heartbeat trống bị từ chối).
    #[test]
    fn g25_report_needs_doing_where_state() {
        let st = derive(vec![claim("a", "T", T0)]);
        let empty = e(&[("kind", "heartbeat"), ("agent", "a"), ("task", "T")]);
        assert!(validate(&st, empty, T0 + 60).is_err());
        let mut thin = report("a", "T", 0, "report");
        thin.remove("epoch");
        thin.insert("state".into(), "ok".into());
        let err = validate(&st, thin, T0 + 60).unwrap_err();
        assert!(err.contains("--state"), "{err}");
        let mut good = report("a", "T", 0, "report");
        good.remove("epoch");
        assert!(validate(&st, good, T0 + 60).is_ok());
    }

    /// G25: báo cáo ≤ 30' giữ task; mỗi `extend` +1 block; tối đa 3 block (90'); hết ⇒ chỉ release.
    #[test]
    fn g25_blocks_report_extend_max_three() {
        let mut evs = vec![
            claim("a", "T", T0),
            report("a", "T", T0 + 20 * 60, "report"),
        ];
        let st = derive(evs.clone());
        assert_eq!(
            st.claims["T"].expires,
            T0 + BLOCK_SECS,
            "trần = hết block 1"
        );
        evs.push(report("a", "T", T0 + 25 * 60, "extend"));
        let st = derive(evs.clone());
        let c = &st.claims["T"];
        assert_eq!((c.blocks, c.deadline()), (2, T0 + 2 * BLOCK_SECS));
        assert_eq!(
            c.expires,
            T0 + 25 * 60 + BLOCK_SECS,
            "báo cáo kế tiếp trong 30'"
        );
        assert!(c.report.contains("board/src/lib.rs"), "{}", c.report);
        evs.push(report("a", "T", T0 + 50 * 60, "extend"));
        let st = derive(evs.clone());
        assert_eq!(st.claims["T"].blocks, 3);
        let mut more = report("a", "T", 0, "extend");
        more.remove("epoch");
        let err = validate(&st, more, T0 + 70 * 60).unwrap_err();
        assert!(err.contains("hết 3 block"), "{err}");
        let mut late = report("a", "T", 0, "report");
        late.remove("epoch");
        assert!(
            validate(&st, late, T0 + 3 * BLOCK_SECS + 1).is_err(),
            "quá 90' không báo cáo/gia hạn được nữa"
        );
        let partial = e(&[
            ("kind", "release"),
            ("agent", "a"),
            ("task", "T"),
            ("status", "partial"),
        ]);
        assert!(validate(&st, partial, T0 + 3 * BLOCK_SECS + 1).is_ok());
        let mut no_reason = report("a", "T", 0, "extend");
        no_reason.remove("epoch");
        no_reason.insert("msg".into(), " ".into());
        let st1 = derive(vec![claim("a", "T", T0)]);
        assert!(
            validate(&st1, no_reason, T0 + 60).is_err(),
            "extend cần lý do"
        );
    }

    /// G25: giữ chỗ gắn task sống theo task — quá hạn báo cáo / bị tiếp quản ⇒ tệp được giải phóng.
    #[test]
    fn g25_reservations_follow_task_liveness() {
        let res = e(&[
            ("kind", "reserve"),
            ("agent", "a"),
            ("task", "T"),
            ("paths", "core/src/lib.rs"),
            ("epoch", &(T0 + 5).to_string()),
        ]);
        let st = derive(vec![claim("a", "T", T0), res.clone()]);
        let p = vec!["core/src/lib.rs".to_string()];
        assert_eq!(guard_conflicts(&st, "b", &p, T0 + 60).len(), 1);
        assert!(
            guard_conflicts(&st, "b", &p, T0 + BLOCK_SECS + 1).is_empty(),
            "chủ task quá hạn báo cáo ⇒ tệp tự nhả"
        );
        let take = e(&[
            ("kind", "claim"),
            ("agent", "b"),
            ("task", "T"),
            ("epoch", &(T0 + BLOCK_SECS + 2).to_string()),
        ]);
        let st = derive(vec![claim("a", "T", T0), res, take]);
        assert!(guard_conflicts(&st, "b", &p, T0 + BLOCK_SECS + 10).is_empty());
        // Giữ chỗ cho nhãn không phải task đang nhận (mã lỗi E…) giữ lease giờ như cũ.
        let label = e(&[
            ("kind", "reserve"),
            ("agent", "a"),
            ("task", "E999"),
            ("paths", "x.rs"),
            ("epoch", &T0.to_string()),
        ]);
        let st = derive(vec![label]);
        let x = vec!["x.rs".to_string()];
        assert_eq!(guard_conflicts(&st, "b", &x, T0 + 3 * 3600).len(), 1);
    }

    /// G25: task nhận TRƯỚC khi luật có hiệu lực được ân hạn một block tính từ `G25_EPOCH`; người
    /// cũ thấy thông báo tiếp quản trong inbox.
    #[test]
    fn g25_pre_rule_claims_get_grace_and_takeover_reaches_inbox() {
        let st = derive(vec![claim("a", "OLD", G25_EPOCH - 86_400)]);
        let c = &st.claims["OLD"];
        assert_eq!(c.expires, G25_EPOCH + BLOCK_SECS);
        let try_b = e(&[("kind", "claim"), ("agent", "b"), ("task", "OLD")]);
        assert!(validate(&st, try_b.clone(), G25_EPOCH + 60).is_err());
        let taken = validate(&st, try_b, G25_EPOCH + BLOCK_SECS).unwrap();
        let st = derive(vec![claim("a", "OLD", G25_EPOCH - 86_400), taken]);
        assert_eq!(st.claims["OLD"].agent, "b");
        assert_eq!(inbox(&st, "a").len(), 1, "chủ cũ nhận thông báo tiếp quản");
    }

    #[test]
    fn release_requires_owner_and_status() {
        let st = derive(vec![claim("a", "T", 1000)]);
        let bad = e(&[("kind", "release"), ("agent", "a"), ("task", "T")]);
        assert!(validate(&st, bad, 2000).is_err());
        let other = e(&[
            ("kind", "release"),
            ("agent", "b"),
            ("task", "T"),
            ("status", "done"),
        ]);
        assert!(validate(&st, other, 2000).is_err());
        let ok = e(&[
            ("kind", "release"),
            ("agent", "a"),
            ("task", "T"),
            ("status", "done"),
            ("commit", "abc123"),
            ("epoch", "3000"),
        ]);
        let st = derive(vec![claim("a", "T", 1000), ok]);
        assert!(st.claims.is_empty());
        assert_eq!(st.finished["T"], ("done".to_string(), "abc123".to_string()));
    }

    #[test]
    fn reservations_guard_other_agents_only() {
        let res = e(&[
            ("kind", "reserve"),
            ("agent", "a"),
            ("task", "SF-2"),
            (
                "paths",
                "session/;adapters\\linux-common/src/compose.c;docs/specs/x*",
            ),
            ("epoch", "1000"),
        ]);
        let st = derive(vec![res]);
        let paths = vec![
            "session/src/lib.rs".to_string(),
            "./adapters/linux-common/src/compose.c".to_string(),
            "docs/specs/xyz.md".to_string(),
            "README.md".to_string(),
        ];
        assert_eq!(guard_conflicts(&st, "b", &paths, 2000).len(), 3);
        assert!(
            guard_conflicts(&st, "a", &paths, 2000).is_empty(),
            "chính chủ không bị chặn"
        );
        assert!(
            guard_conflicts(&st, "b", &paths, 1000 + RESERVE_LEASE_H * 3600 + 1).is_empty(),
            "hết lease ⇒ không chặn"
        );
        let clash = e(&[
            ("kind", "reserve"),
            ("agent", "b"),
            ("paths", "session/src/lib.rs"),
        ]);
        assert!(validate(&st, clash, 2000).is_err());
        let un = e(&[
            ("kind", "unreserve"),
            ("agent", "a"),
            ("paths", ""),
            ("epoch", "1500"),
        ]);
        let st2 = derive(vec![
            e(&[
                ("kind", "reserve"),
                ("agent", "a"),
                ("paths", "session/"),
                ("epoch", "1000"),
            ]),
            un,
        ]);
        assert!(
            st2.reservations.is_empty(),
            "unreserve không đường dẫn = bỏ hết"
        );
    }

    #[test]
    fn inbox_shows_unread_direct_and_broadcast_messages() {
        let n1 = e(&[
            ("kind", "notify"),
            ("agent", "a"),
            ("to", "b"),
            ("msg", "SF-1a xong"),
            ("epoch", "100"),
        ]);
        let n2 = e(&[
            ("kind", "notify"),
            ("agent", "c"),
            ("to", "*"),
            ("msg", "đừng sửa ffi.h"),
            ("epoch", "200"),
        ]);
        let n3 = e(&[
            ("kind", "notify"),
            ("agent", "a"),
            ("to", "c"),
            ("msg", "riêng c"),
            ("epoch", "300"),
        ]);
        let ack = e(&[("kind", "ack"), ("agent", "b"), ("epoch", "150")]);
        let st = derive(vec![n1, n2, n3, ack]);
        let unread: Vec<&str> = inbox(&st, "b").iter().map(|e| field(e, "msg")).collect();
        assert_eq!(unread, vec!["đừng sửa ffi.h"]);
        assert!(inbox(&st, "c").iter().all(|e| field(e, "agent") != "c"));
    }

    #[test]
    fn release_manager_lock_is_exclusive() {
        let lock = e(&[
            ("kind", "rm-lock"),
            ("agent", "a"),
            ("msg", "v0.2.94"),
            ("epoch", "1000"),
        ]);
        let st = derive(vec![lock.clone()]);
        let b = e(&[("kind", "rm-lock"), ("agent", "b"), ("msg", "v0.2.95")]);
        assert!(validate(&st, b.clone(), 2000).is_err());
        let unlock = e(&[("kind", "rm-unlock"), ("agent", "a"), ("epoch", "3000")]);
        let st = derive(vec![lock, unlock]);
        assert!(st.rm_lock.is_none());
        assert!(validate(&st, b, 4000).is_ok());
    }

    #[test]
    fn union_merged_lines_are_ordered_by_epoch() {
        let text = format!(
            "{}\n{}\n",
            encode(&claim("b", "T", 2000)),
            encode(&claim("a", "T", 1000))
        );
        let st = derive(parse_all(&text));
        assert_eq!(
            st.claims["T"].agent, "b",
            "sự kiện mới hơn thắng dù đứng trước"
        );
    }

    #[test]
    fn append_round_trip_on_temp_board() {
        let dir = std::env::temp_dir().join(format!("textvn-board-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("board.jsonl");
        // Không dùng biến môi trường (test song song): gọi phần lõi trực tiếp.
        std::fs::create_dir_all(&dir).unwrap();
        let st = derive(Vec::new());
        let ev = validate(
            &st,
            e(&[("kind", "claim"), ("agent", "a"), ("task", "SF-1a")]),
            now_epoch(),
        )
        .unwrap();
        std::fs::write(&path, format!("{}\n", encode(&ev))).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        let st = derive(parse_all(&text));
        assert_eq!(st.claims["SF-1a"].agent, "a");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// G26: một dòng sự kiện JSON như `append` ghi.
    fn g26_line(ts: &str, agent: &str, kind: &str, to: &str) -> String {
        let mut e = Event::new();
        e.insert("ts".into(), ts.into());
        e.insert("agent".into(), agent.into());
        e.insert("kind".into(), kind.into());
        if !to.is_empty() {
            e.insert("to".into(), to.into());
        }
        encode(&e)
    }

    #[test]
    fn g26_watch_chi_danh_thuc_su_kien_moi_cua_agent_khac() {
        let l1 = g26_line("2026-11-30T01:00:00Z", "a", "claim", "");
        let l2 = g26_line("2026-11-30T01:01:00Z", "b", "report", "");
        let l3 = g26_line("2026-11-30T01:02:00Z", "a", "notify", "b");
        let all = [l1.as_str(), l2.as_str(), l3.as_str()];
        // Con trỏ sau dòng 1 ⇒ dòng 2, 3 mới; với `a`: chỉ dòng của b (report) đánh thức, thư a tự gửi thì không.
        let cur = WatchCursor::at_end(&all[..1]);
        let fresh = new_lines(&all, &cur);
        assert_eq!(fresh.len(), 2);
        let wa = wake_events(&fresh, "a", false);
        assert_eq!(wa.len(), 1);
        assert_eq!(field(&wa[0], "kind"), "report");
        // Với `b`: thư a gửi b cần phản hồi; `--inbox` chỉ giữ thư đó.
        let wb = wake_events(&fresh, "b", true);
        assert_eq!(wb.len(), 1);
        assert!(needs_reply(&wb[0], "b"));
        // Con trỏ ở cuối ⇒ không có gì mới.
        assert!(new_lines(&all, &WatchCursor::at_end(&all)).is_empty());
    }

    #[test]
    fn g26_tep_bi_viet_lai_thi_dung_ts_khong_danh_thuc_ca_lich_su() {
        let l1 = g26_line("2026-11-30T01:00:00Z", "a", "claim", "");
        let l2 = g26_line("2026-11-30T01:01:00Z", "b", "report", "");
        let l3 = g26_line("2026-11-30T01:05:00Z", "b", "notify", "*");
        let before = [l1.as_str(), l2.as_str()];
        let cur = WatchCursor::at_end(&before);
        // `git checkout` thay tệp: thứ tự khác, có thêm dòng mới hơn ⇒ chỉ dòng có ts mới hơn được coi là mới.
        let after = [l2.as_str(), l1.as_str(), l3.as_str()];
        let fresh = new_lines(&after, &cur);
        assert_eq!(fresh, vec![l3.as_str()]);
        // Mã hoá / giải mã con trỏ.
        assert_eq!(WatchCursor::decode(&cur.encode()), Some(cur));
    }

    #[test]
    fn g26_can_phan_hoi_gom_thu_rieng_sao_va_tiep_quan() {
        let mut e = Event::new();
        e.insert("agent".into(), "b".into());
        e.insert("kind".into(), "notify".into());
        e.insert("to".into(), "c".into());
        assert!(!needs_reply(&e, "a"), "thư gửi người khác");
        e.insert("to".into(), "*".into());
        assert!(needs_reply(&e, "a"));
        let mut t = Event::new();
        t.insert("agent".into(), "b".into());
        t.insert("kind".into(), "claim".into());
        t.insert("takeover_from".into(), "a".into());
        assert!(needs_reply(&t, "a"), "bị tiếp quản task phải biết ngay");
        t.insert("takeover_from".into(), "z".into());
        assert!(!needs_reply(&t, "a"));
    }

    /// E123: sự kiện giống hệt một dòng đã có ⇒ thêm `seq` cho khác (không mất sự kiện, không sinh dòng trùng E110).
    #[test]
    fn e123_append_khong_bao_gio_ghi_dong_trung() {
        let mut e = Event::new();
        e.insert("ts".into(), "2026-11-30T07:25:56Z".into());
        e.insert("agent".into(), "a".into());
        e.insert("kind".into(), "extend".into());
        let first = encode(&e);
        // Chưa có dòng trùng ⇒ giữ nguyên.
        assert_eq!(unique_event(e.clone(), "khác\n"), e);
        // Đã có ⇒ seq=2; đã có cả seq=2 ⇒ seq=3.
        let two = unique_event(e.clone(), &format!("{first}\n"));
        assert_eq!(field(&two, "seq"), "2");
        let second = encode(&two);
        let three = unique_event(e.clone(), &format!("{first}\n{second}\n"));
        assert_eq!(field(&three, "seq"), "3");
        let text = format!("{first}\n{second}\n{}\n", encode(&three));
        assert!(duplicate_lines(&text).is_empty(), "không còn dòng trùng");
    }

    fn keep_ev(agent: &str, branch: &str, msg: &str, until: &str, recheck: &str) -> Event {
        e(&[
            ("kind", "branch-keep"),
            ("agent", agent),
            ("branch", branch),
            ("msg", msg),
            ("until", until),
            ("recheck", recheck),
        ])
    }

    /// G27 mở rộng — đọc khoảng thời gian: dương / âm / biên.
    #[test]
    fn g27_parse_span_pnb() {
        assert_eq!(parse_span("30m"), Some(1800));
        assert_eq!(parse_span("6h"), Some(21_600));
        assert_eq!(parse_span(" 2d "), Some(172_800));
        for bad in ["", "d", "0h", "-1d", "1.5h", "2w", "12", "h2", "1 d", "1đ"] {
            assert_eq!(parse_span(bad), None, "{bad:?}");
        }
        assert_eq!(parse_span("1m"), Some(60), "biên dưới");
        assert_eq!(parse_span("99999999999999999999d"), None, "tràn số");
    }

    /// G27 mở rộng — khai báo giữ nhánh: dương (ghi đủ mốc), âm (thiếu lý do / hạn / mốc kiểm lại,
    /// nhánh dài hạn, recheck > until, quá 7 ngày, chiếm khai báo người khác), biên (đúng 7d, recheck = until).
    #[test]
    fn g27_branch_keep_validate_pnb() {
        let st = derive(Vec::new());
        let now = 1_000_000;
        let ok = validate(
            &st,
            keep_ev("a", "loop-5f", "cho rm-unlock de push", "6h", "2h"),
            now,
        )
        .unwrap();
        assert_eq!(field(&ok, "until_epoch"), (now + 21_600).to_string());
        assert_eq!(field(&ok, "recheck_epoch"), (now + 7200).to_string());
        // Âm.
        for (bad, why) in [
            (keep_ev("a", "x", "ngan", "6h", "2h"), "lý do < 8 ký tự"),
            (keep_ev("a", "x", "ly do day du", "", "2h"), "thiếu --until"),
            (
                keep_ev("a", "x", "ly do day du", "6h", ""),
                "thiếu --recheck",
            ),
            (
                keep_ev("a", "x", "ly do day du", "6h", "7h"),
                "recheck > until",
            ),
            (keep_ev("a", "x", "ly do day du", "8d", "1d"), "quá 7 ngày"),
            (
                keep_ev("a", "main", "ly do day du", "6h", "2h"),
                "nhánh dài hạn",
            ),
            (
                keep_ev("a", "approved", "ly do day du", "6h", "2h"),
                "nhánh dài hạn",
            ),
            (
                keep_ev("a", "", "ly do day du", "6h", "2h"),
                "thiếu tên nhánh",
            ),
        ] {
            assert!(validate(&st, bad, now).is_err(), "{why}");
        }
        // Biên: đúng 7 ngày và recheck = until hợp lệ.
        assert!(validate(&st, keep_ev("a", "x", "ly do day du", "7d", "7d"), now).is_ok());
        // Người khác đang giữ (còn hạn) ⇒ không chiếm được; chính mình khai báo lại (gia hạn) được.
        let mut held = ok.clone();
        held.insert("epoch".into(), now.to_string());
        let st = derive(vec![held]);
        let steal = keep_ev("b", "loop-5f", "toi muon giu nhanh", "1h", "1h");
        assert!(validate(&st, steal.clone(), now + 60).is_err());
        assert!(
            validate(&st, steal, now + 21_600).is_ok(),
            "quá hạn ⇒ người khác khai báo được"
        );
        assert!(validate(
            &st,
            keep_ev("a", "loop-5f", "gia han them 1 ngay", "1d", "6h"),
            now + 60
        )
        .is_ok());
    }

    /// G27 mở rộng — phân loại nhánh: mọi trạng thái + biên đúng mốc kiểm lại / hết hạn; `branch-drop`.
    #[test]
    fn g27_branch_verdict_and_drop_pnb() {
        let now = 2_000_000;
        let mut k = validate(
            &derive(Vec::new()),
            keep_ev("a", "feat", "dang review", "6h", "2h"),
            now,
        )
        .unwrap();
        k.insert("epoch".into(), now.to_string());
        let st = derive(vec![k]);
        assert_eq!(
            branch_verdict(&st, "main", false, now),
            BranchVerdict::Protected
        );
        assert_eq!(
            branch_verdict(&st, "approved", true, now),
            BranchVerdict::Protected
        );
        assert_eq!(
            branch_verdict(&st, "feat", true, now),
            BranchVerdict::Merged,
            "đã vào main thắng khai báo"
        );
        assert_eq!(
            branch_verdict(&st, "khac", false, now),
            BranchVerdict::Undeclared
        );
        assert_eq!(
            branch_verdict(&st, "feat", false, now + 7199),
            BranchVerdict::Kept
        );
        assert_eq!(
            branch_verdict(&st, "feat", false, now + 7200),
            BranchVerdict::RecheckDue,
            "đúng mốc kiểm lại"
        );
        assert_eq!(
            branch_verdict(&st, "feat", false, now + 21_600),
            BranchVerdict::Expired,
            "đúng mốc hết hạn"
        );
        // branch-drop: người khác không bỏ được khi còn hạn; chính chủ bỏ được; nhánh lạ ⇒ lỗi.
        let drop =
            |agent: &str, b: &str| e(&[("kind", "branch-drop"), ("agent", agent), ("branch", b)]);
        assert!(validate(&st, drop("b", "feat"), now + 60).is_err());
        assert!(
            validate(&st, drop("b", "feat"), now + 21_600).is_ok(),
            "quá hạn ⇒ ai cũng dọn được"
        );
        assert!(validate(&st, drop("a", "khac"), now).is_err());
        let mut d = validate(&st, drop("a", "feat"), now + 60).unwrap();
        d.insert("epoch".into(), (now + 60).to_string());
        let mut events = st.events.clone();
        events.push(d);
        let st2 = derive(events);
        assert!(st2.branch_keeps.is_empty());
        assert_eq!(
            branch_verdict(&st2, "feat", false, now + 120),
            BranchVerdict::Undeclared
        );
    }

    // ------------------------------------------------ BOARD-BAK (E141): bản sao + tự khôi phục

    const L_A: &str = r#"{"agent":"a","epoch":"1","kind":"note","msg":"A"}"#;
    const L_B: &str = r#"{"agent":"a","epoch":"2","kind":"note","msg":"B"}"#;
    const L_L1: &str = r#"{"agent":"b","epoch":"3","kind":"note","msg":"mat 1"}"#;
    const L_L2: &str = r#"{"agent":"b","epoch":"4","kind":"note","msg":"mat 2"}"#;
    const L_X: &str = r#"{"agent":"a","epoch":"9","kind":"note","msg":"X"}"#;

    fn lines(ls: &[&str]) -> String {
        ls.iter().map(|l| format!("{l}\n")).collect()
    }

    #[test]
    fn board_bak_duong_khoi_phuc_dong_bi_reset_go_dung_thu_tu() {
        // Dương: board ĐÃ commit = A B; checkout có thêm L1 L2 (chưa commit) — bản sao giữ cả bốn.
        // `reset --hard` gỡ L1 L2, rồi có sự kiện mới X ⇒ hợp = A B L1 L2 X (vẫn là nối thêm so với A B).
        let file = lines(&[L_A, L_B, L_X]);
        let mirror = lines(&[L_A, L_B, L_L1, L_L2]);
        let (out, n) = merge_mirror(&file, &mirror);
        assert_eq!(n, 2);
        assert_eq!(out, lines(&[L_A, L_B, L_L1, L_L2, L_X]));
        // Dòng mất kẹp giữa hai dòng còn giữ ⇒ đúng vị trí giữa.
        let (out, n) = merge_mirror(&lines(&[L_A, L_B, L_X]), &lines(&[L_A, L_L1, L_B]));
        assert_eq!(n, 1);
        assert_eq!(out, lines(&[L_A, L_L1, L_B, L_X]));
        assert!(
            duplicate_lines(&out).is_empty(),
            "E110: không sinh dòng trùng"
        );
    }

    #[test]
    fn board_bak_am_khong_thieu_dong_thi_giu_nguyen_tung_byte() {
        // Âm: bản sao là tập con / rỗng ⇒ 0 dòng, trả NGUYÊN văn bản (kể cả thiếu '\n' cuối) — không ghi lại tệp.
        let file = format!("{L_A}\n{L_B}\n{L_X}");
        for mirror in [String::new(), lines(&[L_A, L_B]), lines(&[L_A, L_B, L_X])] {
            let (out, n) = merge_mirror(&file, &mirror);
            assert_eq!(n, 0);
            assert_eq!(out, file);
        }
    }

    #[test]
    fn board_bak_bien_tep_rong_dau_tep_trung_dong_va_crlf() {
        // Biên: board bị xoá sạch ⇒ lấy lại toàn bộ bản sao.
        let (out, n) = merge_mirror("", &lines(&[L_A, L_B]));
        assert_eq!((out.as_str(), n), (lines(&[L_A, L_B]).as_str(), 2));
        // Dòng mất ĐỨNG ĐẦU (chưa có mốc nào) ⇒ đặt ở đầu tệp.
        let (out, n) = merge_mirror(&lines(&[L_B]), &lines(&[L_A, L_B]));
        assert_eq!((out, n), (lines(&[L_A, L_B]), 1));
        // Bản sao có dòng trùng + dòng trống + CRLF ⇒ mỗi dòng mất chỉ khôi phục MỘT lần.
        let mirror = format!("{L_A}\r\n\r\n{L_L1}\r\n{L_L1}\r\n{L_B}\r\n");
        let (out, n) = merge_mirror(&lines(&[L_A, L_B]), &mirror);
        assert_eq!((out, n), (lines(&[L_A, L_L1, L_B]), 1));
    }

    fn tmp_dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "textvn-board-bak-{tag}-{}-{}",
            std::process::id(),
            now_epoch()
        ));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn note(msg: &str) -> Event {
        e(&[("agent", "a"), ("kind", "note"), ("msg", msg)])
    }

    #[test]
    fn board_bak_io_pnb_append_tu_khoi_phuc_va_ban_sao_la_tap_cha() {
        let d = tmp_dir("io");
        let board = d.join("coordination").join("board.jsonl");
        let mirror = d.join("git").join("textvn-board").join("board.jsonl");
        // Dương: hai lần ghi ⇒ bản sao có cả hai; "reset" gỡ dòng 2 ⇒ lần ghi thứ ba tự khôi phục dòng 2.
        append_at(&board, Some(&mirror), note("mot"), 100).unwrap();
        append_at(&board, Some(&mirror), note("hai"), 101).unwrap();
        let full = std::fs::read_to_string(&board).unwrap();
        assert_eq!(std::fs::read_to_string(&mirror).unwrap(), full);
        let first = full.lines().next().unwrap().to_owned();
        std::fs::write(&board, format!("{first}\n")).unwrap();
        append_at(&board, Some(&mirror), note("ba"), 102).unwrap();
        let after = std::fs::read_to_string(&board).unwrap();
        let msgs: Vec<String> = parse_all(&after)
            .iter()
            .map(|ev| field(ev, "msg").to_owned())
            .collect();
        assert_eq!(msgs, ["mot", "hai", "ba"]);
        assert_eq!(std::fs::read_to_string(&mirror).unwrap(), after);
        // `restore` khi đủ ⇒ 0; gỡ hết ⇒ khôi phục 3.
        assert_eq!(restore_at(&board, Some(&mirror)).unwrap(), 0);
        std::fs::write(&board, "").unwrap();
        assert_eq!(restore_at(&board, Some(&mirror)).unwrap(), 3);
        assert_eq!(std::fs::read_to_string(&board).unwrap(), after);

        // Âm: không có bản sao ⇒ ghi như trước, không tạo tệp nào khác.
        let b2 = d.join("khong-ban-sao.jsonl");
        append_at(&b2, None, note("x"), 103).unwrap();
        assert_eq!(parse_all(&std::fs::read_to_string(&b2).unwrap()).len(), 1);

        // Biên: bản sao không mở được (cha là một TỆP) ⇒ chỉ cảnh báo, sự kiện vẫn ghi vào board.
        let blocker = d.join("la-tep");
        std::fs::write(&blocker, "x").unwrap();
        let b3 = d.join("b3.jsonl");
        append_at(&b3, Some(&blocker.join("board.jsonl")), note("y"), 104).unwrap();
        assert_eq!(parse_all(&std::fs::read_to_string(&b3).unwrap()).len(), 1);
        let _ = std::fs::remove_dir_all(&d);
    }
}
