# PRED-1 — Chữ mờ chỉ hiện khi đủ tự tin (`precision >= 35%`, KSR không tụt)

- **Agent:** `antigravity-gemini-37c7c6bc`
- **Tóm tắt:**
  - Xếp hạng lại ứng viên tĩnh theo tần suất corpus thật: 12 bậc tần suất OPUS cho `vn_syllables` (`vn_syllable_weight_for_rank`, thay kiểu ngắn-trước/chữ cái phẳng) và xếp theo tần suất (`en_freq_ranked`, `en_words10k_ranked`) trong `core/src/post/restore_en.rs`.
  - Bổ sung hàm điểm tin cậy 0 cấp phát `ghost_confidence_score` (`[0..=1000]`) trong `core/src/post/predict.rs` xét tần suất, chênh lệch trọng số top 1 vs top 2 (`margin`), độ dài tiền tố/phần nối, cụm từ tĩnh/cá nhân, ngữ cảnh EN/VI và phạt từ chối RSI-5 (`RejectionTable::penalty_for` × `REJECTION_PENALTY_STEP = 25`), đồng thời loại hậu tố 1 chữ ASCII vô nghĩa trên từ hoàn chỉnh và cụm câu tĩnh dài.
  - Tạo bộ sinh dữ liệu `cargo xtask gen-predict-confidence` / `check-predict-confidence` (`xtask/src/gen_predict_confidence.rs`) chỉ đọc `corpus/dev/*.txt` (không chạm `corpus/eval/` — `RSI-2`) sinh `core/src/post/predict_confidence_generated.rs` (`PREDICT_MIN_CONFIDENCE = 530`).
  - Nối `MIN_GHOST_PRECISION_PCT = 35.0` vào gate `xtask/src/quality_score.rs` (kèm QA-PNB test) và `check-predict-confidence` vào `xtask/src/preflight.rs`.
  - Giữ nhất quán `LOOP-4` (`peek == Some(g) => Tab == g`) và mở rộng ngoại lệ RSI-4 cho ứng viên bị ẩn do điểm tin cậy dưới ngưỡng trong `core/tests/loop4_no_clone_zero_alloc.rs`, giữ nguyên hành vi bấm Tab chủ động R2-120/R2-149.
  - Bổ sung QA-PNB trong `core/tests/pred_1_confidence.rs`.
- **Số đo `dream-rsi` (`perf/quality/0.2.103.json` → `PRED-1`):**
  - `precision@ghost`: `17.6%` (`480/2721`) → **`36.7%`** (`452/1231`)
  - `rsi_noise`: `2241` → **`779`** (`-65%`)
  - `rsi_saved_keys`: `687` → **`786`** (VI `524` → **`568`**, EN `145` → **`197`**, bench `18` → **`21`**)
  - `rsi_accepts`: `395` → **`403`**
  - `learn_vi`: `403 → 491` → **`598 → 698`**; `learn_en`: `142 → 359` → **`230 → 430`**
  - `rsi_invariant_breaks = 0`, `rsi_diverged = 0`.
