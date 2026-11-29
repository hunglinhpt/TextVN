// SPDX-License-Identifier: GPL-3.0-or-later
//! WL-1 — backend Wayland `zwp_input_method_v2` (P0-5 §7.3). Phần thuần ([`apply`]) chạy test trên mọi OS;
//! phần giao thức (`wl`) chỉ build trên Linux.

pub mod apply;

#[cfg(target_os = "linux")]
pub mod wl;
