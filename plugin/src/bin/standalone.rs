// SPDX-License-Identifier: GPL-3.0-or-later

//! Tube Heater standalone — the rustomp-standalone reference integration.
//!
//! The only plugin-side change: this binary and the `standalone` feature. The
//! DSP, parameter definitions and editor are untouched.

#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

fn main() {
    rustomp_standalone::run::<tube_heater::TubeHeater>(
        rustomp_standalone::AppInfo::from_plugin::<tube_heater::TubeHeater>(
            "com.honeypieeffects.tube_heater.standalone",
        )
        .with_sidebar_width(340),
    );
}
