# UI-MERGE (Windows) — gộp "Gõ tắt..." + "Từ điển EN..." thành một nút, một cửa sổ 2 tab (P0-11 §4 phương án A)

## VI
- Hàng nút chính còn 6 nút: **"⌨ Gõ tắt & Từ điển..."** thay cho hai nút cũ; giãn đều toạ độ; `BUTTON_HINTS` 7→6; ID 2022 giải phóng.
- Cửa sổ mới `WORDSTABS` ("TextVN - Gõ tắt & Từ điển", 720×540 theo DPI) với `SysTabControl32` 2 tab: **Gõ tắt** (nội dung `macro_text::format`, radio Tab/Space) và **Từ điển EN** (`english_words`). Chuyển tab giữ nguyên nội dung cả hai; **Lưu ghi cả hai danh sách một lần** qua một `update_config` + một broadcast IPC. Xoá sạch hai editor cũ (macro/wordlist riêng).
- Test: `uimerge_button_row_merged_words_button` (35 control, 6 nút, nhãn mới, hints=6) + test ID không trùng cập nhật; `cargo fmt`/`clippy -D warnings`/test xanh.

## EN
Windows: single "Gõ tắt & Từ điển..." button opens one tabbed window (macros tab + English words tab); Save writes both lists in one config update. Old separate editors removed. Tests + clippy clean.
