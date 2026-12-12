#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# docker-pull-retry.sh <image> [platform] — E195: kéo image Docker có thử lại.
# Docker Hub/registry thỉnh thoảng trả 502/503/timeout; `docker run` tự kéo image chỉ thử MỘT lần
# rồi thoát 125, làm đỏ cả job E2E (release.yml run 48954028427: ubuntu:22.04 → 502 Bad Gateway).
# Mọi `docker run` trong scripts/ và workflow phải có lệnh này ngay trước (gate `cargo xtask apt-retry`).
# Thử 5 lần, nghỉ 5/10/20/40 s; image đã có sẵn trên máy thì vẫn kéo để lấy bản mới nhất của tag.
set -uo pipefail
image="${1:?thiếu image}"
platform="${2:-}"
args=(pull -q)
[[ -n "$platform" ]] && args+=(--platform "$platform")
delay=5
for n in 1 2 3 4 5; do
    if timeout 600 docker "${args[@]}" "$image" >/dev/null; then
        echo "docker-pull-retry: $image OK (lần $n)"
        exit 0
    fi
    [[ "$n" == 5 ]] && break
    echo "docker-pull-retry: kéo $image lỗi (lần $n), thử lại sau ${delay}s" >&2
    sleep "$delay"
    delay=$((delay * 2))
done
echo "::error::docker-pull-retry: không kéo được $image sau 5 lần (registry lỗi)" >&2
exit 1
