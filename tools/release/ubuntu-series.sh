#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# ubuntu-series.sh — danh sách series Ubuntu nhận upload PPA + bản Rust cần dùng,
# hỏi THẲNG Launchpad API (không hard-code: series mới/EOL tự cập nhật) —
# DIST-PUB-1, docs/release/linux-distribution.md §4c.
#
#   ubuntu-series.sh            # in JSON: [{"series":"noble","rust":"1.85"},…]
#
# Luật chọn:
#   - series đang được hỗ trợ (status "Supported" / "Current Stable Release"),
#     version >= 22.04 LTS (22.04 có GTK 4.6, Fcitx5 5.0.14 = mức tối thiểu của
#     adapters/linux-fcitx5, và gói rustc-1.85 trong jammy-updates — đã build
#     thật trong verify-ubuntu jammy; 20.04 hết hỗ trợ chuẩn, không có Fcitx5 5.x);
#   - workspace cần rustc >= MIN_RUST (1.85 — CI ci-deb build trên Debian 13 có
#     rustc 1.85; 1.80 không biên dịch được textvn-assist). rustc mặc định của
#     series >= MIN_RUST ⇒ "rust":"" (dùng cargo/rustc mặc định); thấp hơn mà
#     series có gói rustc-<MIN_RUST> (Ubuntu backport, vd. 22.04, 24.04) ⇒ "rust":"1.85";
#     không có cả hai ⇒ bỏ series (cảnh báo ra stderr).
set -euo pipefail

MIN_RUST="${MIN_RUST:-1.85}"
MIN_SERIES="${MIN_SERIES:-22.04}"
LP="https://api.launchpad.net/devel"

lp_get() {
    curl -fsSL --retry 5 --retry-delay 3 --max-time 60 "$1"
}
# "1.75.0+dfsg0ubuntu1-0ubuntu1" → 1075 ; "1.85.1…" → 1085 (so sánh số nguyên)
rust_num() { sed -n 's/^\([0-9]*\)\.\([0-9]*\).*/\1 \2/p' <<<"$1" | awk '{printf "%d", $1*1000+$2}'; }
ver_num() { awk -F. '{printf "%d", $1*100+$2}' <<<"$1"; }

min_rust_num="$(rust_num "$MIN_RUST.0")"
min_series_num="$(ver_num "$MIN_SERIES")"

# Gói NHỊ PHÂN `rustc` đã publish (amd64, mọi pocket) → version cao nhất, bỏ epoch.
# Phải hỏi bản nhị phân: từ 25.04 gói `rustc` sinh từ nguồn `rustc-defaults`
# (nguồn tên `rustc` không còn), 24.04 vẫn từ nguồn `rustc`.
published_rustc() { # <series>
    lp_get "$LP/ubuntu/+archive/primary?ws.op=getPublishedBinaries&exact_match=true&status=Published&binary_name=rustc&distro_arch_series=$LP/ubuntu/$1/amd64&ws.size=50" |
        jq -r '.entries[].binary_package_version' | sed 's/^[0-9]*://' | sort -V | tail -n1
}
# Nguồn đã publish (mọi pocket) của một gói trong series → version cao nhất.
published_version() { # <source-name> <series>
    lp_get "$LP/ubuntu/+archive/primary?ws.op=getPublishedSources&exact_match=true&status=Published&source_name=$1&distro_series=$LP/ubuntu/$2&ws.size=50" |
        jq -r '.entries[].source_package_version' | sort -V | tail -n1
}

out="[]"
while IFS=$'\t' read -r name version; do
    [[ "$(ver_num "$version")" -ge "$min_series_num" ]] || continue
    default_rust="$(published_rustc "$name")"
    if [[ -n "$default_rust" && "$(rust_num "$default_rust")" -ge "$min_rust_num" ]]; then
        rust=""
    elif [[ -n "$(published_version "rustc-$MIN_RUST" "$name")" ]]; then
        rust="$MIN_RUST"
    else
        echo "::warning::Ubuntu $name ($version): rustc mặc định ${default_rust:-không có} < $MIN_RUST và không có rustc-$MIN_RUST — bỏ qua series này" >&2
        continue
    fi
    echo "Ubuntu $name ($version): rustc mặc định ${default_rust:-?} ⇒ dùng ${rust:-mặc định}" >&2
    out="$(jq -c --arg s "$name" --arg r "$rust" '. + [{series: $s, rust: $r}]' <<<"$out")"
done < <(lp_get "$LP/ubuntu/series" |
    jq -r '.entries[] | select(.active and (.status == "Supported" or .status == "Current Stable Release")) | [.name, .version] | @tsv')

[[ "$(jq length <<<"$out")" -gt 0 ]] || { echo "✗ không tìm được series Ubuntu nào" >&2; exit 1; }
echo "$out"
