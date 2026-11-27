// SPDX-License-Identifier: GPL-3.0-or-later

//! 与 ngspice 活体对拍：同一拓扑、同一 Koren 参数，比较
//!   1. 直流工作点（Vp / Vk / Vg）
//!   2. 1 kHz 小信号增益与输出 RMS
//!   3. 1 kHz 正弦的 THD（H2..H9）
//!
//! 只对基础状态：GAIN=0.5、LEVEL=0.5、C1=47u（HI-PASS FLAT）、VHT=300 V、12AX7。
//! 开关（HI-PASS 10 档 / 120V / 四种管）按 rustomp 规范在插件层做多份电路，后续再加。

use rustomp_dsp::{Circuit, Netlist};
use rustomp_oracle::{harmonics, harmonics_percent, thd_percent, Oracle};
use tube_heater_circuit::generated::{build, node, Params};

const FS: f64 = 96_000.0; // 48 kHz 基带 × 2 过采样
const INC: &str = include_str!("../../../.deps/rustomp/devices/triode-koren.inc");
const F0: f64 = 1_000.0;

fn params() -> Params {
    Params {
        gain: 0.5,
        level: 0.5,
    }
}

/// 与 `build()` 逐项对应的 ngspice 网表。
///
/// 设计器/框架的 12AX7 闭集用 Koren 官方 1996 参数
/// （MU=100 EX=1.4 KG1=1060 KP=600 KVB=300），所以这里直接实例化 TRIODE 本体。
fn netlist(analysis: &str, amp: f64) -> String {
    format!(
        "{INC}
VHT HT 0 300
R1 HT P 68k
X1 P G K TRIODE MU=100 EX=1.4 KG1=1060 KP=600 KVB=300 VCT=0 RGI=2000 CCG=2.3p CGP=2.4p CCP=0.9p
R2 K 0 1k
C1 K 0 47u
C2 IN N2 22n
RGLO G 0 1meg
RGHI G N2 1meg
C3 P N6 1u
RLLO OUT 0 5k
RLHI N6 OUT 5k
VIN IN 0 DC 0 AC 1 SIN(0 {amp} 1k)
{analysis}
.end
"
    )
}

fn build_net() -> Netlist<9> {
    build(FS, &params())
}

#[test]
fn dc_operating_point_matches_ngspice() {
    let mut net = build_net();
    let v = net.solve_dc();
    let (vp, vk, vg) = (v[node::N4], v[node::N5], v[node::N3]);
    println!("Rust   DC: Vp={vp:.4} V  Vk={vk:.5} V  Vg={vg:.6} V");

    let Some(oracle) = Oracle::discover_or_skip() else {
        println!("（没有 ngspice，跳过对拍；仅做合理性检查）");
        assert!((150.0..260.0).contains(&vp), "Vp={vp:.1} 不像导通的共阴级");
        assert!((0.5..3.0).contains(&vk), "Vk={vk:.2} 偏置异常");
        return;
    };
    let raw = oracle
        .run_netlist(&netlist(".op", 0.0))
        .expect("ngspice .op 失败");
    let vp_s = raw.get("v(p)").map(|x| x[0]).unwrap();
    let vk_s = raw.get("v(k)").map(|x| x[0]).unwrap();
    let vg_s = raw.get("v(g)").map(|x| x[0]).unwrap();
    println!("ngspice DC: Vp={vp_s:.4} V  Vk={vk_s:.5} V  Vg={vg_s:.6} V");
    println!(
        "差: ΔVp={:.2} mV  ΔVk={:.3} mV  ΔVg={:.3} mV",
        (vp - vp_s).abs() * 1e3,
        (vk - vk_s).abs() * 1e3,
        (vg - vg_s).abs() * 1e3
    );

    assert!((vp - vp_s).abs() < 0.05, "Vp 差 > 50 mV");
    assert!((vk - vk_s).abs() < 2e-3, "Vk 差 > 2 mV");
    assert!((vg - vg_s).abs() < 2e-3, "Vg 差 > 2 mV");
}

#[test]
fn one_khz_gain_and_thd_match_ngspice() {
    const AMP: f64 = 0.5;

    // Rust：2× 内层采样率直接跑 Ckt（与插件里的 Engine 同一采样率）
    let mut ckt = tube_heater_circuit::Ckt::new(FS);
    ckt.set_params(params());
    let dph = std::f64::consts::TAU * F0 / FS;
    let mut ph: f64 = 0.0;
    let settle = (0.2 * FS) as usize;
    for _ in 0..settle {
        ckt.process(AMP * ph.sin());
        ph += dph;
    }
    let n = (FS / F0).round() as usize * 20;
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        out.push(ckt.process(AMP * ph.sin()));
        ph += dph;
    }
    let rms = (out.iter().map(|x| x * x).sum::<f64>() / n as f64).sqrt();
    let thd = thd_percent(&out, FS, F0, 9);
    let hp = harmonics_percent(&harmonics(&out, FS, F0, 9));
    println!(
        "Rust   1 kHz: RMS={rms:.5} V  THD={thd:.3}%  H2={:.2}%  H3={:.2}%",
        hp[0], hp[1]
    );

    let Some(oracle) = Oracle::discover_or_skip() else {
        println!("（没有 ngspice，跳过对拍）");
        assert!(rms > 0.5, "输出 RMS 太小: {rms}");
        return;
    };
    let raw = oracle
        .run_netlist(&netlist(".tran 2u 250m 200m", AMP))
        .expect("ngspice .tran 失败");
    let fs_s = raw.sample_rate();
    let wave = raw.get("v(out)").expect("rawfile 里没有 v(out)");
    // `.tran` 的 rawfile 从 t=0 开始（tstart 只影响打印），直接取最后 20 个整周期
    let take = ((20.0 * fs_s / F0) as usize).min(wave.len());
    let tail = &wave[wave.len() - take..];
    let rms_s = (tail.iter().map(|x| x * x).sum::<f64>() / tail.len() as f64).sqrt();
    let thd_s = thd_percent(tail, fs_s, F0, 9);
    let hp_s = harmonics_percent(&harmonics(tail, fs_s, F0, 9));
    println!(
        "ngspice 1 kHz: RMS={rms_s:.5} V  THD={thd_s:.3}%  H2={:.2}%  H3={:.2}%",
        hp_s[0], hp_s[1]
    );
    println!(
        "差: RMS {:.3}%  THD {:.3} 个百分点",
        (rms - rms_s).abs() / rms_s * 100.0,
        (thd - thd_s).abs()
    );

    assert!(
        (rms - rms_s).abs() / rms_s < 0.01,
        "输出 RMS 差 > 1%"
    );
    assert!(
        (thd - thd_s).abs() < 0.5,
        "THD 差 > 0.5 个百分点（Rust {thd:.3}% vs ngspice {thd_s:.3}%）"
    );
    assert!(hp[0] > hp[1], "单端甲类应 H2 > H3（Rust H2={:.2}% H3={:.2}%）", hp[0], hp[1]);
}
