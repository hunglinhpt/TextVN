// SPDX-License-Identifier: GPL-3.0-or-later
//! `textvn-wayland-im` — bộ gõ TextVN qua `zwp_input_method_v2` cho compositor wlroots.

#[cfg(target_os = "linux")]
fn main() -> std::process::ExitCode {
    match textvn_wayland_im::wl::run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("textvn-wayland-im: {e}");
            std::process::ExitCode::from(1)
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn main() -> std::process::ExitCode {
    eprintln!("textvn-wayland-im chỉ chạy trên Linux (Wayland, compositor wlroots).");
    std::process::ExitCode::from(2)
}
