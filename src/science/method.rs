//! P0 只允许引擎内置方法。登记的是受理合同，数值执行由 M08.4 单独实现。

use super::AnalysisError;
use crate::domain::spec::{AnalysisSpec, Coordinate};

#[derive(Debug)]
pub struct Method {
    pub algorithm_version: &'static str,
    pub experiment: &'static str,
    pub data: &'static str,
    pub coordinates: &'static [Coordinate],
    pub cache_dependencies: &'static [(&'static str, &'static str)],
    pub quality_statistics: &'static [&'static str],
    pub numeric_policy_version: &'static str,
    pub quality_version: &'static str,
    pub condition_rule_version: &'static str,
    pub evidence_rule_version: &'static str,
}

pub static GRID_MIN_V1: Method = Method {
    algorithm_version: "grid-min-v1",
    experiment: "single-dip readout sweep",
    data: "1D increasing Hz, complex response (1), int16 I/Q or complex f64",
    coordinates: &[Coordinate::Index, Coordinate::IfHz, Coordinate::RfHz],
    cache_dependencies: &[
        (
            "decode",
            "source, dataset, layout, decoder, scale, axes, mask",
        ),
        ("window", "axis, bounds, selection rule, mapping"),
        (
            "feature",
            "decode, window, ordered indices, method, numeric policy, environment",
        ),
        ("rf", "feature, port, mapping, LO readback"),
        (
            "spacing",
            "ordered pair, features, shared reference, path, batch order",
        ),
        (
            "claim",
            "ordered requests, results, quality, conditions, evidence rules",
        ),
    ],
    quality_statistics: &[
        "minimum",
        "runner_up",
        "bounds",
        "tie_count",
        "valid_count",
        "original_indices",
        "anomalies",
        "comparison_path",
    ],
    numeric_policy_version: "iq-order-v2",
    quality_version: "single-dip-v1",
    condition_rule_version: "readout-conditions-v1",
    evidence_rule_version: "pairwise-v2",
};

pub(super) fn resolve(spec: &AnalysisSpec) -> Result<&'static Method, AnalysisError> {
    let method = &GRID_MIN_V1;
    if spec.algorithm_version != method.algorithm_version {
        return Err(AnalysisError::UnknownMethod(spec.algorithm_version.clone()));
    }
    // v1 的参数域只有 {}，没有可隐式补入的默认值或可调质量阈值。
    if let Some(name) = spec.parameters.keys().next() {
        return Err(AnalysisError::UnknownParameter(name.clone()));
    }
    for (field, requested, registered) in [
        (
            "numeric_policy_version",
            &spec.numeric_policy_version,
            method.numeric_policy_version,
        ),
        (
            "quality_version",
            &spec.quality_version,
            method.quality_version,
        ),
        (
            "condition_rule_version",
            &spec.condition_rule_version,
            method.condition_rule_version,
        ),
        (
            "evidence_rule_version",
            &spec.evidence_rule_version,
            method.evidence_rule_version,
        ),
    ] {
        if requested != registered {
            return Err(AnalysisError::UnknownRule {
                field,
                version: requested.clone(),
            });
        }
    }
    Ok(method)
}
