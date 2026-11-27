// SPDX-License-Identifier: GPL-3.0-or-later

//! Tube Heater 的电路实现（12AX7 共阴放大级 + GAIN / LEVEL 电位器）。
//!
//! 拓扑由 `tube-heater-main.design.json` 经 rustomp-import 生成到
//! `src/generated/circuit.rs`；**不要手改生成物**，改原理图后重新 import。
//!
//! - [`generated`]：设计器导入的基础网表（C1=47 µF、300 V、12AX7），也是 ngspice 对拍的基准。
//! - [`stage`]：一份完整电路；只改三个开关量（C1 / VHT / 三极管模型）。
//! - [`Heater`]：80 个完整电路的选择器（10 HI-PASS × 2 VOLTAGE × 4 TUBE MODEL），
//!   切换用 5 ms 预热 + 10 ms 淡化，平时只跑当前路。

#[allow(non_snake_case)]
#[path = "generated/circuit.rs"]
pub mod generated;

pub mod heater;
pub mod stage;
pub mod variant;

pub use heater::Heater;
pub use stage::Stage;
pub use variant::{
    make_params, Params, Variant, HI_PASS_C1, HI_PASS_COUNT, HI_PASS_LABELS, TUBE_COUNT,
    TUBE_LABELS, TUBES, VARIANT_COUNT, VOLTAGE_COUNT,
};

pub use generated::{build, node, Ckt, FIXED_IN, IN, N, OUT, UNKNOWNS};
