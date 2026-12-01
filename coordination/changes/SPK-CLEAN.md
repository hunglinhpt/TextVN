# SPK-CLEAN — Xoá spike SPK-ARM64X đã hấp thụ (luật spike 5)

## Tiếng Việt

SPK-ARM64X (`spikes/arm64x-forwarder`, 28 KB) đã **đóng ĐẠT 2026-11-27** (run #46029470340) và đã
được hấp thụ vào sản phẩm thật `installer/windows/arm64x` (ARM-W2/ARM-W3, test thật ở ARM-W4).
Theo luật spike 5 ("spike xong ⇒ hấp thụ vào task thật rồi xoá spike"):

- xoá `spikes/arm64x-forwarder/`;
- gỡ 2 job `arm64x-build`/`arm64x-run` khỏi `.github/workflows/spikes.yml` (chỉ còn `runner-probe`),
  cập nhật comment header (YAML parse OK);
- cập nhật `spikes/README.md` (bảng danh mục + phần English): đánh dấu đã hấp thụ & xoá;
- `docs/specs/arm64x-spike.md` GIỮ làm tài liệu lịch sử (có link kết quả run).

Kiểm chứng: `grep -rn arm64x-forwarder .github/ spikes/` = 0 (trừ dòng lịch sử); `spikes.yml`
parse YAML OK; `repo-hygiene`/`ci-*` không tham chiếu spike đã xoá (spikes chỉ chạy dispatch-only).

## English

SPK-ARM64X (`spikes/arm64x-forwarder`, 28 KB) was **closed PASS on 2026-11-27** (run #46029470340)
and absorbed into the shipping product `installer/windows/arm64x` (ARM-W2/ARM-W3, really tested in
ARM-W4). Per spike rule 5 ("once absorbed, delete the spike"):

- deleted `spikes/arm64x-forwarder/`;
- removed the `arm64x-build`/`arm64x-run` jobs from `.github/workflows/spikes.yml` (only
  `runner-probe` remains), header comment updated (YAML parses);
- updated `spikes/README.md` (catalog table + English section): marked absorbed & deleted;
- `docs/specs/arm64x-spike.md` kept as history (links the CI run result).

Verification: `grep -rn arm64x-forwarder .github/ spikes/` = 0 (except the history note); `spikes.yml`
parses; `repo-hygiene`/`ci-*` reference no deleted spike (spikes are dispatch-only).
