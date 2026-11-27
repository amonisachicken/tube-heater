// SPDX-License-Identifier: GPL-3.0-or-later

//! 80 个变体的完整性、切换与选择器一致性测试。

use rustomp_dsp::Circuit;
use std::f64::consts::TAU;
use std::time::Instant;
use tube_heater_circuit::generated::{node, Ckt, Params as BaseParams};
use tube_heater_circuit::{
    make_params, Heater, Params, Stage, Variant, HI_PASS_COUNT, TUBE_COUNT, VARIANT_COUNT,
};

const FS_INNER: f64 = 96_000.0;
const F0: f64 = 1_000.0;

fn params() -> Params {
    Params::default()
}

#[test]
fn variant_index_round_trips() {
    for i in 0..VARIANT_COUNT {
        let v = Variant::from_index(i);
        assert_eq!(v.index(), i, "变体下标不闭合: {i} -> {v:?}");
        assert!((v.hi_pass as usize) < HI_PASS_COUNT);
        assert!((v.tube_model as usize) < TUBE_COUNT);
    }
    // GUI 默认：FLAT / 300V / 12AX7。
    assert_eq!(Variant::default().index(), 0);
    // 3k / 120V / 12AT7 是最后一个。
    assert_eq!(
        Variant::new(9, false, 3).index(),
        VARIANT_COUNT - 1
    );
}

#[test]
fn make_params_clamps_and_rounds() {
    let p = make_params(2.0, -1.0, 9.4, false, 3.2);
    assert_eq!(p.gain, 1.0);
    assert_eq!(p.level, 0.0);
    assert_eq!(p.hi_pass, 9);
    assert!(!p.voltage_300);
    assert_eq!(p.tube_model, 3);
    let p = make_params(f64::NAN, 0.5, f64::NAN, true, -3.0);
    assert_eq!(p.hi_pass, 0);
    assert_eq!(p.tube_model, 0);
}

#[test]
fn all_80_variants_build_and_bias_is_finite() {
    let t0 = Instant::now();
    let mut max_resid: f64 = 0.0;
    for i in 0..VARIANT_COUNT {
        let v = Variant::from_index(i);
        let mut stage = Stage::new(FS_INNER, v, 0.5, 0.5);
        let sol = stage.solve_dc();
        let vp = sol[node::N4];
        let vk = sol[node::N5];
        assert!(
            sol.iter().all(|x| x.is_finite()),
            "{} 有非有限解",
            v.label()
        );
        assert!(
            (0.0..=320.0).contains(&vp),
            "{} Vp={vp:.3} 越界",
            v.label()
        );
        assert!(
            (0.0..=20.0).contains(&vk),
            "{} Vk={vk:.3} 越界",
            v.label()
        );
        max_resid = max_resid.max(stage.last_dc_resid().abs());
    }
    println!(
        "80 变体装配 + DC：{:.1} ms，最大 KCL 残差 {max_resid:.2e}",
        t0.elapsed().as_secs_f64() * 1e3
    );
    assert!(max_resid < 1e-3, "DC 残差 {max_resid:.2e} 偏大");
}

#[test]
fn default_heater_matches_generated_ckt() {
    let mut heater = Heater::new(FS_INNER);
    heater.set_params(params());
    let mut ckt = Ckt::new(FS_INNER);
    ckt.set_params(BaseParams {
        gain: 0.5,
        level: 0.5,
    });

    let n = (0.1 * FS_INNER) as usize;
    let dph = TAU * F0 / FS_INNER;
    let mut ph: f64 = 0.0;
    let mut max_diff: f64 = 0.0;
    for _ in 0..n {
        let x = 0.5 * ph.sin();
        ph += dph;
        let a = heater.process(x);
        let b = ckt.process(x);
        max_diff = max_diff.max((a - b).abs());
    }
    println!("Heater(默认变体) vs 生成 Ckt：最大差 {max_diff:.3e} V");
    assert_eq!(heater.active_variant(), Variant::default());
    assert!(!heater.is_fading());
    assert!(max_diff < 1e-9, "默认变体与生成 Ckt 不一致");
}

/// 连续切换三个开关，检查输出没有异常台阶/NaN，最终落到目标变体。
#[test]
fn switching_all_three_dimensions_is_click_free() {
    let mut heater = Heater::new(FS_INNER);
    heater.set_params(params());

    let dph = TAU * F0 / FS_INNER;
    let mut ph: f64 = 0.0;
    let mut prev: f64 = 0.0;
    let mut max_step: f64 = 0.0;

    // 先稳定 0.2 s。
    for _ in 0..(0.2 * FS_INNER) as usize {
        prev = heater.process(0.5 * ph.sin());
        ph += dph;
    }

    let switches = [
        Params {
            hi_pass: 9,
            ..params()
        },
        Params {
            hi_pass: 9,
            voltage_300: false,
            ..params()
        },
        Params {
            hi_pass: 9,
            voltage_300: false,
            tube_model: 3,
            ..params()
        },
    ];

    for (i, p) in switches.iter().enumerate() {
        heater.set_params(*p);
        for _ in 0..(0.1 * FS_INNER) as usize {
            let y = heater.process(0.5 * ph.sin());
            ph += dph;
            assert!(y.is_finite(), "第 {i} 次切换出现非有限值");
            max_step = max_step.max((y - prev).abs());
            prev = y;
        }
        assert!(!heater.is_fading(), "第 {i} 次切换后仍处于淡化");
        let v = heater.active_variant();
        assert_eq!(v.hi_pass, p.hi_pass);
        assert_eq!(v.voltage_300, p.voltage_300);
        assert_eq!(v.tube_model, p.tube_model);
    }

    println!("三次切换的最大逐样本台阶：{max_step:.4} V");
    // 1 kHz、约 1.9 V 峰值正弦在 96 kHz 下的正常逐样本差约 0.13 V。
    assert!(max_step < 0.6, "切换台阶 {max_step:.3} V 过大");
}

/// 模拟宿主的 20 ms 平滑斜坡（0→9 逐样本取整），确认选择器不会串成一堆淡化。
#[test]
fn smoothed_enum_ramp_settles_to_final_variant() {
    let mut heater = Heater::new(FS_INNER);
    heater.set_params(params());
    let dph = TAU * F0 / FS_INNER;
    let mut ph: f64 = 0.0;
    let mut prev = 0.0;
    let mut max_step: f64 = 0.0;

    for _ in 0..(0.2 * FS_INNER) as usize {
        prev = heater.process(0.5 * ph.sin());
        ph += dph;
    }

    let ramp = (0.02 * FS_INNER) as usize; // 20 ms
    for i in 0..ramp {
        let hp = ((i as f64 / ramp as f64) * 9.0).round() as u8;
        heater.set_params(Params {
            hi_pass: hp,
            ..params()
        });
        let y = heater.process(0.5 * ph.sin());
        ph += dph;
        assert!(y.is_finite());
        max_step = max_step.max((y - prev).abs());
        prev = y;
    }

    for _ in 0..(0.1 * FS_INNER) as usize {
        let y = heater.process(0.5 * ph.sin());
        ph += dph;
        max_step = max_step.max((y - prev).abs());
        prev = y;
    }

    println!(
        "斜坡后：active={} fading={} max_step={max_step:.4} V",
        heater.active_variant().label(),
        heater.is_fading()
    );
    assert_eq!(heater.active_variant().hi_pass, 9);
    assert!(!heater.is_fading());
    assert!(max_step < 0.6, "斜坡切换台阶 {max_step:.3} V 过大");
}

/// 加载工程时直接落到保存的变体，不先跑默认态再淡入。
#[test]
fn loading_preset_selects_variant_without_fade() {
    let mut heater = Heater::new(FS_INNER);
    let p = Params {
        gain: 0.7,
        level: 0.4,
        hi_pass: 9,
        voltage_300: false,
        tube_model: 3,
    };
    heater.set_params(p);
    assert_eq!(heater.active_variant(), p.variant());
    assert!(!heater.is_fading());
    let y = heater.process(0.1);
    assert!(y.is_finite());
}

/// 依次切到全部 80 个变体，确认选择器、淡化与目标变体都闭合。
#[test]
fn switch_through_all_80_variants() {
    let mut heater = Heater::new(FS_INNER);
    heater.set_params(params());
    let dph = TAU * F0 / FS_INNER;
    let mut ph: f64 = 0.0;
    let mut prev = 0.0;
    let mut max_step: f64 = 0.0;

    for _ in 0..(0.1 * FS_INNER) as usize {
        prev = heater.process(0.5 * ph.sin());
        ph += dph;
    }

    for i in 0..VARIANT_COUNT {
        let v = Variant::from_index(i);
        heater.set_params(Params {
            gain: 0.5,
            level: 0.5,
            hi_pass: v.hi_pass,
            voltage_300: v.voltage_300,
            tube_model: v.tube_model,
        });
        for _ in 0..(0.05 * FS_INNER) as usize {
            let y = heater.process(0.5 * ph.sin());
            ph += dph;
            assert!(y.is_finite(), "切到 {} 出现非有限值", v.label());
            max_step = max_step.max((y - prev).abs());
            prev = y;
        }
        assert_eq!(heater.active_variant(), v, "没有落到 {}", v.label());
        assert!(!heater.is_fading(), "{} 仍处于淡化", v.label());
    }
    println!("80 变体全切换：最大逐样本台阶 {max_step:.4} V");
    assert!(max_step < 0.6, "全切换最大台阶 {max_step:.3} V 过大");
}
