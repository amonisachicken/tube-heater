// SPDX-License-Identifier: GPL-3.0-or-later

//! 确认插件对外可见的自适应过采样策略与宿主延迟契约。

use tube_heater::adaptive::AdaptiveEngine;
use tube_heater_circuit::Heater;

#[test]
fn sample_rate_policy() {
    for fs in [44_100.0, 48_000.0] {
        assert_eq!(AdaptiveEngine::<Heater>::new(fs).oversampling(), 4);
    }
    for fs in [88_200.0, 96_000.0, 192_000.0] {
        assert_eq!(AdaptiveEngine::<Heater>::new(fs).oversampling(), 2);
    }
    assert_eq!(AdaptiveEngine::<Heater>::latency_samples(), 15);
}
