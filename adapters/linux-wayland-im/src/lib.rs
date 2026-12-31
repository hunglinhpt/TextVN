// SPDX-License-Identifier: GPL-3.0-or-later
//! WL-1 — backend Wayland `zwp_input_method_v2` (P0-5 §7.3). Phần thuần ([`apply`], [`tray`] — WL-2) chạy test trên mọi OS;
//! phần giao thức (`wl`) chỉ build trên Linux.

pub mod apply;
pub mod done;
pub mod selection;
pub mod tray;

#[cfg(all(target_os = "linux", feature = "wayland"))]
pub mod wl;
