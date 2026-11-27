// SPDX-License-Identifier: GPL-3.0-or-later

//! Tube Heater —— 插件外壳（**手写文件**）。
//!
//! 这个文件刻意保持很短：身份、参数表、`Plugin` 实现全部由
//! `cargo run -q -p rustomp-gen -- <本项目>` 从 `rustomp.toml` 生成到
//! `src/generated/`（入库、可 review、有漂移守卫）。
//!
//! 手写的东西放这里或新建模块；**不要改 `src/generated/`**。

pub mod adaptive;
mod generated;

pub mod gui14;
pub mod gui_shared;

mod editor;

pub use generated::plugin_impl::*;

#[cfg(test)]
mod tests {
    use super::generated::params::PluginParams;
    use nih_plug::prelude::Param;
    use rustomp_dsp::Circuit;
    use std::f64::consts::TAU;
    use std::time::Instant;
    use tube_heater_circuit::Heater;

    #[test]
    fn default_params_are_contract_defaults() {
        let p = PluginParams::default();
        assert_eq!(p.gain.value(), 0.5);
        assert_eq!(p.level.value(), 0.5);
        assert_eq!(p.hi_pass.value(), 0.0);
        assert!(p.voltage_300.value());
        assert_eq!(p.tube_model.value(), 0.0);
    }

    #[test]
    fn generated_plugin_uses_adaptive_engine() {
        // rustomp-gen 默认生成 `use rustomp_dsp::Engine;`。本项目在生成物中
        // 只改这一行为自适应 Engine；入口测试保证重新生成后不会静默退回
        // 固定 2×/4×。
        let generated = include_str!("generated/plugin_impl.rs");
        assert!(
            generated.contains("use crate::adaptive::AdaptiveEngine as Engine;"),
            "generated/plugin_impl.rs 丢失自适应 Engine 导入；重新生成后需重新应用"
        );
    }

    #[test]
    fn heater_processes_samples() {
        // 电路侧冒烟：48 kHz、单声道、1 秒正弦，输出必须是有限值。
        let mut heater = Heater::new(48_000.0);
        let mut energy = 0.0f64;
        for i in 0..48_000 {
            let x = (i as f64 * 440.0 * TAU / 48_000.0).sin() * 0.3;
            let y = heater.process(x);
            assert!(y.is_finite(), "电路输出非有限值 at {i}");
            energy += y * y;
        }
        assert!(energy > 0.0, "电路没有输出");
    }
}

#[cfg(test)]
mod gui_thread_smoke {
    use super::generated::params::PluginParams;
    use nih_plug::prelude::{GuiContext, ParamPtr, ParentWindowHandle, PluginApi, PluginState};
    use std::sync::Arc;
    use std::time::Duration;

    struct DummyContext;

    impl GuiContext for DummyContext {
        fn plugin_api(&self) -> PluginApi {
            PluginApi::Standalone
        }
        fn request_resize(&self) -> bool {
            false
        }
        unsafe fn raw_begin_set_parameter(&self, _param: ParamPtr) {}
        unsafe fn raw_set_parameter_normalized(&self, _param: ParamPtr, _normalized: f32) {}
        unsafe fn raw_end_set_parameter(&self, _param: ParamPtr) {}
        fn get_state(&self) -> PluginState {
            unimplemented!("not used by the GUI smoke test")
        }
        fn set_state(&self, _state: PluginState) {
            unimplemented!("not used by the GUI smoke test")
        }
    }

    /// 走完整的 `Editor` 适配层：spawn → 开窗 → drop guard → 关窗。
    #[test]
    #[ignore = "opens a real iced window"]
    fn editor_spawn_opens_and_closes() {
        let params = Arc::new(PluginParams::default());
        let editor = super::editor::make(params, Arc::new(std::sync::atomic::AtomicU32::new(0)))
            .expect("editor");
        assert_eq!(editor.size(), (1024, 640));

        let guard = editor.spawn(
            ParentWindowHandle::X11Window(0),
            Arc::new(DummyContext) as Arc<dyn GuiContext>,
        );
        std::thread::sleep(Duration::from_secs(2));
        drop(guard);
    }
}
