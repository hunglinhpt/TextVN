// SPDX-License-Identifier: GPL-3.0-or-later
//! Phần vẽ Win32 dùng chung cho khay (`TextVN.exe`) và bộ gõ TSF (`textvn-tsf.dll`): nạp lười D2D/DWrite/DWM, đo DPI
//! tại điểm neo, và ô emoji màu dựng sẵn (E210). Một nguồn (G22) thay cho hai bản chép.

pub mod tiles;

#[cfg(windows)]
pub mod render;
#[cfg(windows)]
pub mod sys;
#[cfg(windows)]
pub mod warm;
