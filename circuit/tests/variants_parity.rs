// SPDX-License-Identifier: GPL-3.0-or-later

//! 80 个变体与 ngspice 的抽检对拍（DC + 四个管型/两个电压的 1 kHz 瞬态）。
//!
//! 完整 80 组 DC 对拍是 `#[ignore]` 的 `all_80_dc_matches_ngspice`：
//! 手动 `cargo test --release -p tube-heater-circuit --test variants_parity -- --ignored`。

use rustomp_oracle::{harmonics, harmonics_percent, thd_percent, Oracle};
use tube_heater_circuit::generated::node;
use tube_heater_circuit::{Params, Stage, Variant};

const FS: f64 = 96_000.0;
const F0: f64 = 1_000.0;
const INC: &str = include_str!("../../../.deps/rustomp/devices/triode-koren.inc");

/// 与 `T12AX7 / T12AY7 / T12AU7 / T12AT7` 逐项一致的 ngspice 参数。
const TUBE_SPICE: [&str; 4] = [
    "MU=100 EX=1.4 KG1=1060 KP=600 KVB=300 VCT=0 RGI=2000 CCG=2.3p CGP=2.4p CCP=0.9p",
    "MU=44.16 EX=1.113 KG1=1192.4 KP=409.96 KVB=300 VCT=0.5 RGI=2000 CCG=2.0p CGP=2.0p CCP=1.0p",
    "MU=21.5 EX=1.3 KG1=1180 KP=84 KVB=300 VCT=0 RGI=2000 CCG=2.3p CGP=2.2p CCP=1.0p",
    "MU=60 EX=1.35 KG1=460 KP=300 KVB=300 VCT=0 RGI=2000 CCG=2.3p CGP=2.2p CCP=1.0p",
];

fn params() -> Params {
    Params::default()
}

fn netlist(v: Variant, analysis: &str, amp: f64) -> String {
    format!(
        "{INC}
VHT HT 0 {}
R1 HT P 68k
X1 P G K TRIODE {}
R2 K 0 1k
C1 K 0 {:e}
C2 IN N2 22n
RGLO G 0 1meg
RGHI G N2 1meg
C3 P N6 1u
RLLO OUT 0 5k
RLHI N6 OUT 5k
VIN IN 0 DC 0 AC 1 SIN(0 {amp} 1k)
{analysis}
.end
",
        v.ht(),
        TUBE_SPICE[v.tube_model as usize],
        v.c1()
    )
}

fn oracle() -> Option<Oracle> {
    Oracle::discover_or_skip()
}

#[test]
fn representative_variants_dc_matches_ngspice() {
    let Some(oracle) = oracle() else {
        println!("（没有 ngspice，跳过）");
        return;
    };
    let cases = [
        Variant::new(0, true, 0),
        Variant::new(0, true, 1),
        Variant::new(0, true, 2),
        Variant::new(0, true, 3),
        Variant::new(0, false, 0),
        Variant::new(0, false, 2),
        Variant::new(9, true, 0),
        Variant::new(2, false, 3),
    ];
    let mut worst_vp = 0.0f64;
    let mut worst_vk = 0.0f64;
    for v in cases {
        let mut stage = Stage::new(FS, v, 0.5, 0.5);
        let sol = stage.solve_dc();
        let (vp, vk) = (sol[node::N4], sol[node::N5]);
        let raw = oracle
            .run_netlist(&netlist(v, ".op", 0.0))
            .unwrap_or_else(|e| panic!("{} .op 失败: {e}", v.label()));
        let vp_s = raw.get("v(p)").map(|x| x[0]).unwrap();
        let vk_s = raw.get("v(k)").map(|x| x[0]).unwrap();
        let dvp = (vp - vp_s).abs();
        let dvk = (vk - vk_s).abs();
        worst_vp = worst_vp.max(dvp);
        worst_vk = worst_vk.max(dvk);
        println!(
            "{}: Vp {vp:.4}/{vp_s:.4} (ΔVp={dvp:.4} V)  Vk {vk:.4}/{vk_s:.4} (ΔVk={dvk:.4} V)",
            v.label()
        );
        assert!(dvp < 0.2, "{} Vp 差 {dvp:.3} V", v.label());
        assert!(dvk < 5e-3, "{} Vk 差 {dvk:.3} mV", v.label());
    }
    println!("抽检最坏：ΔVp={:.1} mV  ΔVk={:.2} mV", worst_vp * 1e3, worst_vk * 1e3);
}

#[test]
fn representative_variants_transient_matches_ngspice() {
    let Some(oracle) = oracle() else {
        println!("（没有 ngspice，跳过）");
        return;
    };
    let cases = [
        Variant::new(0, true, 1),
        Variant::new(0, true, 2),
        Variant::new(0, true, 3),
        Variant::new(0, false, 0),
    ];
    for v in cases {
        // Rust
        let mut stage = Stage::new(FS, v, 0.5, 0.5);
        let dph = std::f64::consts::TAU * F0 / FS;
        let mut ph: f64 = 0.0;
        for _ in 0..(0.2 * FS) as usize {
            stage.process(0.5 * ph.sin());
            ph += dph;
        }
        let n = (FS / F0).round() as usize * 20;
        let mut out = Vec::with_capacity(n);
        for _ in 0..n {
            out.push(stage.process(0.5 * ph.sin()));
            ph += dph;
        }
        let rms = (out.iter().map(|x| x * x).sum::<f64>() / n as f64).sqrt();
        let thd = thd_percent(&out, FS, F0, 9);
        let hp = harmonics_percent(&harmonics(&out, FS, F0, 9));

        // ngspice
        let raw = oracle
            .run_netlist(&netlist(v, ".tran 2u 250m 200m", 0.5))
            .unwrap_or_else(|e| panic!("{} .tran 失败: {e}", v.label()));
        let fs_s = raw.sample_rate();
        let wave = raw.get("v(out)").unwrap();
        let take = ((20.0 * fs_s / F0) as usize).min(wave.len());
        let tail = &wave[wave.len() - take..];
        let rms_s = (tail.iter().map(|x| x * x).sum::<f64>() / tail.len() as f64).sqrt();
        let thd_s = thd_percent(tail, fs_s, F0, 9);
        let hp_s = harmonics_percent(&harmonics(tail, fs_s, F0, 9));
        println!(
            "{}: RMS {rms:.4}/{rms_s:.4} (Δ{:.2}%)  THD {thd:.3}/{thd_s:.3}%  H2 {:.2}/{:.2}%",
            v.label(),
            (rms - rms_s).abs() / rms_s * 100.0,
            hp[0],
            hp_s[0]
        );
        assert!(
            (rms - rms_s).abs() / rms_s < 0.02,
            "{} RMS 差 > 2%",
            v.label()
        );
        assert!(
            (thd - thd_s).abs() < 0.5,
            "{} THD 差 > 0.5 个百分点",
            v.label()
        );
        assert!(hp[0] > hp[1], "{} 应 H2 > H3", v.label());
    }
}

/// 80 组全量 DC 对拍。手动跑：
/// `cargo test --release -p tube-heater-circuit --test variants_parity -- --ignored --nocapture`
#[test]
#[ignore = "80 次 ngspice 启动；手动跑"]
fn all_80_dc_matches_ngspice() {
    let Some(oracle) = oracle() else {
        println!("（没有 ngspice，跳过）");
        return;
    };
    let mut worst_vp = 0.0f64;
    let mut worst_vk = 0.0f64;
    let mut worst_label = String::new();
    for i in 0..tube_heater_circuit::VARIANT_COUNT {
        let v = Variant::from_index(i);
        let mut stage = Stage::new(FS, v, params().gain, params().level);
        let sol = stage.solve_dc();
        let (vp, vk) = (sol[node::N4], sol[node::N5]);
        let raw = oracle
            .run_netlist(&netlist(v, ".op", 0.0))
            .unwrap_or_else(|e| panic!("{} .op 失败: {e}", v.label()));
        let vp_s = raw.get("v(p)").map(|x| x[0]).unwrap();
        let vk_s = raw.get("v(k)").map(|x| x[0]).unwrap();
        let dvp = (vp - vp_s).abs();
        let dvk = (vk - vk_s).abs();
        if dvp > worst_vp {
            worst_vp = dvp;
            worst_label = v.label();
        }
        worst_vk = worst_vk.max(dvk);
    }
    println!(
        "80 组 DC 全量对拍：最坏 ΔVp={:.2} mV（{}），ΔVk={:.3} mV",
        worst_vp * 1e3,
        worst_label,
        worst_vk * 1e3
    );
    assert!(worst_vp < 0.2, "最坏 Vp 差 {worst_vp:.3} V");
    assert!(worst_vk < 5e-3, "最坏 Vk 差 {worst_vk:.3} mV");
}
