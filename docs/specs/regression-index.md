# Sổ hồi quy — mã lỗi đã sửa ↔ bằng chứng chống tái diễn (REG-1)

> Gate: `cargo xtask regression-index` (preflight + `repo-hygiene`). Mỗi mã trong `project-common-errors.md` (E*),
> `win-test-common-errors.md` (`win/…`), `release-process.md` (R*) và mọi `R2-*` trong `CHANGELOG.md` phải có dòng ở đây với
> ≥ 1 bằng chứng: `test:<tệp>::<hàm>` (xoá/đổi tên test ⇒ đỏ), `file:<corpus>`, `gate:<tệp xtask/script/workflow còn nhắc mã>`,
> `lesson:` (chỉ `win/*` — bài học harness, không phải hành vi sản phẩm), `process:<mô tả>` (mã chỉ-quy-trình),
> hoặc `todo:REG-2` (nợ — số dòng todo không được vượt `todo-max`, REG-2 giảm dần). Nhiều bằng chứng cách nhau ` · `.
> Mã mới: `cargo xtask regression-index --bootstrap --merge` thêm dòng (tự tìm test nhắc mã), rồi sửa tay cho đúng.

<!-- regression-index: todo-max = 0 -->

| Mã | Nguồn | Bằng chứng |
|---|---|---|
| E1 | project-common-errors | `process:môi trường dev Windows — đặt PYTHONUTF8=1/PYTHONIOENCODING=utf-8 trước reuse lint (E59: tool Python đã gỡ khỏi repo)` |
| E10 | project-common-errors | `process:commit message nhiều dòng viết ra tệp rồi git commit -F (không inline backtick trong -m)` |
| E100 | project-common-errors | `test:session/tests/pipeline.rs::e100_toggle_commits_composition_before_switching` · `test:session/tests/e100_toggle_pnb.rs::e100_am_ipc_dat_lai_dung_che_do_hien_tai_la_no_op` |
| E101 | project-common-errors | `test:tray/src/style_merge.rs::e101_so_do_dang_gom_thuoc_tung_svc_va_xoa_hoc_bo_ca_phan_chua_ghi` · `test:tray/src/style_merge.rs::rsi_only_duoc_gom_khong_reload_va_ghi_kem_khi_co_tu_hoc` |
| E102 | project-common-errors | `test:core/tests/loop3_fuzz_audit.rs::e102_cache_khop_uncached_khi_phim_tu_bom_chot_vong_du_doan` · `test:core/tests/loop3_fuzz_audit.rs::e102_cache_khop_uncached_khi_modifier_chot_vong_du_doan` |
| E103 | project-common-errors | `test:session/tests/pipeline.rs::r2_143_long_ctrl_hold_does_not_restore` · `test:session/tests/pipeline.rs::e103_ctrl_tap_locks_word_but_long_hold_does_not` · `gate:scripts/e2e-desktop.sh` |
| E104 | project-common-errors | `test:session/tests/pipeline.rs::e104_tsf_gate_keeps_ctrl_space_and_math_altgr` |
| E105 | project-common-errors | `test:session/tests/assist.rs::e105_undo_rule_shared_and_caps_lock_independent` · `test:adapters/windows-tsf/src/key_event.rs::q3_bang_quyet_dinh_huy_state_hoan_tac` · `test:ffi/src/assist_policy_abi.rs::sf5_abi_undo_rule` |
| E106 | project-common-errors | `test:adapters/windows-tsf/src/drive.rs::e106_idle_default_matches_config_and_ui` · `test:adapters/linux-common/tests/test_compose.c::test_config_sync` |
| E107 | project-common-errors | `test:tools/bench/src/main.rs::e107_luot_hoc_vi_pham_bat_bien_lam_gate_do` · `gate:tools/bench/src/main.rs` |
| E108 | project-common-errors | `test:config/src/lib.rs::e108_per_app_case_insensitive_both_sides_and_lenient_json` · `test:ffi/src/assist_policy_abi.rs::e108_abi_app_disabled` |
| E109 | project-common-errors | `test:board/src/lib.rs::e109_reservations_of_taken_over_or_released_task_stay_dead` · `gate:board/src/lib.rs` |
| E11 | project-common-errors | `test:tray/src/lib.rs::global_toggle_claim_debounces_within_window` · `gate:xtask/src/preflight.rs` · `test:session/tests/toggle_debounce_pnb.rs::e11_duong_lan_dau_va_sau_cua_so_duoc_chot` · `test:session/tests/toggle_debounce_pnb.rs::e11_am_trong_cua_so_bi_chan` · `test:session/tests/toggle_debounce_pnb.rs::e11_bien_cua_so` · `test:session/tests/toggle_debounce_pnb.rs::e11_nhieu_luong_cung_luc_chi_mot_thang` |
| E110 | project-common-errors | `test:board/src/lib.rs::e110_duplicate_board_lines_are_detected` · `gate:board/src/lib.rs` |
| E111 | project-common-errors | `process:baseline perf re-record từ artifact CI có provenance (R2-176) — perf/baseline-aarch64-unknown-linux-gnu.json run 46265093246` |
| E112 | project-common-errors | `test:session/tests/pipeline.rs::e112_idle_check_skips_pending_comma_like_windows` |
| E113 | project-common-errors | `gate:scripts/macos-signing-keychain.sh` · `process:ci-macos packaging-lint chạy --self-test mỗi commit (exit code thật của cả script)` |
| E114 | project-common-errors | `test:config/tests/e114_config_path.rs::e114_xdg_tuyet_doi_thang_home` · `test:config/tests/e114_config_path.rs::e114_cli_dung_mot_nguon` · `test:config/tests/e114_config_path.rs::e114_ban_c_cung_luat` |
| E115 | project-common-errors | `test:adapters/linux-fcitx5/tests/test_surrounding_match.cpp::test_e115_cache_before_key_merges_committed` · `gate:scripts/e2e-desktop.sh` |
| E116 | project-common-errors | `test:session/tests/pipeline.rs::e116_imk_preedit_keeps_sentence_across_word_ends` · `test:ffi/src/lib.rs::e116_imk_pass_keeps_sentence_abi` · `test:adapters/macos-imk/Tests/IMKLibTests/SessionCutoverTests.swift::testSessionMode2AutoFixAndKillSwitch` |
| E117 | project-common-errors | `gate:adapters/linux-wayland-im/Cargo.toml` · `process:ci-shared cargo test --workspace trên ubuntu không cài libxkbcommon-dev (mỗi commit)` |
| E118 | project-common-errors | `test:adapters/linux-common/tests/test_drive.c::test_mode2_autofix_uses_doc_model` · `gate:scripts/e2e-desktop.sh` · `test:session/tests/inline_autofix.rs::sf20_linux_ap_ngay_trong_phim_trigger_mot_lo` · `test:session/tests/inline_autofix.rs::sf20_linux_d12_khong_khop_hoac_khong_do_duoc_thi_khong_sua` |
| E119 | project-common-errors | `test:session/tests/assist_action.rs::sf18_chon_goi_y_chinh_ta_hoc_cap_sua` |
| E12 | project-common-errors | `process:API Swift macOS — CI ci-macos build hai kiến trúc + annotation compiler error` |
| E120 | project-common-errors | `test:adapters/linux-common/tests/test_drive.c::test_mode2_autofix_uses_doc_model` · `test:adapters/linux-common/tests/test_drive.c::test_env_switch` · `gate:adapters/linux-ibus/tests/e2e_ibus.c` · `test:session/tests/inline_autofix.rs::sf20_linux_ap_ngay_trong_phim_trigger_mot_lo` · `test:session/tests/inline_autofix.rs::sf20_linux_d12_khong_khop_hoac_khong_do_duoc_thi_khong_sua` |
| E121 | project-common-errors | `test:xtask/src/check_ci_paths.rs::thieu_thu_muc_bi_bao_theo_tung_su_kien` · `test:xtask/src/check_ci_paths.rs::closure_ffi_that_co_session_va_core` · `gate:xtask/src/check_ci_paths.rs` |
| E122 | project-common-errors | `test:session/tests/pipeline.rs::e122_math_template_emits_caret_left_after_commit` · `gate:adapters/linux-ibus/tests/e2e_ibus.c` · `gate:adapters/linux-fcitx5/tests/e2e_fcitx5.c` · `test:session/tests/e122_caret_left_pnb.rs::e122_am_tat_math_khong_dich_caret` |
| E123 | project-common-errors | `test:board/src/lib.rs::e123_append_khong_bao_gio_ghi_dong_trung` · `gate:board/src/lib.rs` |
| E124 | project-common-errors | `test:session/tests/config_single_source.rs::e124_adapter_khong_dung_session_tach_doi_engine_va_tro_ly` · `test:session/tests/config_single_source.rs::e124_with_config_bat_tro_ly_mode2_nhu_wayland` · `gate:tools/e2e/wayland-im-e2e.sh` |
| E125 | project-common-errors | `test:adapters/linux-common/tests/test_drive.c::test_assist_kill_switch_e125` · `test:session/tests/assist_kill_switch.rs::sf16c_kill_switch_tat_khong_hen_tu_sua_va_bat_lai_nhu_cu` |
| E126 | project-common-errors | `test:adapters/linux-wayland-im/src/tray.rs::wl2_poll_state_ghi_doc_va_hap_thu` · `test:adapters/linux-wayland-im/tests/apply.rs::wl2_bao_cao_tro_ly_va_che_do_den_khay` · `gate:tools/e2e/wayland-im-e2e.sh` |
| E127 | project-common-errors | `gate:.github/workflows/ci-aur.yml` · `gate:.github/workflows/ci-linux.yml` |
| E128 | project-common-errors | `process:job macOS bị huỷ không runner (runner_name rỗng, 0 step) — gh run rerun --failed tới khi xanh, không sửa mã, không tag khi ci-macos chưa xanh (G16)` |
| E129 | project-common-errors | `test:adapters/windows-tsf/tests/sf23b_session_only.rs::e129_now_ms_la_dong_ho_don_dieu_tu_luc_dung_tip` · `test:adapters/windows-tsf/tests/sf23b_session_only.rs::e129_moi_su_kien_session_dung_mot_dong_ho` · `test:adapters/windows-tsf/tests/sf23b_session_only.rs::e129_now_ms_tang_theo_thoi_gian_that_khong_nhay` |
| E13 | project-common-errors | `gate:xtask/src/hygiene.rs` |
| E130 | project-common-errors | `test:adapters/windows-tsf/src/drive.rs::e130_session_drain_ho_so_hoc_cua_engine_trong_session` · `test:adapters/windows-tsf/src/drive.rs::e130_phim_dem_cho_nhip_drain` · `test:adapters/windows-tsf/tests/sf23b_session_only.rs::e130_phim_qua_session_drain_ho_so_hoc_len_khay` · `test:adapters/windows-tsf/src/drive.rs::e130_ma_tran_phim_dem_drain` · `test:adapters/windows-tsf/src/drive.rs::e130_tat_hoc_thi_khong_luu_chu_chi_con_bo_dem_rsi` · `test:adapters/windows-tsf/src/drive.rs::e130_o_mat_khau_khong_hoc_g8` |
| E131 | project-common-errors | `test:adapters/windows-tsf/tests/sf23b_session_only.rs::e131_session_la_may_trang_thai_ctrl_shift_duy_nhat_ke_ca_key_trace` · `test:adapters/windows-tsf/src/drive.rs::e131_chi_key_trace_thay_shift_van_chuyen` · `test:adapters/windows-tsf/src/drive.rs::e131_key_down_trung_tu_hai_sink_va_auto_repeat_khong_nhan_doi` · `test:adapters/windows-tsf/src/drive.rs::e131_am_chord_ctrl_shift_phim_khac_khong_chuyen` · `test:adapters/windows-tsf/src/drive.rs::e131_preserved_ctrl_shift_space_khong_chuyen_lan_hai_khi_nha` · `test:adapters/windows-tsf/src/drive.rs::e131_bien_debounce_phim_chuyen` · `test:adapters/windows-tsf/src/drive.rs::e131_bien_ctrl_tap` |
| E132 | project-common-errors | `gate:adapters/linux-ibus/tests/e2e_ibus.c` |
| E133 | project-common-errors | `test:session/tests/toggle_debounce_pnb.rs::e133_dong_ho_lui_khong_chan_bat_tat` · `test:session/tests/toggle_debounce_pnb.rs::e133_session_ctrl_shift_dong_ho_lui` |
| E134 | project-common-errors | `gate:scripts/clean-target.ps1` |
| E135 | project-common-errors | `process:perf local đỏ cả trên commit đã xanh = trạng thái máy — đối chứng commit xanh, chạy riêng các bước sau perf, CI A/B là gate (không nới ngân sách)` |
| E136 | project-common-errors | `test:ffi/tests/loop5e_abi_alloc.rs::loop5e_c_abi_khong_anh_chup_cap_phat_on_dinh` · `test:ffi/tests/loop5e_degrade.rs::loop5e_tran_bo_dan_khong_thiet_yeu_theo_thu_tu` · `test:ffi/tests/loop5e_degrade.rs::loop5e_am_lenh_thiet_yeu_khong_vua_thi_loi_khong_bo` · `test:ffi/tests/loop5e_degrade.rs::loop5e_bien_arena_va_so_lenh` · `test:session/src/imk.rs::loop5f_plan_ref_matches_owned_plan_everywhere` · `test:session/src/imk.rs::loop5f_plan_never_exceeds_fixed_capacity_and_b11_hits_it` · `test:session/src/imk.rs::loop5f_commit_head_tail_single_insert_and_no_duplicate_marked` |
| E137 | project-common-errors | `test:xtask/src/hygiene.rs::e137_apt_retry_duong_co_retries_qua` · `test:xtask/src/hygiene.rs::e137_apt_retry_am_thieu_retries_bi_bat` · `test:xtask/src/hygiene.rs::e137_apt_retry_bien` · `test:xtask/src/hygiene.rs::e137to_apt_timeout_am_bien` · `gate:xtask/src/hygiene.rs` |
| E138 | project-common-errors | `test:assist/tests/abnormal_1000.rs::e138_time_scale_duong_am_bien` · `test:xtask/src/preflight.rs::e138_preflight_noi_tran_thoi_gian_chi_khi_khong_ci` |
| E139 | project-common-errors | `test:xtask/src/hygiene.rs::e139_bot_branches_duong_hop_le` · `test:xtask/src/hygiene.rs::e139_bot_branches_am_mau_cu_bi_bat` · `test:xtask/src/hygiene.rs::e139_bot_branches_bien` · `gate:xtask/src/hygiene.rs` |
| E14 | project-common-errors | `gate:xtask/src/preflight.rs` |
| E140 | project-common-errors | `process:việc của vibe-e59 phải review-request + chờ duyệt trước khi vào main; không push main khi rm-lock của agent khác còn hạn (G20/G21)` |
| E141 | project-common-errors | `test:board/src/lib.rs::board_bak_duong_khoi_phuc_dong_bi_reset_go_dung_thu_tu` · `test:board/src/lib.rs::board_bak_am_khong_thieu_dong_thi_giu_nguyen_tung_byte` · `test:board/src/lib.rs::board_bak_bien_tep_rong_dau_tep_trung_dong_va_crlf` · `test:board/src/lib.rs::board_bak_io_pnb_append_tu_khoi_phuc_va_ban_sao_la_tap_cha` · `process:không git stash/checkout/reset trong checkout dùng chung D:/AppAI/TextVN — làm việc trong worktree riêng (G27)` |
| E142 | project-common-errors | `test:adapters/windows-tsf/src/drive.rs::sel5b_e142_sel_fixes_va_cap_sua_toi_drain_session` |
| E143 | project-common-errors | `process:tap hunglinhpt/homebrew-tap sync-cask.yml (bef169d3) lấy version cao nhất (sort -V) + không tự hạ version; release-process B7d kiểm raw cask sau sync` |
| E144 | project-common-errors | `gate:scripts/e2e-desktop.sh` |
| E145 | project-common-errors | `gate:xtask/src/hygiene.rs` · `gate:xtask/src/preflight.rs` · `test:xtask/src/hygiene.rs::e145_double_encoded_catch` · `test:xtask/src/hygiene.rs::e145_clean_utf8_and_latin1_pass` |
| E146 | project-common-errors | `process:flake E2E container (portal.IBus spawn fail) — rerun job qua gh api; không chặn merge khi run cùng commit ở event khác xanh` |
| E147 | project-common-errors | `test:session/tests/emoji_inline_click_qa106.rs::duong_click_muc_dau_an_bang_va_chen_dung_glyph_3_os` · `test:session/tests/emoji_inline_click_qa106.rs::duong_go_nhanh_show_cuoi_khop_query_day_du` · `test:session/tests/emoji_inline_click_qa106.rs::am_sau_click_phim_ke_khong_hien_lai_bang` · `test:session/tests/emoji_inline_click_qa106.rs::bien_chi_so_ngoai_bang_khong_doi_gi` · `test:adapters/windows-tsf/src/emoji_inline.rs::qa106_kich_thuoc_theo_danh_sach_moi` · `test:adapters/windows-tsf/src/emoji_inline.rs::qa106_bien_kep_rong_va_cao` |
| E148 | project-common-errors | `test:tray/src/settings_dialog.rs::win_label_nhan_doi_dau_va` · `test:tray/src/settings_dialog.rs::button_row_deu_va_khong_cat_chu` · `test:tray/src/settings_dialog.rs::button_row_bien_tran_va_rong` · `test:tray/src/settings_dialog.rs::bang_dieu_khien_moi_control_trong_khung_khong_chong` · `test:tray/src/settings_dialog.rs::hang_nut_cung_hang_va_co_bieu_tuong` |
| E149 | project-common-errors | `test:tray/src/settings_dialog.rs::wordstabs_control_hien_va_co_font` · `test:tray/src/settings_dialog.rs::wordstabs_hinh_hoc_trong_khung` · `process:G29 — thay đổi UI phải có ảnh --ui-snapshot + cây trợ năng trước khi DUYỆT (docs/10-shared/QUALITY-GATES.md)` |
| E15 | project-common-errors | `process:môi trường dev Windows — rustfmt "All pipe instances are busy" không phải lỗi mã, chạy lại gate` |
| E150 | project-common-errors | `test:tray/src/emoji_popup.rs::qa106_khoa_anh_luoi_chi_doi_khi_noi_dung_doi` · `test:tray/src/emoji_popup.rs::qa106_dong_chu_thich_duoi_luoi_het_be_rong` · `test:tray/src/emoji_popup.rs::qa106_noi_dung_dong_chu_thich` · `test:tray/src/emoji_popup.rs::qa106_parity_mac_linux_khong_con_khung_ben_phai` · `test:tray/src/menu.rs::qa106_menu_chi_mot_muc_emoji_mo_bang_day_du` |
| E151 | project-common-errors | `test:xtask/src/quality_score.rs::e151_ban_phat_hanh_thieu_anh_kpi_bi_bat` · `gate:xtask/src/quality_score.rs` |
| E152 | project-common-errors | `test:board/src/lib.rs::e152_note_chu_vi_tri_la_noi_dung_va_note_rong_bi_tu_choi` |
| E153 | project-common-errors | `test:xtask/src/hygiene.rs::e153_cargo_net_retry_cap_workflow` · `gate:xtask/src/hygiene.rs` · `gate:.github/workflows/ci-macos.yml` |
| E154 | project-common-errors | `test:session/src/emoji.rs::e154_duong_app_tam_khong_tra_caret_dung_caret_gan_nhat` · `test:session/src/emoji.rs::e154_am_khong_co_caret_tin_cay_thi_khong_hien` · `test:core/tests/emoji_shortcode_qa108.rs::qa108_am_khong_con_shortcode_danh_so_hang_loat` · `test:core/tests/emoji_shortcode_qa108.rs::qa108_am_emoticon_dung_nghia` |
| E155 | project-common-errors | `test:xtask/src/preflight.rs::e155_preflight_gioi_han_luong_bien_dich_tren_may_dev` · `gate:xtask/src/preflight.rs` |
| E156 | project-common-errors | `test:core/tests/emoji_search_vi_e156.rs::e156_duong_moi_emoji_tim_duoc_bang_tu_khoa_viet_dau_tien` · `test:core/tests/emoji_search_vi_e156.rs::e156_am_chu_thich_khong_lap_cum_khong_thuc_the_xml` · `test:core/tests/emoji_search_vi_e156.rs::e156_bien_chuoi_tim_kiem_co_tran` |
| E157 | project-common-errors | `test:xtask/src/preflight.rs::e157_preflight_chan_target_dung_chung_giua_worktree` · `gate:xtask/src/preflight.rs` |
| E158 | project-common-errors | `test:adapters/windows-tsf/src/emoji_picker.rs::e158_bang_noi_do_dpi_tai_diem_neo` · `test:tray/src/emoji_popup.rs::e158_bang_emoji_khay_do_dpi_tai_con_tro` |
| E159 | project-common-errors | `test:core/tests/doc_images.rs::e159_tai_lieu_co_anh_va_anh_ton_tai` · `test:core/tests/doc_images.rs::e159_readme_vi_en_cung_bo_anh` · `test:core/tests/doc_images.rs::e159_khong_anh_thua_va_khong_qua_nang` |
| E16 | project-common-errors | `process:Swift optional binding — chặn bởi ci-macos build` |
| E160 | project-common-errors | `test:core/tests/emoji_detail_e160.rs::e160_duong_chu_thich_en_la_ten_chuan` · `test:core/tests/emoji_detail_e160.rs::e160_am_chuoi_giao_dien_khong_co_backtick` · `test:core/tests/emoji_detail_e160.rs::e160_bien_moi_emoji_co_chu_thich_en_doc_duoc` |
| E161 | project-common-errors | `test:core/tests/doc_style_vi.rs::e161_tai_lieu_khong_dung_dai_tu_no` · `test:core/tests/doc_style_vi.rs::e161_bo_bat_dai_tu_am_va_bien` |
| E162 | project-common-errors | `gate:xtask/src/preflight.rs` · `gate:xtask/src/win_tools.rs` |
| E163 | project-common-errors | `test:config/src/doc.rs::audit110_mac_dinh_cong_ty_van_ap_sau_khi_luu` · `test:config/src/doc.rs::audit110_chi_ghi_khoa_doi` · `test:tray/src/svc.rs::audit110_khay_chi_ghi_muc_doi` · `test:ffi/src/lib.rs::audit110_config_write_changes_abi` |
| E164 | project-common-errors | `test:tools/bench/src/main.rs::e164_baseline_nhieu_dong_doc_duoc` |
| E165 | project-common-errors | `test:config/src/doc.rs::reset_keys_lets_company_defaults_apply` · `test:config/src/doc.rs::reset_keys_writes_no_option_keys` · `test:ffi/src/lib.rs::u10_config_reset_keys_abi` · `test:tray/src/svc.rs::u10_reset_removes_option_keys_so_company_defaults_apply` · `test:adapters/macos-app/Tests/TextVNAppTests/TextVNAppTests.swift::testResetToDefaultsRemovesOptionKeysAndKeepsUserData` · `test:adapters/linux-settings/tests/test_settings_model.c::test_reset_defaults` |
| E166 | project-common-errors | `process:cargo clippy --workspace --all-targets chạy trên Linux/macOS trong ci-shared (test + clippy) bắt cfg đặt nhầm chỗ` |
| E167 | project-common-errors | `test:core/tests/emoji_detail_e160.rs::e160_am_chuoi_giao_dien_khong_co_backtick` |
| E168 | project-common-errors | `test:config/tests/e168_ui_hints_match_rules.rs::e168_chu_huong_dan_tu_dien_en_khop_luat` · `test:config/tests/e168_ui_hints_match_rules.rs::e168_tu_dien_en_khong_gioi_han_do_dai_chi_loc_chu_cai_ascii` · `test:config/tests/e168_ui_hints_match_rules.rs::e168_chu_huong_dan_go_tat_co_cach_bung_va_gioi_han_dung` |
| E169 | project-common-errors | `test:tray/src/session_lock.rs::e169_khoa_roi_mo_khoa_chon_lai_textvn` · `test:tray/src/session_lock.rs::e169_khong_ep_textvn_khi_truoc_do_dung_ban_phim_khac` · `test:tray/src/session_lock.rs::e169_chon_lai_dung_ho_so_vi_hoac_en` · `test:tray/src/session_lock.rs::e169_khoa_roi_ngat_ket_noi_chi_hoi_mot_lan` · `test:tray/src/session_lock.rs::e169_tra_loi_muon_sau_mo_khoa_bi_bo` |
| E17 | project-common-errors | `process:máy dev Windows — cargo -j 2 khi rustc thoát 0xc0000409` |
| E170 | project-common-errors | `test:adapters/windows-tsf/src/compose.rs::e170_nhan_dien_o_chromium` · `test:adapters/windows-tsf/src/compose.rs::e170_quyet_dinh_hoan_enter_chromium_pnb` |
| E171 | project-common-errors | `test:config/src/policy.rs::ent_policy_e171_display_defaults_and_known_folder` · `test:config/src/doc.rs::ent_policy_e171_doc_value_with_policy_order` · `test:ffi/src/lib.rs::u7_macro_validate_abi` |
| E172 | project-common-errors | `test:tray/src/ipc_server.rs::e172_stalled_subscriber_does_not_block_shutdown_to_healthy_peer` · `test:tray/src/ipc_server.rs::e172_stop_wakes_create_retry_immediately` · `test:tray/src/ipc_server.rs::e172_connected_client_session_matches_self` |
| E173 | project-common-errors | `test:session/tests/pipeline.rs::e173_emoji_inline_reopen_imk_clear_and_wayland_disable` · `test:adapters/linux-wayland-im/tests/apply.rs::e173_wayland_caret_left_after_commit_and_open_browser` |
| E174 | project-common-errors | `test:ffi/src/emoji_picker_abi.rs::e174_browser_reopen_after_pick_preserves_state_and_allows_second_pick` |
| E175 | project-common-errors | `test:adapters/windows-tsf/src/compose.rs::e175_chromium_enter_mode_pnb` · `test:adapters/windows-tsf/src/replay.rs::e175_replay_lparam_bits` |
| E176 | project-common-errors | `test:adapters/windows-tsf/src/drive.rs::e176_should_feed_surrounding_on_key_pnb` |
| E177 | project-common-errors | `test:adapters/macos-app/Tests/TextVNAppTests/SessionInputRestoreTests.swift::testE177DeferredUnlockRestoresEvenWhenMatchingAtT0` · `test:cli/src/register.rs::e177_activate_lang_match_and_fallback_order` |
| E178 | project-common-errors | `test:ffi/src/session_abi.rs::e178_encode_commands_overflow_keeps_count_zero` · `test:ffi/src/lib.rs::e178_emoji_search_truncates_utf8_at_char_boundary` · `test:ffi/src/lib.rs::e178_persist_style_profile_saves_rsi_keys_without_new_words` · `test:session/tests/pipeline.rs::e178_caret_moved_resets_composition_and_forgets_doc_model` |
| E179 | project-common-errors | `test:cli/src/register.rs::e179_runonce_rejects_cmd_metacharacters_and_keeps_normal_paths` · `file:adapters/linux-settings/src/gtk_compat.h` |
| E18 | project-common-errors | `gate:tools/win/validate-store-package.ps1` · `gate:xtask/src/preflight.rs` |
| E180 | project-common-errors | `gate:.github/workflows/deny-daily.yml` |
| E181 | project-common-errors | `test:xtask/src/hygiene.rs::e181_zypper_dnf_need_timeout` · `gate:scripts/run-distro-container.sh` |
| E182 | project-common-errors | `test:xtask/src/hygiene.rs::e182_ms_repo_am_thieu_go_nguon_bi_bat` · `gate:.github/workflows/ci-linux.yml` |
| E183 | project-common-errors | `test:tray/src/ipc_server.rs::toggle_global_responds_with_authoritative_snapshot` · `test:adapters/linux-wayland-im/src/tray.rs::wl2_poll_state_ghi_doc_va_hap_thu` |
| E184 | project-common-errors | `test:cli/src/register.rs::e184_non_admin_portable_needs_machine_registration` · `test:tray/src/settings_dialog.rs::e184_activation_failure_text_matches_cli_log` · `test:tray/src/lib.rs::e184_activation_fallback_matrix` · `test:tray/src/lib.rs::e184_portable_tsf_copy_path` · `test:tray/src/lib.rs::e184_ctrl_shift_tap_after_typing` · `test:cli/src/register.rs::e184_portable_copy_paths` · `test:adapters/windows-hook/src/lib.rs::e184_e2e_accept_injected_never_reprocesses_own_keys` · `gate:installer/windows/tests/test-nonadmin-register.ps1` · `gate:installer/windows/tests/test-typing.ps1` |
| E185 | project-common-errors | `gate:scripts/test-linux-package.sh` |
| E186 | project-common-errors | `test:session/src/hook_rules.rs::hk01_mouse_messages` · `gate:installer/windows/tests/test-typing.ps1` |
| E187 | project-common-errors | `test:session/src/hook_rules.rs::hk02_positive_replace_guards_selection_before_backspace` · `test:session/src/hook_rules.rs::hk02_negative_no_delete_no_guard` · `test:session/src/hook_rules.rs::hk02_boundary_delete_cap_enter_surrogate_cursor` · `gate:installer/windows/tests/test-typing.ps1` |
| E188 | project-common-errors | `test:session/src/hook_rules.rs::hk03_reinstall_positive_negative_boundary` · `gate:installer/windows/tests/test-typing.ps1` |
| E189 | project-common-errors | `test:session/src/hook_rules.rs::hk04_injection_allowed_matrix` · `gate:installer/windows/tests/test-typing.ps1` |
| E19 | project-common-errors | `process:msstore publish nhận đường dẫn .msix là đối số vị trí — docs/release/msix-submission.md §7` |
| E190 | project-common-errors | `gate:session/src/hook_rules.rs` |
| E191 | project-common-errors | `test:session/src/hook_rules.rs::hk06_dead_key_sequences` · `gate:installer/windows/tests/test-typing.ps1` |
| E192 | project-common-errors | `test:session/src/hook_rules.rs::hk07_unicode_pass_only_for_vietnamese_layout` · `gate:installer/windows/tests/test-typing.ps1` |
| E193 | project-common-errors | `gate:scripts/test-linux-package.sh` · `gate:scripts/test-linux-wrong-package.sh` |
| E194 | project-common-errors | `gate:scripts/test-linux-package.sh` |
| E195 | project-common-errors | `test:xtask/src/hygiene.rs::e195_docker_run_needs_pull_retry` · `gate:scripts/docker-pull-retry.sh` |
| E196 | project-common-errors | `test:config/src/doc.rs::e196_update_file_cas_khong_mat_ban_ghi_chen` · `gate:adapters/linux-ibus/tests/e2e_ibus.c` |
| E197 | project-common-errors | `gate:scripts/test-tv-pkg.sh` · `gate:scripts/run-distro-container.sh` |
| E198 | project-common-errors | `test:config/src/doc.rs::e198_ghi_chen_trong_khe_fsync_khong_bi_de` · `gate:adapters/linux-ibus/tests/e2e_ibus.c` |
| E199 | project-common-errors | `gate:installer/windows/tests/test-dll-swap.ps1` · `gate:installer/windows/tests/test-installer.ps1` |
| E2 | project-common-errors | `process:REUSE — không viết nguyên văn chuỗi nhận dạng SPDX trong chú thích; reuse lint sạch là điều kiện D8` |
| E20 | project-common-errors | `process:biến PowerShell trong chuỗi phải $($env:X) trước ký tự đặc biệt — đã quét toàn bộ .ps1/workflow` |
| E200 | project-common-errors | `test:tray/src/lib.rs::e200_lo_su_kien_nha_khong_nuot_tap_sau` · `test:tray/src/lib.rs::tg01_toggle_khong_cho_luong_ui` · `test:tray/src/lib.rs::tg01_worker_chet_thi_bao_fallback` · `test:tray/src/lib.rs::tg01_giu_thu_tu_va_so_lan_bam` · `test:tray/src/svc.rs::tg02_doi_che_do_truoc_roi_ghi_dia_sau` · `test:tray/src/svc.rs::tg02_ghi_loi_khong_lat_lai_che_do` · `test:tray/src/svc.rs::tg02_ban_cu_khong_de_ban_moi` · `gate:installer/windows/tests/test-typing.ps1` |
| E201 | project-common-errors | `gate:tools/win/e2e-editor.c` · `gate:installer/windows/tests/test-typing.ps1` |
| E202 | project-common-errors | `gate:scripts/e2e-desktop.sh` |
| E203 | project-common-errors | `gate:.github/workflows/distro-publish.yml` |
| E204 | project-common-errors | `gate:scripts/e2e-desktop.sh` |
| E205 | project-common-errors | `gate:.github/workflows/distro-install-check.yml` |
| E206 | project-common-errors | `test:config/src/doc.rs::e206_ghi_chen_sau_buoc_so_khong_bi_de` · `test:config/src/doc.rs::e206_dua_that_hai_luong_khong_mat_ban_ghi` · `gate:adapters/linux-ibus/tests/e2e_ibus.c` |
| E207 | project-common-errors | `gate:scripts/test-linux-package.sh` |
| E208 | project-common-errors | `gate:scripts/test-linux-package.sh` |
| E209 | project-common-errors | `test:session/tests/hook_assist_pnb.rs::e209_p_mac_dinh_dung_go_1_giay_cau_loi_co_bang_va_sua_dung` · `test:session/tests/hook_assist_pnb.rs::e209_n_cau_da_doi_thi_khong_sua` · `gate:installer/windows/tests/test-typing.ps1` |
| E21 | project-common-errors | `gate:.github/workflows/store-publish.yml` |
| E210 | project-common-errors | `test:tray/src/emoji_popup.rs::e210_lan_ve_khong_dung_emoji` · `test:tray/src/emoji_popup.rs::e210_dung_san_trang_dau_moi_nhom` · `test:adapters/windows-tsf/src/emoji_picker.rs::e210_dung_san_trang_dau_moi_nhom` · `test:adapters/windows-ui/src/tiles.rs::e210_b_tran_dung_luong_khong_dung_di_dung_lai` · `test:session/tests/emoji_wheel_pnb.rs::e210_n_nac_nho_khong_nhay_hai_hang_moi_tin` |
| E211 | project-common-errors | `test:tray/tests/ui_snapshot_exit.rs::e211_mo_bang_emoji_roi_thoat_khong_sap` |
| E212 | project-common-errors | `test:session/tests/e212_panel_composing_pnb.rs::e212_duong_dung_ngay_sau_chu_cuoi_bang_van_hien` · `test:session/tests/e212_panel_composing_pnb.rs::e212_am_cau_sach_hoac_qua_ngan_khong_hien` · `test:session/tests/e212_panel_composing_pnb.rs::e212_bien_tu_dang_go_do_khong_bi_bao_loi` · `test:session/tests/e212_panel_composing_pnb.rs::e212_chon_muc_va_sua_tat_ca_khi_dang_soan_chot_tu_roi_sua` · `gate:installer/windows/tests/test-typing.ps1` |
| E213 | project-common-errors | `test:session/tests/e212_panel_composing_pnb.rs::e213_sua_tat_ca_khi_da_chot_ap_ngay` · `gate:installer/windows/tests/test-typing.ps1` |
| E214 | project-common-errors | `test:session/tests/e212_panel_composing_pnb.rs::e214_phim_tro_giu_bang_song_phim_dieu_huong_dong` · `test:adapters/windows-tsf/src/overlay.rs::e214_foreground_thoang_qua_khong_dong_bang` · `gate:installer/windows/tests/test-typing.ps1` |
| E215 | project-common-errors | `test:adapters/windows-tsf/src/overlay.rs::e215_rect_cao_bang_ca_o_bang_van_trong_man_hinh` |
| E216 | project-common-errors | `test:session/tests/e212_panel_composing_pnb.rs::e216_goi_lai_bang_bang_phim` · `gate:installer/windows/tests/test-typing.ps1` |
| E217 | project-common-errors | `test:adapters/windows-tsf/src/cuas.rs::e217_duoi_chu_truoc_caret` · `gate:installer/windows/tests/test-typing.ps1` |
| E218 | project-common-errors | `gate:installer/windows/tests/test-typing.ps1` |
| E219 | project-common-errors | `test:adapters/windows-tsf/src/drive.rs::e219_enter_sau_chu_dang_soan_phai_toi_app` · `test:adapters/windows-tsf/src/replay.rs::e219_phim_go_tiep_xep_sau_enter` · `gate:installer/windows/tests/test-typing.ps1` |
| E22 | project-common-errors | `gate:.github/workflows/store-publish.yml` |
| E220 | project-common-errors | `test:session/src/hook_rules.rs::e220_danh_sach_goi_y_noi_khong_phai_doi_o` · `gate:installer/windows/tests/test-typing.ps1` |
| E221 | project-common-errors | `gate:installer/windows/tests/test-typing.ps1` |
| E222 | project-common-errors | `test:session/tests/e222_reload_keeps_sentence_pnb.rs::e222_nap_lai_giua_cau_bang_tro_ly_van_hien` · `test:session/tests/e222_reload_keeps_sentence_pnb.rs::e222_nap_lai_sau_enter_chu_dau_dong_van_viet_hoa` · `test:session/tests/e222_reload_keeps_sentence_pnb.rs::e222_am_nap_lai_khong_tao_loi_hay_chu_hoa_moi` · `gate:installer/windows/tests/test-typing.ps1` |
| E223 | project-common-errors | `test:adapters/windows-ui/src/warm.rs::e223_nap_cham_khong_giu_luong_goi` · `test:adapters/windows-ui/src/warm.rs::e223_nap_hong_van_bao_xong` · `gate:installer/windows/tests/test-typing.ps1` |
| E224 | project-common-errors | `gate:scripts/test-tv-pkg.sh` · `gate:scripts/run-distro-container.sh` |
| E225 | project-common-errors | `test:tray/src/lib.rs::e225_needs_user_registration_pnb` · `gate:installer/windows/tests/test-installer.ps1` |
| E226 | project-common-errors | `test:adapters/windows-ui/src/sys.rs::e226_bang_noi_bi_thu_nho_tu_tro_lai_pnb` |
| E227 | project-common-errors | `test:adapters/macos-imk/Tests/IMKLibTests/SessionCutoverTests.swift::testClickElsewhereForgetsOldSentence` · `test:ffi/src/session_abi.rs::e227_context_check_qua_c_abi` · `test:session/src/reset.rs::e227_con_tro_quay_ve_o_vua_enter_pnb` · `gate:installer/windows/tests/test-typing.ps1` |
| E228 | project-common-errors | `gate:.github/workflows/deny-daily.yml` |
| E229 | project-common-errors | `test:adapters/windows-ui/src/sys.rs::e229_dem_cu_bam_chuot_giua_hai_nhip_pnb` · `test:session/tests/emoji_inline_pnb.rs::e229_bang_mat_khoi_man_hinh_thi_enter_toi_ung_dung` · `gate:installer/windows/tests/test-typing.ps1` |
| E23 | project-common-errors | `test:adapters/macos-imk/Tests/IMKLibTests/SessionCutoverTests.swift::testCtrlSpaceFixThroughSession` · `test:adapters/macos-imk/Tests/IMKLibTests/SessionCutoverTests.swift::testSessionMode2AutoFixAndKillSwitch` · `test:session/tests/inline_autofix.rs::sf20_linux_d12_khong_khop_hoac_khong_do_duoc_thi_khong_sua` |
| E230 | project-common-errors | `test:config/src/doc.rs::e230_tep_dang_bi_khoa_thi_khong_ghi_de` · `test:config/src/doc.rs::e230_doc_lai_khi_bi_giu_choc_lat_pnb` · `test:tray/src/svc.rs::e230_khay_khoi_dong_khi_tep_dang_bi_giu` |
| E231 | project-common-errors | `test:adapters/windows-tsf/src/click_away.rs::e231_vi_tri_con_tro_sau_khi_tra_tu_ve_cho_cu_pnb` · `test:adapters/windows-tsf/src/click_away.rs::e231_chi_o_edit_that_pnb` · `gate:installer/windows/tests/test-typing.ps1` |
| E232 | project-common-errors | `test:adapters/windows-tsf/src/replay.rs::e232_giu_phim_toi_khi_o_chat_on_dinh_pnb` · `gate:installer/windows/tests/test-typing.ps1` |
| E233 | project-common-errors | `test:session/tests/e233_focus_back_pnb.rs::e233_con_tro_ve_ngay_sau_enter` · `gate:scripts/e2e-desktop.sh` |
| E234 | project-common-errors | `test:adapters/windows-tsf/src/compose.rs::e234_enter_den_muon_trong_firefox_pnb` · `test:adapters/windows-tsf/src/replay.rs::e234_dau_phim_cua_bo_go_pnb` · `gate:installer/windows/tests/test-typing.ps1` |
| E235 | project-common-errors | `test:session/src/hook_rules.rs::e235_o_edit_tu_noi_co_phai_mat_khau_pnb` · `test:session/src/hook_rules.rs::e235_bao_focus_lai_dung_o_dang_go_pnb` · `test:adapters/windows-hook/src/lib.rs::e235_hai_ket_qua_do_o_pnb` · `gate:installer/windows/tests/test-typing.ps1` |
| E236 | project-common-errors | `gate:installer/windows/tests/test-typing.ps1` |
| E237 | project-common-errors | `test:core/tests/readme_download_links.rs::e237_docs_do_not_advertise_unwired_math_keys` · `test:core/tests/math_guide_examples.rs::math_guide_examples_match_engine` · `test:core/tests/readme_download_links.rs::readme_download_links_point_to_one_released_version` |
| E238 | project-common-errors | `test:adapters/linux-common/tests/test_drive.c::test_late_reset_e238` · `test:session/src/doc.rs::e238_ung_dung_con_cham_pnb` · `test:session/tests/e238_late_reset_pnb.rs::e238_reset_muon_cua_dau_cach_khong_lam_mat_chu` · `file:adapters/linux-common/tests/test_drive.c` · `file:adapters/linux-ibus/tests/e2e_ibus.c` · `gate:scripts/e2e-desktop.sh` |
| E239 | project-common-errors | `gate:installer/windows/tests/test-typing.ps1` |
| E24 | project-common-errors | `file:adapters/linux-fcitx5/tests/test_delete_surrounding.cpp` |
| E240 | project-common-errors | `gate:installer/windows/tests/test-typing.ps1` |
| E241 | project-common-errors | `test:adapters/windows-tsf/src/compose.rs::e241_lop_cua_so_qt_pnb` · `test:adapters/windows-tsf/src/replay.rs::e241_phim_sau_enter_trong_qt_cho_luot_sau_pnb` · `gate:installer/windows/tests/test-typing.ps1` |
| E242 | project-common-errors | `gate:scripts/test-linux-replace-old.sh` · `gate:.github/workflows/ci-linux.yml` · `gate:.github/workflows/distro-publish.yml` |
| E243 | project-common-errors | `gate:scripts/test-macos-replace-old.sh` · `gate:.github/workflows/ci-macos.yml` |
| E244 | project-common-errors | `test:tray/src/store.rs::upg04_uninstall_string_chi_nhan_bo_go_setup` · `gate:installer/windows/tests/test-installer.ps1` · `gate:installer/windows/tests/test-msix-sideload.ps1` |
| E245 | project-common-errors | `gate:tools/win/simulate-store-validation.ps1` |
| E246 | project-common-errors | `file:adapters/linux-common/tests/test_key_gate.c` · `file:adapters/linux-fcitx5/tests/e2e_fcitx5.c` · `gate:scripts/e2e-desktop.sh` |
| E247 | project-common-errors | `test:core/tests/doc_images.rs::e247_nut_tai_cung_co` · `test:core/tests/doc_style_vi.rs::e247_gach_dau_dong_viet_hoa_dau_cau` · `test:core/tests/doc_style_vi.rs::e247_bo_bat_gach_dau_dong_am_va_bien` |
| E248 | project-common-errors | `test:session/src/hook_rules.rs::e248_o_soan_ma_scintilla_khong_phai_o_mat_khau_pnb` |
| E249 | project-common-errors | `test:session/tests/fake_app_pnb.rs::e249_nap_lai_cau_hinh_o_moi_vi_tri_khong_doi_chu` · `test:session/tests/fake_app_pnb.rs::e249_cau_hinh_moi_co_hieu_luc_tu_tu_ke_tiep` · `test:session/tests/fake_app_pnb.rs::e249_nap_lai_o_moi_phim_ke_ca_xoa_lui` |
| E254 | project-common-errors | `test:adapters/windows-tsf/src/edit_session.rs::e254_config_reload_retry_when_ipc_zero_and_backoff_pnb` · `test:adapters/windows-tsf/src/replay.rs::e254_queued_shift_enter_and_shifted_key_keep_shift_pnb` · `test:adapters/windows-tsf/src/replay.rs::e254_queue_ordering_qt_shift_enter_and_modal_ctrl_restore_pnb` · `test:adapters/windows-hook/src/assist_ui.rs::e254_pending_wake_cancels_pending_without_idle_wakeups_pnb` |
| E255 | project-common-errors | `test:adapters/windows-tsf/tests/e255_wndproc_catch_unwind.rs::e255_all_win32_callbacks_guarded_by_catch_unwind_and_try_borrow_pnb` |
| E253 | project-common-errors | `file:adapters/linux-common/tests/test_key_gate.c` · `file:adapters/linux-ibus/tests/e2e_ibus.c` · `file:adapters/linux-fcitx5/tests/e2e_fcitx5.c` |
| E258 | project-common-errors | `test:adapters/windows-tsf/src/selection_check.rs::e258_transcode_strategy_and_mojibake_pnb` · `test:adapters/windows-tsf/src/selection_check.rs::e258_preserved_key_repeat_does_not_invalidate_in_flight_pnb` · `test:adapters/windows-tsf/src/key_event.rs::e258_ctrl_shift_f9_disarms_toggle_state_pnb` · `test:adapters/windows-tsf/src/cuas.rs::e258_direct_selection_wm_char_and_invalidation_pnb` · `gate:installer/windows/tests/test-typing.ps1` |
| E263 | project-common-errors | `test:session/src/lib.rs::e263_observe_non_modifier_key_down_disarms_toggle_without_touching_engine_pnb` · `test:adapters/windows-tsf/src/key_event.rs::e263_ktrace_non_modifier_disarms_toggle_pnb` · `gate:installer/windows/tests/test-typing.ps1` |
| E264 | project-common-errors | `file:adapters/linux-common/tests/test_key_gate.c` · `gate:scripts/e2e-desktop.sh` |
| E265 | project-common-errors | `test:adapters/windows-tsf/src/replay.rs::e265_unseen_first_key_after_enter_tracked_when_blurred_pnb` · `gate:installer/windows/tests/test-typing.ps1` |
| E266 | project-common-errors | `test:xtask/src/hygiene.rs::e266_nul_scanner_pnb` · `test:xtask/src/hygiene.rs::e266_repo_text_files_have_no_raw_nul_bytes` · `gate:xtask/src/hygiene.rs` |
| E267 | project-common-errors | `test:ffi/tests/e267_ffi_catch_unwind.rs::e267_all_ffi_extern_c_functions_guarded_by_catch_unwind_pnb` · `test:adapters/windows-hook/tests/e267_hook_catch_unwind.rs::e267_all_hook_win32_callbacks_guarded_and_no_panicking_refcell_borrow_pnb` · `test:adapters/windows-tsf/tests/e255_wndproc_catch_unwind.rs::e255_all_win32_callbacks_guarded_by_catch_unwind_and_try_borrow_pnb` |
| E268 | project-common-errors | `test:adapters/windows-tsf/src/trace.rs::e268_handed_over_scope_accounts_nested_slow_scopes_without_double_counting_pnb` |
| E269 | project-common-errors | `test:adapters/windows-tsf/tests/e255_wndproc_catch_unwind.rs::e269_com_exports_use_private_def_without_pub_no_mangle` · `test:adapters/windows-tsf/tests/e255_wndproc_catch_unwind.rs::e269_built_tsf_dll_exports_callable_com_entrypoints` · `file:adapters/windows-tsf/exports.def` |
| E270 | project-common-errors | `test:xtask/src/check_version_sync.rs::e270_arch_aur_homebrew_and_cargo_lock_checks_pnb` · `gate:xtask/src/check_version_sync.rs` |
| E271 | project-common-errors | `test:xtask/src/check_ci_paths.rs::e271_windows_and_linux_ignore_homebrew_and_arch_on_push` · `gate:.github/workflows/ci-windows.yml` · `gate:.github/workflows/ci-linux.yml` · `gate:.github/workflows/ci-macos.yml` |
| E272 | project-common-errors | `gate:scripts/clean-target.ps1` |
| E273 | project-common-errors | `test:adapters/linux-wayland-im/src/done.rs::e273_purpose_password_after_activate_switches_session_to_secure_and_purges_surrounding` · `test:adapters/linux-wayland-im/src/done.rs::e273_purpose_password_back_to_normal_restores_vietnamese_and_same_purpose_keeps_preedit` |
| E25 | project-common-errors | `file:adapters/linux-fcitx5/tests/test_surrounding_match.cpp` |
| E250 | project-common-errors | `test:core/tests/e250_vn_syllables_live.rs::e250_moi_am_tiet_tieng_viet_hien_nhu_cu_o_tung_phim` · `test:core/tests/e250_vn_syllables_live.rs::e250_tieng_anh_khong_the_la_tieng_viet_hien_nguyen_van` · `test:session/tests/fake_app_pnb.rs::e250_tieng_anh_hien_dung_ngay_luc_go` · `test:session/tests/fake_app_pnb.rs::e250_xoa_lui_roi_go_lai_van_dung` · `test:session/tests/fake_app_pnb.rs::e250_tieng_viet_khong_bi_dong_toi` · `test:session/tests/fake_app_pnb.rs::e250_am_tiet_khong_co_that_tra_ve_tieng_anh` |
| E251 | project-common-errors | `test:adapters/windows-tsf/src/ghost.rs::e251_go_lien_tuc_khong_chop_ngung_tay_moi_hien_pnb` |
| E252 | project-common-errors | `test:core/tests/doc_style_vi.rs::e252_tu_ky_thuat_duoc_giai_thich_lan_dau` · `test:core/tests/doc_style_vi.rs::e252_bo_bat_tu_ky_thuat_am_va_bien` |
| E256 | project-common-errors | `gate:.github/workflows/store-publish.yml` |
| E259 | project-common-errors | `gate:scripts/test-clean-target.ps1` |
| E260 | project-common-errors | `test:adapters/windows-tsf/src/compose.rs::e260_chu_tho_phai_khop_nguyen_dong_pnb` · `gate:installer/windows/tests/test-typing.ps1` |
| E261 | project-common-errors | `gate:installer/windows/tests/test-typing.ps1` |
| E257 | project-common-errors | `test:adapters/windows-tsf/src/edit_session.rs::e257_delete_before_strategy_covers_tsf_cuas_and_chromium_pnb` · `test:adapters/windows-tsf/src/edit_session.rs::e257_money_shorthand_default_config_tab_plan_pnb` · `test:adapters/windows-tsf/src/cuas.rs::e257_run_direct_two_phase_chromium_peek_and_cancel_pnb` · `gate:installer/windows/tests/test-typing.ps1` |
| E262 | project-common-errors | `test:cli/src/register.rs::e262_vi_profile_substitute_layout_us_pnb` · `test:cli/src/register.rs::e262_stale_vn_keyboard_cleanup_pnb` · `gate:installer/windows/tests/test-installer.ps1` · `gate:installer/windows/tests/test-typing.ps1` |
| E26 | project-common-errors | `test:adapters/windows-tsf/src/assist.rs::a2_lap_tu_xoa_dung_lan_lap` · `test:session/tests/plan_fix_pnb.rs::e26_nhieu_loi_objective_sua_het_mot_lan` |
| E27 | project-common-errors | `gate:tools/win/e2e-assist-p6.ps1` |
| E28 | project-common-errors | `test:core/src/method/viqr.rs::freeze_marker_lap` |
| E29 | project-common-errors | `test:adapters/windows-tsf/src/assist.rs::a2_double_space_va_space_after_punct_sua_dung` · `test:ffi/src/lib.rs::plan_issues_from_raw_double_space_va_space_after_punct` · `test:ffi/src/lib.rs::e29_am_plan_issues_bo_raw_hong_khong_panic` · `test:ffi/src/lib.rs::e29_am_double_space_auto_fixable_moi_vao_plan` · `test:ffi/src/lib.rs::e29_am_end_bang_len_hop_le_con_end_len1_bi_bo` |
| E3 | project-common-errors | `process:lỗi cú pháp Rust — chặn bởi preflight fmt/clippy/test trước commit` |
| E30 | project-common-errors | `test:adapters/windows-tsf/src/edit_session.rs::e30_recheck_van_sua_tiep_khi_buffer_da_doi` |
| E31 | project-common-errors | `gate:.gitattributes` |
| E32 | project-common-errors | `gate:xtask/src/preflight.rs` |
| E33 | project-common-errors | `process:script vá có gạch chéo ghi bằng Write rồi chạy; trong script dùng chr(92)/chuỗi raw` · `gate:xtask/src/hygiene.rs` · `test:xtask/src/hygiene.rs::e33_c_literal_cut_by_real_newline_is_caught` |
| E34 | project-common-errors | `test:assist/tests/abnormal.rs::v41_collocation_batch2_bat_dung` · `test:assist/tests/abnormal.rs::v41_nghia_song_khong_bao` · `test:assist/tests/abnormal.rs::v41b3_collocation_bat_dung_va_e34` |
| E35 | project-common-errors | `gate:.gitattributes` |
| E36 | project-common-errors | `process:C -Werror (unused variable) — CI ci-linux/ci-deb/ci-aur build C với -Werror chặn` |
| E37 | project-common-errors | `gate:xtask/src/preflight.rs` |
| E38 | project-common-errors | `test:session/tests/assist.rs::r2_154_idle_arms_on_every_text_or_delete_key_when_vi_on` · `test:ffi/src/assist_policy_abi.rs::sf5_abi_idle_arms` · `test:session/tests/e38_idle_ms_pnb.rs::e38_duong_va_bien_idle_ms_toi_timer_dung_gia_tri` · `test:session/tests/e38_idle_ms_pnb.rs::e38_am_phim_khong_go_chu_va_o_mat_khau_khong_hen_timer` |
| E39 | project-common-errors | `process:script vá nhiều tệp phải all-or-nothing/idempotent; version-sync + AppStream gate kiểm bản trùng` |
| E4 | project-common-errors | `process:API windows 0.61 (BOOL ở windows::core) — chặn bởi preflight clippy/check-linux` |
| E40 | project-common-errors | `test:core/tests/readme_numbers.rs::quality_doc_corpora_numbers_match_data_files` |
| E41 | project-common-errors | `test:tray/src/settings_dialog.rs::button_row_has_icons_hints_and_no_tsf_button` |
| E42 | project-common-errors | `test:assist/tests/syllable_spelling.rs::injected_tone_errors_are_caught` · `test:assist/tests/syllable_spelling.rs::clean_corpus_fpr_at_most_half_percent` |
| E43 | project-common-errors | `test:tray/src/settings_dialog.rs::labels_match_linux_settings_panel` · `test:core/tests/learning_curve.rs::tu_rieng_duoc_hoc_roi_tab_hoan_tat_va_tiet_kiem_tang` · `test:core/tests/learning_curve.rs::tat_tu_hoc_thi_khong_ghi_tu_nao` |
| E44 | project-common-errors | `gate:xtask/src/assist_tools.rs` |
| E45 | project-common-errors | `test:adapters/windows-tsf/tests/non_text_focus_gate.rs::handle_key_gates_non_text_focus_before_requesting_an_edit_session` · `test:adapters/windows-tsf/src/compose.rs::non_text_window_classes_are_recognised` |
| E46 | project-common-errors | `test:adapters/windows-tsf/src/compose.rs::hook_owned_yield_covers_whole_appdb_and_is_terminal` |
| E47 | project-common-errors | `test:core/tests/dual_mode_matrix.rs::suite_a_matrix_policy_and_case_preservation` · `test:core/tests/dual_mode_matrix.rs::suite_b2_backspace_after_transform_wysiwyg` · `test:core/tests/dual_mode_matrix.rs::suite_b3_e47_regression_pinned` |
| E48 | project-common-errors | `test:adapters/windows-hook/src/lib.rs::e48_classify_origin_and_keyboard_state_truth_table` · `test:adapters/windows-hook/tests/ime_conflict_1000.rs::e48_hook_origin_guard_prevents_textvn_duplication` · `test:adapters/windows-hook/tests/ime_conflict_1000.rs::e48_dual_mode_rapid_origin_matrix_140` |
| E49 | project-common-errors | `test:adapters/windows-tsf/src/compose.rs::e49_window_class_and_context_yield_matrix` · `test:adapters/windows-tsf/src/compose.rs::e49_tsf_focus_terminal_state_machine_528` · `test:adapters/windows-tsf/tests/non_text_focus_gate.rs::hook_owned_and_taskbar_root_are_gated_before_the_edit_session` |
| E5 | project-common-errors | `process:API windows 0.61 (trait Interface) — chặn bởi preflight clippy` |
| E50 | project-common-errors | `test:core/tests/dual_mode_matrix.rs::suite_d_undo_tone_and_double_key_golden` · `test:core/tests/dual_mode_rapid.rs::e50_undo_repetition_and_texxtvn_matrix` · `test:core/tests/dual_mode_rapid.rs::e50_identifier_boundary_never_re_restores` |
| E51 | project-common-errors | `process:bump version ⇒ cargo update --workspace và commit Cargo.lock cùng commit bump — ci-aur makepkg --locked chặn` |
| E52 | project-common-errors | `gate:xtask/src/preflight.rs` |
| E53 | project-common-errors | `process:đổi struct FFI ⇒ cargo check --manifest-path fuzz/Cargo.toml; ci-shared fuzz job chặn` |
| E54 | project-common-errors | `gate:.github/workflows/repo-hygiene.yml` |
| E55 | project-common-errors | `test:core/tests/p11_math_toggle.rs::math_default_off_normal_typing_unchanged` · `test:core/tests/e55_math_keys_typed_pnb.rs::e55_duong_va_am_math_tat_hay_bat_deu_dem_mot_lan` · `test:core/tests/e55_math_keys_typed_pnb.rs::e55_am_khong_dem_key_up_phim_bom_chord_dieu_huong_khi_math_bat` · `test:core/tests/e55_math_keys_typed_pnb.rs::e55_bien_leader_bi_nuot_van_la_mot_phim_that` |
| E56 | project-common-errors | `test:math/tests/engine_boundary_fca.rs::boundary_expands_vn_alias_can` · `test:core/tests/p11_math_toggle.rs::math_default_off_normal_typing_unchanged` |
| E57 | project-common-errors | `test:core/tests/e57_math_sync.rs::e57a_backspace_syncs_math_word` · `test:math/tests/e57_word_sync_fca.rs::backspace_pops_word_buf` |
| E58 | project-common-errors | `test:math/src/lexicon.rs::elements_symbols_resolve_as_alias` · `test:math/src/templates.rs::hpt_and_cases` |
| E59 | project-common-errors | `test:xtask/src/en_office.rs::body_matches_committed_tsv` · `gate:.github/workflows/ci-linux.yml` · `gate:.github/workflows/ci-macos.yml` |
| E6 | project-common-errors | `process:API windows 0.61 (Ref<T> trả Result) — chặn bởi preflight clippy` |
| E60 | project-common-errors | `test:core/tests/e50_unikey_restore.rs::e50_unikey_task_space_no_restore` · `test:core/tests/e50_unikey_restore.rs::e60_sir_and_r_undo_matrix` · `test:core/tests/e50_unikey_restore.rs::e60_s_and_f_undo_matrix` |
| E61 | project-common-errors | `test:core/src/post/restore_en.rs::e61_extra_and_tech_tables_strictly_sorted` · `test:core/tests/dual_mode_matrix.rs::suite_d_undo_tone_and_double_key_golden` · `test:core/tests/e50_unikey_restore.rs::e61_tone_strip_z_and_vni_0_matrix` |
| E62 | project-common-errors | `test:adapters/windows-hook/tests/ime_conflict_1000.rs::e62_hook_math_consumed_and_cursor_left` · `test:adapters/windows-tsf/src/compose.rs::e62_math_consumed_pass_altgr_and_enter_replace` |
| E63 | project-common-errors | `test:core/tests/e63_expert_personas_audit.rs::view1_math_researcher_latex_paper_and_delimiters` · `test:core/tests/e63_expert_personas_audit.rs::view3_scientific_dev_terms_continuations_and_unikey_habits` |
| E64 | project-common-errors | `gate:scripts/test-linux-package.sh` |
| E65 | project-common-errors | `test:cli/src/register.rs::e65_layout_install_accepts_en_or_vi_only` · `test:tray/src/settings_dialog.rs::button_row_has_icons_hints_and_no_tsf_button` · `test:tray/src/settings_dialog.rs::register_log_tail_reads_last_lines` |
| E66 | project-common-errors | `test:cli/src/register.rs::e66_portable_writes_hkcu_ctf_fallback_even_with_stale_hklm` · `gate:xtask/src/win_tools.rs` |
| E67 | project-common-errors | `test:xtask/src/linux_tools.rs::e67_check_elf_abi_accepts_glibc_228_and_blocks_newer_or_execstack` · `gate:.github/workflows/ci-linux.yml` · `gate:scripts/build-linux-el8.sh` |
| E68 | project-common-errors | `gate:.github/workflows/ci-linux.yml` · `gate:scripts/build-linux-compat.sh` |
| E69 | project-common-errors | `test:cli/src/doctor.rs::redact_paths_replaces_username` · `test:cli/src/doctor.rs::e69_linux_im_env_mismatch_detection` · `test:cli/src/doctor.rs::e69_fcitx5_profile_conflicts_detection` · `gate:scripts/test-linux-package.sh` |
| E7 | project-common-errors | `process:API windows 0.61 (hằng TF_MOD_* là u32) — chặn bởi preflight clippy` |
| E70 | project-common-errors | `test:cli/src/doctor.rs::e70_detect_other_vi_tips_from_user_profile_values` · `test:cli/src/doctor.rs::e70_detect_apple_vi_input_sources` · `test:cli/src/doctor.rs::e70_classify_distribution_all_os` · `gate:.github/workflows/ci-linux.yml` · `gate:scripts/test-linux-smoke.sh` |
| E71 | project-common-errors | `gate:.github/workflows/ci-linux.yml` |
| E72 | project-common-errors | `test:tray/src/settings_dialog.rs::help_window_links_match_every_platform` · `test:tray/src/settings_dialog.rs::button_row_has_icons_hints_and_no_tsf_button` |
| E73 | project-common-errors | `file:adapters/linux-common/tests/test_edit_batch.c` |
| E74 | project-common-errors | `file:adapters/linux-ibus/tests/e2e_ibus.c` · `file:adapters/linux-fcitx5/tests/e2e_fcitx5.c` |
| E75 | project-common-errors | `test:core/src/post/suggest_vn.rs::du_lieu_toan_bo_am_tiet_hop_le` · `test:core/src/validate.rs::oo_nucleus_needs_ng_or_c` · `test:core/tests/e75_oo_coda_pnb.rs::e75_am_phu_am_cuoi_khac_tra_phim_goc` |
| E76 | project-common-errors | `test:cli/src/doctor.rs::export_diagnostics_zip_creates_zip_file_without_user_text` · `test:cli/src/doctor.rs::e70_export_contains_panic_tail_and_build_identity` |
| E77 | project-common-errors | `process:hàm C gọi trước định nghĩa cần prototype static — CI ci-linux/ci-aur biên dịch -Werror chặn` |
| E78 | project-common-errors | `test:core/tests/r2_171_caps_after_enter_reset.rs::enter_then_click_elsewhere_does_not_capitalize` |
| E79 | project-common-errors | `test:session/tests/ghost.rs::r2_173_ghost_waits_for_key_up_only_for_passed_char_keys` · `test:session/tests/e79_ghost_keyup_pnb.rs::e79_am_phim_moi_huy_luot_hoan_cu` |
| E8 | project-common-errors | `gate:xtask/src/preflight.rs` |
| E80 | project-common-errors | `test:ipc/src/sandbox.rs::sandbox_pipe_sddl_grants_ac_lpac_data_rights_only_and_low_label` · `test:tray/src/sandbox_e2e.rs::sandbox_appcontainer_end_to_end` |
| E81 | project-common-errors | `test:tray/src/sandbox_e2e.rs::sandbox_appcontainer_end_to_end` · `test:tray/src/sandbox_e2e.rs::child_in_appcontainer` |
| E82 | project-common-errors | `test:tray/src/ipc_server.rs::toggle_global_responds_with_authoritative_snapshot` · `test:tray/src/sandbox_e2e.rs::sandbox_appcontainer_end_to_end` |
| E83 | project-common-errors | `gate:xtask/src/main.rs` |
| E84 | project-common-errors | `test:core/tests/invariants.rs::e84_du_lieu_am_tiet_vn_khong_chua_tu_en_ngoai_tu_dien` · `test:core/tests/text_prediction.rs::rsi_7_cong_ngon_ngu_chan_en_cho_tien_to_viet_hop_le` · `gate:xtask/src/gen_vocab.rs` |
| E85 | project-common-errors | `test:board/src/lib.rs::board_1b_cargo_external_subcommand_argv` |
| E86 | project-common-errors | `gate:.github/workflows/ci-linux.yml` · `gate:.github/workflows/ci-shared.yml` |
| E87 | project-common-errors | `process:script .sh commit từ Windows phải git update-index --chmod=+x; ci-macos chạy trực tiếp script nên đỏ khi thiếu bit x` |
| E88 | project-common-errors | `test:xtask/src/regression_index.rs::e88_bootstrap_chi_dem_file_git_tracked` |
| E89 | project-common-errors | `gate:installer/windows/tests/test-typing.ps1` · `gate:installer/windows/tests/test-installer.ps1` |
| E9 | project-common-errors | `gate:xtask/src/preflight.rs` |
| E90 | project-common-errors | `test:core/src/post/predict.rs::loop2b_prefix_index_footprint_budget` · `test:core/src/post/predict.rs::loop2b_lexicon_mode_parity_sweep` |
| E91 | project-common-errors | `process:máy dev đo micro-benchmark lệch dài hạn sau nhiều giờ build — kiểm chứng bằng worktree commit cũ (1ff8a113 đo ~1950 ns cũng lúc máy "nóng") trước khi kết luận hồi quy; gate perf so baseline-win chỉ có ý nghĩa trên runner CI (PERF-1/R2-176)` |
| E92 | project-common-errors | `process:commit luôn kèm pathspec git commit -- <tệp…>; không git rm/git mv trước commit thật — coordination/README.md (E92)` · `gate:coordination/README.md` |
| E93 | project-common-errors | `test:xtask/src/hygiene.rs::e93_workflow_khong_co_echo_chuyen_huong_handle_so` · `test:xtask/src/hygiene.rs::e93_cmd_digit_redirect_bat_dung_dang_loi` · `gate:installer/windows/tests/test-installer.ps1` |
| E94 | project-common-errors | `gate:scripts/test-macos-universal-gate.sh` · `gate:scripts/build-macos.sh` |
| E95 | project-common-errors | `test:board/src/lib.rs::e95_unknown_flag_rejected_before_write` · `test:board/src/lib.rs::e95_missing_deps_needs_release_done` · `test:board/src/lib.rs::e95_task_deps_from_plan_card` |
| E96 | project-common-errors | `test:xtask/src/trace_diff.rs::sf1f_rule_kiem_gia_tri_so_xoa_va_ranh_gioi` · `gate:xtask/src/trace_diff.rs` |
| E97 | project-common-errors | `test:xtask/src/preflight.rs::e97_perf_gate_retries_and_runs_binary_directly` · `gate:xtask/src/preflight.rs` |
| E98 | project-common-errors | `test:session/tests/pipeline.rs::e98_vi_off_passthrough_matches_all_adapters` · `test:session/tests/pipeline.rs::e98_math_works_with_vietnamese_off` |
| E99 | project-common-errors | `test:xtask/src/gen_ui.rs::e99_gate_bat_bieu_tuong_ngan_o_linux_common_va_imk` · `gate:xtask/src/gen_ui.rs` |
| R1 | release-process | `process:sự cố phát hành — xử lý theo bảng R ở docs/release/release-process.md` |
| R2 | release-process | `process:sự cố phát hành — xử lý theo bảng R ở docs/release/release-process.md` |
| R2-100 | CHANGELOG | `test:cli/src/register.rs::languages_added_by_textvn_are_tracked_and_removed_only_when_unused` |
| R2-101 | CHANGELOG | `gate:installer/windows/tests/test-portable.ps1` |
| R2-102 | CHANGELOG | `gate:installer/windows/tests/test-portable.ps1` |
| R2-103 | CHANGELOG | `gate:tools/win/e2e-assist-apps.ps1` |
| R2-104 | CHANGELOG | `test:cli/src/register.rs::user_hive_paths_are_relative_to_hkey_users` · `test:cli/src/register.rs::hkey_users_relative_paths_reach_the_loaded_hive` |
| R2-105 | CHANGELOG | `gate:installer/windows/tests/test-installer.ps1` |
| R2-106 | CHANGELOG | `test:tray/src/settings_dialog.rs::labels_match_linux_settings_panel` |
| R2-107 | CHANGELOG | `file:adapters/linux-fcitx5/tests/e2e_fcitx5.c` · `file:adapters/linux-ibus/tests/e2e_ibus.c` |
| R2-108 | CHANGELOG | `gate:scripts/test-linux-package.sh` |
| R2-109 | CHANGELOG | `test:tray/src/ipc_server.rs::serves_every_pipe_name` |
| R2-110 | CHANGELOG | `test:ipc/src/sandbox.rs::server_image_must_be_textvn_exe_by_file_name` |
| R2-111 | CHANGELOG | `process:bộ cài đăng ký TSF theo AppId/CLSID cố định, không theo /DMyAppName — kiểm khi build bộ cài tuỳ biến (installer/windows/TextVN-setup.iss)` |
| R2-112 | CHANGELOG | `gate:xtask/src/hygiene.rs` |
| R2-113 | CHANGELOG | `test:tray/src/settings_dialog.rs::about_text_matches_every_platform` |
| R2-114 | CHANGELOG | `test:tray/src/lib.rs::no_poison_panicking_lock_unwrap_in_tray` |
| R2-115 | CHANGELOG | `test:cli/src/register.rs::runonce_cleanup_command_respects_260_chars` · `file:corpus/assist/vi_docs_clean.ass` |
| R2-117 | CHANGELOG | `gate:.github/workflows/ci-aur.yml` |
| R2-118 | CHANGELOG | `gate:tools/release/publish-aur.sh` |
| R2-119 | CHANGELOG | `gate:tools/release/make-source-tarball.sh` |
| R2-120 | CHANGELOG | `test:core/src/post/predict.rs::cum_noi_tiep_giu_chu_hoa_chuan` · `test:core/src/post/predict.rs::khong_du_doan_qua_dong_moi` · `test:core/tests/text_prediction.rs::r2_120_ngu_canh_nhieu_tu_truoc_hoan_tat_tien_to` · `gate:tools/win/e2e-assist-p6.ps1` |
| R2-120a | CHANGELOG | `process:perf baseline re-record từ run CI (không từ máy dev) — gate preflight bước perf so perf/baseline-win.json` |
| R2-120g | CHANGELOG | `process:perf baseline compact + re-record khi runner image đổi — gate preflight bước perf` |
| R2-120h | CHANGELOG | `test:adapters/windows-tsf/src/edit_session.rs::r2_120h_drain_hoc_moi_20_phim` |
| R2-121 | CHANGELOG | `test:adapters/windows-tsf/src/compose.rs::ctrl_space_plan_never_inserts_space_on_pass` · `test:core/tests/text_prediction.rs::r2_121_ctrl_space_khong_khop_nha_tu_giu_cau` · `gate:tools/win/e2e-assist-p6.ps1` |
| R2-122 | CHANGELOG | `test:adapters/windows-tsf/src/assist.rs::phim_overlay_theo_p4_0_4_2` · `gate:tools/win/e2e-assist-apps.ps1` · `gate:tools/win/e2e-assist-p6.ps1` |
| R2-123 | CHANGELOG | `test:adapters/windows-tsf/src/key_event.rs::r2_123_phim_tip_da_an_khong_replay_cho_app_cuas` |
| R2-124 | CHANGELOG | `gate:installer/windows/tests/test-installer.ps1` |
| R2-125 | CHANGELOG | `test:adapters/windows-tsf/src/overlay.rs::v49_panel_khong_che_dong_caret_khi_caret_ganh_dinh` · `test:adapters/windows-tsf/src/overlay.rs::r2_125_caret_rect_be_rong_0_van_neo_duoc` |
| R2-126 | CHANGELOG | `test:tray/src/assist.rs::mode_off_never_notifies` · `test:tray/src/assist.rs::only_auto_fix_shows_a_toast` |
| R2-127 | CHANGELOG | `test:adapters/windows-tsf/src/overlay.rs::r2_127_panel_chu_to_va_scale_theo_dpi` |
| R2-128 | CHANGELOG | `test:core/src/post/number_vn.rs::doc_so_chuan_ke_toan` · `test:adapters/windows-tsf/src/compose.rs::op003_money_shorthand_through_adapter` |
| R2-129 | CHANGELOG | `test:adapters/windows-tsf/src/assist.rs::phim_overlay_theo_p4_0_4_2` · `gate:tools/win/e2e-assist-p6.ps1` · `test:adapters/linux-common/tests/test_compose.c::test_assist_live_key` |
| R2-130 | CHANGELOG | `gate:installer/windows/tests/test-installer.ps1` |
| R2-131 | CHANGELOG | `test:adapters/macos-imk/Tests/IMKLibTests/AssistTests.swift::testPlanSentenceAutoFixSkipsNonAutoFixableSpelling` · `test:adapters/windows-tsf/src/assist.rs::r2_131_a2_sua_loi_chinh_ta_khi_nguoi_dung_chon` · `gate:tools/win/e2e-assist-apps.ps1` · `gate:tools/win/e2e-assist-p6.ps1` |
| R2-132 | CHANGELOG | `gate:tools/win/e2e-assist-apps.ps1` |
| R2-133 | CHANGELOG | `test:adapters/macos-imk/Tests/IMKLibTests/IMKLibTests.swift::testCtrlSpaceExclusionFromChord` |
| R2-134 | CHANGELOG | `test:core/tests/text_prediction.rs::r2_134_peek_completion_xem_truoc_dung_phan_tab_noi_them` · `gate:tools/win/e2e-assist-apps.ps1` · `test:adapters/linux-common/tests/test_compose.c::test_preview_label_gated` |
| R2-135 | CHANGELOG | `gate:tools/win/e2e-assist-apps.ps1` |
| R2-136 | CHANGELOG | `gate:tools/win/e2e-assist-apps.ps1` |
| R2-137 | CHANGELOG | `gate:tools/win/e2e-assist-apps.ps1` |
| R2-138 | CHANGELOG | `test:tray/src/lib.rs::r2_138_nhac_mo_lai_ung_dung_sau_nang_cap` |
| R2-139 | CHANGELOG | `test:adapters/macos-imk/Tests/IMKLibTests/TranscodeSelectionTests.swift::testTranscodeChordChiCtrlShiftF9` · `gate:tools/win/e2e-assist-apps.ps1` · `test:adapters/linux-common/tests/test_compose.c::test_transcode_hotkey` · `test:adapters/linux-common/tests/test_compose.c::test_transcode_selection_slice` |
| R2-140 | CHANGELOG | `test:core/src/lib.rs::telex_bracket_keys_and_double_bracket_escape_in_engine` · `test:core/tests/audit_r2_140.rs::r2_140_code_va_markdown_giu_nguyen_ngoac` · `test:core/tests/audit_r2_140.rs::r2_140_chu_viet_trong_ngoac_van_go_duoc` |
| R2-141 | CHANGELOG | `test:core/tests/audit_r2_140.rs::r2_141_code_cli_markdown_khong_bi_doi` · `test:core/tests/audit_r2_140.rs::r2_141_tra_lai_giu_enter_tab_la_phim_that` · `test:core/tests/audit_r2_140.rs::r2_141_co_het_han_sau_mot_phim` |
| R2-142 | CHANGELOG | `test:assist/tests/audit_r2_142.rs::cau_dung_khong_bi_sua` · `test:assist/tests/audit_r2_142.rs::cap_lien_tu_tuyen_tinh_tren_cau_dai` |
| R2-146 | CHANGELOG | `test:core/tests/audit_r2_140.rs::r2_146_tu_dung_nhieu_song_qua_loat_tu_moi` · `test:core/tests/audit_r2_140.rs::r2_146_tu_moi_lien_tuc_van_giam_trong_so_dinh_ky` · `test:core/tests/style_learning_v59.rs::trigram_khong_hoc_qua_dau_cau` |
| R2-148 | CHANGELOG | `test:core/tests/audit_r2_140.rs::r2_148_cum_khong_vat_qua_xuong_dong` · `test:core/tests/audit_r2_140.rs::r2_148_cum_can_khoang_trang_that` · `test:core/tests/audit_r2_140.rs::r2_148_drain_uu_tien_tu_go_nhieu_va_khong_mat_phan_con_lai` |
| R2-150 | CHANGELOG | `test:core/tests/prediction_perf.rs::peek_completion_ho_so_day_ngan_sach_moi_phim` |
| R2-151 | CHANGELOG | `test:core/tests/audit_r2_140.rs::r2_144_terminal_giu_tab_cho_shell` · `test:core/tests/audit_r2_140.rs::r2_145_terminal_khong_hoc_chu_nao` · `test:adapters/windows-tsf/src/compose.rs::e49_tsf_focus_terminal_state_machine_528` |
| R2-152 | CHANGELOG | `test:config/tests/style_merge.rs::gop_va_giu_nguyen_khoa_khac` · `test:ffi/src/lib.rs::r2_152_persist_ghi_file_giu_khoa_khac_va_xoa_pending` · `test:ffi/src/lib.rs::r2_152_persist_loi_giu_pending_va_tham_so_hong` |
| R2-153 | CHANGELOG | `process:audit DFMEA/DRBFM 0.2.69 — docs/release/AUDIT-0.2.69-DFMEA-DRBFM.md (các lỗi con có mã riêng R2-140…R2-152)` |
| R2-154 | CHANGELOG | `test:adapters/windows-tsf/tests/idle_popup_routing.rs::khong_co_edit_cookie_gia_trong_ma_nguon` · `gate:tools/win/e2e-assist-apps.ps1` · `test:session/tests/assist.rs::r2_154_idle_arms_on_every_text_or_delete_key_when_vi_on` |
| R2-155 | CHANGELOG | `test:adapters/macos-imk/Tests/IMKLibTests/IMKLibTests.swift::testAssistIdleArmsBangPhim` |
| R2-156 | CHANGELOG | `test:tray/src/settings_dialog.rs::button_row_has_icons_hints_and_no_tsf_button` |
| R2-157 | CHANGELOG | `test:assist/tests/syllable_spelling.rs::injected_tone_errors_are_caught` · `test:assist/tests/syllable_spelling.rs::clean_corpus_fpr_at_most_half_percent` |
| R2-158 | CHANGELOG | `test:core/tests/learning_curve.rs::tu_rieng_duoc_hoc_roi_tab_hoan_tat_va_tiet_kiem_tang` · `test:tray/src/settings_dialog.rs::labels_match_linux_settings_panel` |
| R2-159 | CHANGELOG | `test:adapters/windows-tsf/src/compose.rs::non_text_window_classes_are_recognised` · `test:adapters/windows-tsf/tests/non_text_focus_gate.rs::handle_key_gates_non_text_focus_before_requesting_an_edit_session` · `gate:tools/win/e2e-non-text-focus.ps1` |
| R2-161 | CHANGELOG | `test:adapters/windows-tsf/src/compose.rs::non_text_top_level_classes` · `test:adapters/windows-tsf/src/compose.rs::hook_owned_terminals_are_yielded` · `test:adapters/windows-tsf/src/compose.rs::hook_owned_yield_covers_whole_appdb_and_is_terminal` · `gate:tools/win/e2e-non-text-focus.ps1` |
| R2-162 | CHANGELOG | `process:dependency thừa gây warning manifest cargo — cargo build/clippy -D warnings trong preflight + cargo deny` |
| R2-163 | CHANGELOG | `gate:.github/workflows/ci-macos.yml` |
| R2-164 | CHANGELOG | `process:heredoc bash bóc lớp backslash khi sinh docs — cùng lớp E33: ghi tệp bằng Write, không qua heredoc` |
| R2-165 | CHANGELOG | `file:adapters/linux-common/tests/test_edit_batch.c` · `file:adapters/linux-ibus/tests/e2e_ibus.c` · `file:adapters/linux-fcitx5/tests/e2e_fcitx5.c` |
| R2-166 | CHANGELOG | `test:cli/src/doctor.rs::r2_166_mutter_forward_key_bug_range` |
| R2-167 | CHANGELOG | `file:adapters/linux-ibus/tests/e2e_ibus.c` · `file:adapters/linux-fcitx5/tests/e2e_fcitx5.c` |
| R2-168 | CHANGELOG | `test:core/tests/r2_168_unikey_oracle_linux.rs::r2_168_170_matches_unikey_oracle_or_documented_policy` · `test:core/tests/r2_168_unikey_oracle_linux.rs::r2_168_digit_after_space_keeps_word` · `test:core/tests/r2_168_unikey_oracle_linux.rs::r2_168_169_respect_auto_restore_switch` · `file:corpus/shared/r2_168_unikey_oracle_01.keys` |
| R2-169 | CHANGELOG | `test:core/src/validate.rs::oo_nucleus_needs_ng_or_c` · `test:core/tests/r2_168_unikey_oracle_linux.rs::r2_168_170_matches_unikey_oracle_or_documented_policy` · `file:corpus/shared/r2_168_unikey_oracle_01.keys` |
| R2-170 | CHANGELOG | `test:core/tests/r2_168_unikey_oracle_linux.rs::r2_168_170_matches_unikey_oracle_or_documented_policy` · `file:corpus/shared/r2_168_unikey_oracle_01.keys` |
| R2-171 | CHANGELOG | `test:core/tests/r2_171_caps_after_enter_reset.rs::caps_after_enter_survives_toolkit_reset` |
| R2-172 | CHANGELOG | `test:core/src/validate.rs::place_name_k_coda_and_kr_onset` · `test:core/tests/r2_171_caps_after_enter_reset.rs::caps_after_enter_survives_toolkit_reset` · `test:core/tests/r2_171_caps_after_enter_reset.rs::r2_172_place_names_type_in_both_tone_orders` · `file:corpus/shared/r2_172_dak_lak_01.keys` |
| R2-173 | CHANGELOG | `test:session/tests/ghost.rs::r2_173_ghost_waits_for_key_up_only_for_passed_char_keys` · `test:core/tests/r2_173_prediction_chain.rs::tab_accept_then_ghost_shows_continuation_and_tab_inserts_it` · `test:core/tests/r2_173_prediction_chain.rs::greeting_and_office_contexts_chain` · `test:core/tests/r2_173_ghost_equals_real_tab_fuzz.rs::r2_173_chu_mo_bang_tab_that_o_moi_phim_fuzz` |
| R2-174 | CHANGELOG | `test:core/tests/dream_rsi_100.rs::d_space_accept_savings` · `test:core/tests/rca_v57_adversarial.rs::adv5_drain_2_lan_chi_pending_moi` · `test:core/tests/text_prediction.rs::r2_174_space_complete_khong_viet_lai_tu_da_dung` |
| R2-175 | CHANGELOG | `test:cli/src/doctor.rs::r2_175_fcitx5_giu_ctrl_shift_theo_phien_ban_va_config` |
| R2-176 | CHANGELOG | `test:tools/bench/src/main.rs::r2_176_baseline_khong_provenance_hoac_sai_arch_bi_tu_choi` · `test:xtask/src/preflight.rs::perf1_preflight_chon_dung_baseline_theo_may` |
| R2-177 | CHANGELOG | `test:assist/tests/office_mixed_work_v53.rs::v53_nfr_check_câu_văn_phòng_dưới_1ms` · `test:assist/tests/office_mixed_work_v53.rs::v53_abnormal_mo_rong_khong_panic_khong_treo` |
| R2-26 | CHANGELOG | `test:cli/src/doctor.rs::r2_26_sandbox_mirror_verdict` · `test:config/src/sandbox.rs::sandbox_keys_cover_schema_and_code` · `test:tray/src/ipc_server.rs::sandbox_policy_allows_only_minimal_commands` |
| R2-28 | CHANGELOG | `test:adapters/macos-imk/Tests/IMKLibTests/IMKLibTests.swift::testViStateSnapshotAndPerAppOverrides` · `test:tray/src/svc.rs::effective_enabled_matches_tip_rule` |
| R2-55 | CHANGELOG | `test:adapters/windows-tsf/src/compose.rs::backspace_inside_word_refolds_and_empty_word_ends_composition` · `test:adapters/windows-tsf/src/compose.rs::backspace_in_composition_matrix` · `file:corpus/mac/imk_preedit_telex_backspace_fold_21.keys` · `file:corpus/mac/mac_bs_type_telex_backspace_19.keys` · `gate:xtask/src/mac_corpus_cases.rs` |
| R2-56 | CHANGELOG | `test:core/src/lib.rs::vn_tab_complete` · `test:core/src/post/restore_en.rs::r2_4_vn_ascii_prefix_not_completed_to_en` · `test:core/src/post/restore_en.rs::am_tiet_viet_that_khong_bi_restore` · `file:corpus/shared/r2_restore_vn_syllables_01.keys` |
| R2-88 | CHANGELOG | `process:nhãn nhóm R2-88…R2-98 (kiểm trên Windows 11 thật) — chi tiết + bằng chứng: docs/release/code-review-2026-10-09-round2.md §3.7` |
| R2-95 | CHANGELOG | `test:xtask/src/win_tools.rs::verify_msix_bat_loi_tung_luat` · `gate:tools/win/build-msix.ps1` · `gate:xtask/src/win_tools.rs` |
| R2-98 | CHANGELOG | `test:tray/src/autostart.rs::autostart_effective_honours_per_user_disable_of_machine_entry` |
| R2-99 | CHANGELOG | `file:corpus/assist/vi_docs_clean.ass` |
| R3 | release-process | `process:sự cố phát hành — xử lý theo bảng R ở docs/release/release-process.md` |
| R4 | release-process | `process:sự cố phát hành — xử lý theo bảng R ở docs/release/release-process.md` |
| R5 | release-process | `process:sự cố phát hành — xử lý theo bảng R ở docs/release/release-process.md` |
| R6 | release-process | `process:sự cố phát hành — xử lý theo bảng R ở docs/release/release-process.md` |
| R7 | release-process | `gate:scripts/rerun-no-runner.sh` |
| R8 | release-process | `process:sự cố phát hành — xử lý theo bảng R ở docs/release/release-process.md` |
| R9 | release-process | `test:xtask/src/check_version_sync.rs::r9_debian_changelog_moi_muc_co_dong_chu_ky` · `gate:xtask/src/check_version_sync.rs` |
| win/A1 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/A10 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/A11 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/A12 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/A13 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/A14 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/A15 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/A16 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/A2 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/A3 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/A4 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/A5 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/A6 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/A7 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/A8 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/A9 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/B1 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/B10 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/B11 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/B12 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/B13 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/B14 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/B15 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/B16 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/B18 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/B19 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/B2 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/B20 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/B21 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/B22 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/B23 | win-test-common-errors | `gate:installer/windows/tests/test-typing.ps1` |
| win/B3 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/B4 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/B5 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/B6 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/B7 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/B8 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/B9 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/C2 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/C3 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/C4 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/C5 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/C6 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/C7 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/D1 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/D2 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/D3 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/E1 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/E2 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/E3 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/E4 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/E5 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/E6 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/E7 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/F1 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/F2 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
| win/F3 | win-test-common-errors | `lesson:docs/specs/win-test-common-errors.md` |
