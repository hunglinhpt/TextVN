#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# R7: GitHub thiếu máy Mac thì huỷ job đã chờ 15 phút mà chưa được cấp máy ("The job was not acquired by Runner
# of type hosted…"). Mã không sai, chỉ cần chạy lại. Trước đây việc chạy lại nằm trên máy của người làm, máy ngủ là
# main đỏ tới sáng. Kịch bản này chạy trên GitHub (`.github/workflows/ci-rerun.yml`) và chỉ chạy lại khi MỌI job chưa
# xanh đều do hạ tầng: có một job hỏng thật thì để nguyên cho người xem. Hạ tầng gồm hai loại: không được cấp máy, và
# máy đứng ở bước chuẩn bị cho tới hết giờ, chưa chạy dòng nào của dự án (run 51718728319: tải Rust đứng 35 phút).
#
#   scripts/rerun-no-runner.sh              # xét rồi chạy lại
#   scripts/rerun-no-runner.sh --dry-run    # chỉ in quyết định
#   scripts/rerun-no-runner.sh --self-test  # thử luật quyết định, không cần mạng
set -euo pipefail

REPO="${GITHUB_REPOSITORY:-hunglinhpt/TextVN}"
WORKFLOWS="ci-macos.yml ci-shared.yml"
# GitHub cho chạy lại tối đa 50 lần mỗi lượt; chừa phần cho người bấm tay.
MAX_ATTEMPTS=40

# Bước chuẩn bị máy, chưa phải mã của dự án.
SETUP_STEP='^(Set up job|Run (actions/checkout|dtolnay/rust-toolchain|Swatinem/rust-cache)|Install Rust)'

# Vào: mỗi dòng "<kết quả>|<số bước>|<lý do GitHub ghi: no-runner, timeout, other>|<bước đang dở>" của một job.
# Ra: `rerun` (chỉ do hạ tầng) · `real` (có job hỏng thật hoặc bị người huỷ) · `none` (không có gì để chạy lại).
decide() {
  local out=none conclusion steps why stuck
  while IFS='|' read -r conclusion steps why stuck; do
    case "$conclusion" in
      '' | success | skipped | neutral) continue ;;
    esac
    if [ "$steps" = 0 ] && [ "$why" = no-runner ]; then
      out=rerun
    elif [ "$why" = timeout ] && [[ "$stuck" =~ $SETUP_STEP ]]; then
      out=rerun
    else
      echo real
      return
    fi
  done
  echo "$out"
}

self_test() {
  local bad=0
  check() {
    local got
    got="$(printf '%b' "$2" | decide)"
    if [ "$got" = "$3" ]; then echo "ok   $1"; else echo "FAIL $1: muốn $3, được $got"; bad=1; fi
  }
  check "P: một job không có máy, job khác xanh" 'success|12|other|\ncancelled|0|no-runner|\nskipped|0|other|\n' rerun
  check "P: nhiều job cùng không có máy" 'cancelled|0|no-runner|\nfailure|0|no-runner|\n' rerun
  check "P: máy đứng lúc tải Rust tới hết giờ" 'cancelled|0|no-runner|\ncancelled|7|timeout|Install Rust toolchain\n' rerun
  check "N: job hỏng thật đứng sau job thiếu máy" 'cancelled|0|no-runner|\nfailure|7|other|\n' real
  check "N: job hỏng thật đứng trước job thiếu máy" 'failure|7|other|\ncancelled|0|no-runner|\n' real
  check "N: bị huỷ vì có commit mới hơn" 'cancelled|0|other|\n' real
  check "N: hết giờ trong bước của dự án (mã treo)" 'cancelled|8|timeout|replay shared + mac\n' real
  check "N: người bấm huỷ lúc đang tải Rust" 'cancelled|7|other|Install Rust toolchain\n' real
  check "B: hết giờ mà không rõ bước nào" 'cancelled|7|timeout|\n' real
  check "B: mọi job xanh" 'success|3|other|\nneutral|1|other|\n' none
  check "B: chưa có job nào" '' none
  return "$bad"
}

# Lượt MỚI NHẤT của mỗi nhánh, đã xong, chưa xanh. Không xét lượt cũ: PR dùng chung một nhóm chạy, chạy lại lượt cũ sẽ
# huỷ mất lượt mới đang chạy.
candidates() {
  gh api "repos/$REPO/actions/workflows/$1/runs?per_page=60" --jq "
    [.workflow_runs[] | select(.event != \"schedule\")]
    | group_by([.event, .head_branch]) | map(max_by(.run_number))[]
    | select(.status == \"completed\" and (.conclusion == \"failure\" or .conclusion == \"cancelled\"))
    | select(.run_attempt < $MAX_ATTEMPTS and (now - (.created_at | fromdate)) < 86400)
    | \"\(.id) \(.run_attempt)\""
}

job_lines() {
  local id conclusion steps why stuck
  gh api "repos/$REPO/actions/runs/$1/jobs?per_page=100" --paginate \
    --jq '.jobs[] | "\(.id) \(.conclusion) \(.steps | length) \([.steps[] | select(.status == "in_progress" or .conclusion == "cancelled") | .name][0] // "")"' |
    while read -r id conclusion steps stuck; do
      why=other
      case "$conclusion" in
        success | skipped | neutral) ;;
        *)
          why="$(gh api "repos/$REPO/check-runs/$id/annotations" --jq '
            [.[].message] | if any(test("not acquired by Runner")) then "no-runner"
              elif any(test("exceeded the maximum execution time")) then "timeout" else "other" end' < /dev/null)"
          ;;
      esac
      echo "$conclusion|$steps|$why|$stuck"
    done
}

dry=0
case "${1:-}" in
  --self-test)
    self_test
    exit
    ;;
  --dry-run) dry=1 ;;
  '') ;;
  *)
    echo "tham số lạ: $1" >&2
    exit 2
    ;;
esac

for wf in $WORKFLOWS; do
  runs="$(candidates "$wf")"
  [ -n "$runs" ] || { echo "$wf: không có lượt nào cần xét"; continue; }
  while read -r run attempt; do
    lines="$(job_lines "$run")"
    verdict="$(decide <<<"$lines")"
    echo "$wf run $run (lần $attempt): $verdict"
    if [ "$verdict" = rerun ] && [ "$dry" = 0 ]; then
      gh api -X POST "repos/$REPO/actions/runs/$run/rerun-failed-jobs" --silent < /dev/null
      echo "  đã chạy lại các job hỏng vì hạ tầng"
    fi
  done <<<"$runs"
done
