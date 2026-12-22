#!/usr/bin/env bash
# Upload một gói nguồn đã ký lên PPA Launchpad, có thử lại (luật PPA-01, E208).
#
# Dùng: ppa-upload.sh <owner/ppa> <tệp _source.changes>
#
# Vì sao: hàng FTP ppa.launchpad.net thỉnh thoảng trả "550 Requested action not
# taken: internal server error" giữa chừng (run 50941141239, hai lần liền ở hai
# series khác nhau). Upload dở bị Launchpad bỏ, nên gửi lại nguyên bộ là an toàn.
# `dput -f` vì lần trước dput đã ghi tệp .upload dù upload hỏng.
#
# Biến môi trường (để kiểm thử): DPUT (mặc định dput), PPA_UPLOAD_TRIES (4),
# PPA_UPLOAD_BACKOFF (giây chờ trước lần 2/3/4, mặc định "30 90 180").
set -euo pipefail

PPA="${1:?dùng: ppa-upload.sh <owner/ppa> <tệp _source.changes>}"
CHANGES="${2:?dùng: ppa-upload.sh <owner/ppa> <tệp _source.changes>}"
DPUT="${DPUT:-dput}"
TRIES="${PPA_UPLOAD_TRIES:-4}"
read -r -a BACKOFF <<<"${PPA_UPLOAD_BACKOFF:-30 90 180}"

[[ -f "$CHANGES" ]] || { echo "✗ PPA-01: không có tệp $CHANGES" >&2; exit 2; }
[[ "$TRIES" =~ ^[1-9][0-9]*$ ]] || { echo "✗ PPA-01: PPA_UPLOAD_TRIES phải là số nguyên ≥ 1 (đang là '$TRIES')" >&2; exit 2; }

for ((i = 1; i <= TRIES; i++)); do
    if "$DPUT" -f "ppa:$PPA" "$CHANGES"; then
        echo "PPA-01: đã upload $(basename "$CHANGES") (lần $i/$TRIES)"
        exit 0
    fi
    if ((i < TRIES)); then
        wait_s="${BACKOFF[i - 1]:-${BACKOFF[-1]:-60}}"
        echo "::warning::PPA-01: upload $(basename "$CHANGES") lỗi (lần $i/$TRIES) — thử lại sau ${wait_s}s"
        sleep "$wait_s"
    fi
done
echo "::error::PPA-01: upload $(basename "$CHANGES") lỗi sau $TRIES lần" >&2
exit 1
