//! 集成测试的两种输入适配器。JSON 文档、答案、变体和生成参数均留在这里。
use quantum_engine::domain::spec::{AnalysisSpec, Window, WindowOverride};
use quantum_engine::domain::{
    Acquisition, Capture, CaptureScope, CaptureSource, Channel, Conditions, FrequencyAxis, Samples,
};
use quantum_engine::science::{AnalysisError, Quantity, SweepInput};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

pub fn mixed_document() -> Value {
    serde_json::from_str(include_str!(
        "../../docs/design/examples/mixed-evidence.json"
    ))
    .unwrap()
}

pub fn readout_document() -> Value {
    serde_json::from_str(include_str!(
        "../../docs/design/examples/readout-comparison.json"
    ))
    .unwrap()
}

#[derive(Deserialize)]
struct Spec {
    batch_order: [String; 2],
    difference: String,
    requested_quantities: Vec<Request>,
    window: RawWindow,
    #[serde(default)]
    window_overrides: Vec<Override>,
    algorithm_version: String,
    parameters: BTreeMap<String, Value>,
    numeric_policy_version: String,
    quality_version: String,
    condition_rule_version: String,
    evidence_rule_version: String,
}

#[derive(Deserialize)]
struct Request {
    quantity: String,
    channels: Vec<String>,
}

#[derive(Deserialize)]
struct RawWindow {
    coordinate: Option<String>,
    start: i64,
    end_exclusive: i64,
}

impl RawWindow {
    fn parse(self, override_index: Option<usize>) -> Result<Window, AnalysisError> {
        Window::parse(self.coordinate.as_deref(), self.start..self.end_exclusive).map_err(
            |reason| AnalysisError::Window {
                override_index,
                reason,
            },
        )
    }
}

#[derive(Deserialize)]
struct Override {
    capture_id: String,
    channel_id: String,
    window: RawWindow,
}

impl Spec {
    fn parse(self) -> Result<AnalysisSpec, AnalysisError> {
        let requested_quantities = self
            .requested_quantities
            .into_iter()
            .enumerate()
            .map(|(index, request)| {
                Quantity::parse(&request.quantity, request.channels)
                    .map_err(|reason| AnalysisError::Quantity { index, reason })
            })
            .collect::<Result<_, _>>()?;
        let mut window_overrides = Vec::new();
        for (index, item) in self.window_overrides.into_iter().enumerate() {
            window_overrides.push(WindowOverride {
                capture_id: item.capture_id,
                channel_id: item.channel_id,
                window: item.window.parse(Some(index))?,
            });
        }
        Ok(AnalysisSpec {
            batch_order: self.batch_order,
            difference: self.difference,
            requested_quantities,
            window: self.window.parse(None)?,
            window_overrides,
            algorithm_version: self.algorithm_version,
            parameters: self
                .parameters
                .into_iter()
                .map(|(k, v)| (k, v.to_string()))
                .collect(),
            numeric_policy_version: self.numeric_policy_version,
            quality_version: self.quality_version,
            condition_rule_version: self.condition_rule_version,
            evidence_rule_version: self.evidence_rule_version,
        })
    }
}

#[derive(Deserialize)]
struct Context {
    lab_id: Option<String>,
    chip_id: String,
    mount_id: Option<String>,
    cooldown_id: String,
    #[serde(alias = "readout_line_id")]
    namespace: String,
    clock_id: Option<String>,
    condition_scope: Option<String>,
    shared_lo_group: Option<String>,
    lo_constant_within_capture: Option<bool>,
    sideband: Option<String>,
    mixing_stages: Option<u32>,
}

impl Context {
    fn scope(&self) -> CaptureScope {
        CaptureScope {
            lab_id: self.lab_id.clone(),
            chip_id: self.chip_id.clone(),
            mount_id: self.mount_id.clone(),
            cooldown_id: self.cooldown_id.clone(),
            namespace: self.namespace.clone(),
            clock_id: self.clock_id.clone(),
        }
    }
}

fn assemble(
    spec: AnalysisSpec,
    context: Context,
    shared_lo: Option<bool>,
    decoder_version: String,
    captures: [Capture; 2],
) -> SweepInput {
    SweepInput {
        spec,
        condition_scope: context.condition_scope,
        shared_lo_group: context.shared_lo_group,
        shared_lo_confirmed: shared_lo,
        lo_constant_within_capture: context.lo_constant_within_capture,
        sideband: context.sideband,
        mixing_stages: context.mixing_stages,
        decoder_version,
        captures,
    }
}

// 每个替换路径相对于同一份 input，不能创建原例里不存在的字段。
pub fn mixed(doc: &Value, variant: Option<&str>) -> SweepInput {
    let mut input = doc["input"].clone();
    if let Some(name) = variant {
        let patch = doc["variants"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["name"] == name)
            .expect("unknown mixed variant");
        for (path, replacement) in patch["replace"].as_object().unwrap() {
            *input
                .pointer_mut(path)
                .unwrap_or_else(|| panic!("invalid replacement: {path}")) = replacement.clone();
        }
    }
    decode_mixed(input).unwrap()
}

#[derive(Deserialize)]
struct MixedInput {
    analysis_spec: Spec,
    shared_context: RawContext,
    captures: [RawBatch; 2],
}

#[derive(Deserialize)]
struct RawContext {
    #[serde(flatten)]
    context: Context,
    decoder_version: String,
    measurement: String,
    value_unit: String,
    axes_hz: BTreeMap<String, Vec<i64>>,
    valid_mask: Vec<bool>,
    scale: BTreeMap<String, String>,
    dtype: String,
    axis: String,
    unit: String,
    offset: i32,
    preprocessing: String,
}

#[derive(Deserialize)]
struct RawBatch {
    capture_id: String,
    dataset_id: String,
    source_ref: String,
    config_revision: String,
    binding_revision: String,
    path_revision: String,
    interval_utc: Option<[String; 2]>,
    lo: Option<Readback>,
    conditions: Option<Settings>,
    channels: Vec<RawChannel>,
}

#[derive(Deserialize)]
struct Readback {
    at: Option<String>,
    source_ref: Option<String>,
    readback_hz: Option<i64>,
}

#[derive(Deserialize)]
struct Settings {
    source_ref: Option<String>,
    readout_power_dbm: Option<i32>,
    reference_plane: Option<String>,
    bias_mv: Option<i32>,
}

#[derive(Deserialize)]
struct RawChannel {
    port: Option<String>,
    channel_id: String,
    device_candidates: Vec<String>,
    #[serde(rename = "I")]
    i: Vec<i16>,
    #[serde(rename = "Q")]
    q: Vec<i16>,
}

pub fn decode_mixed(input: Value) -> Result<SweepInput, AnalysisError> {
    let MixedInput {
        analysis_spec,
        shared_context: raw,
        captures,
    } = serde_json::from_value(input).unwrap();
    assert_eq!(raw.measurement, "complex_response");
    assert_eq!(raw.value_unit, "1");
    assert_eq!(raw.dtype, "int16");
    assert_eq!(raw.axis, "unsigned_if");
    assert_eq!(raw.unit, "Hz");
    assert_eq!(raw.offset, 0);
    assert_eq!(raw.preprocessing, "none");

    let batches = captures.map(|batch| Capture {
        id: batch.capture_id,
        scope: raw.context.scope(),
        source: Some(CaptureSource {
            dataset_id: batch.dataset_id,
            source_ref: batch.source_ref,
            config_revision: batch.config_revision,
            binding_revision: batch.binding_revision,
            path_revision: batch.path_revision,
            acquisition: batch
                .interval_utc
                .map_or(Acquisition::Missing, Acquisition::Recorded),
            lo_at: batch.lo.as_ref().and_then(|lo| lo.at.clone()),
            lo_source_ref: batch.lo.as_ref().and_then(|lo| lo.source_ref.clone()),
            conditions_source_ref: batch.conditions.as_ref().and_then(|c| c.source_ref.clone()),
        }),
        lo_readback_hz: batch.lo.and_then(|lo| lo.readback_hz),
        conditions: batch.conditions.map(|c| Conditions {
            readout_power_dbm: c.readout_power_dbm,
            reference_plane: c.reference_plane,
            bias_mv: c.bias_mv,
        }),
        channels: batch
            .channels
            .into_iter()
            .map(|trace| Channel {
                axis: FrequencyAxis::UnsignedIf(raw.axes_hz[&trace.channel_id].clone()),
                device_history: vec![],
                port_history: vec![],
                id: trace.channel_id,
                port: trace.port,
                lo_group: raw.context.shared_lo_group.clone(),
                device_candidates: trace.device_candidates,
                valid_mask: raw.valid_mask.clone(),
                samples: Samples::Int16 {
                    i: trace.i,
                    q: trace.q,
                    scale_i: raw.scale["I"].clone(),
                    scale_q: raw.scale["Q"].clone(),
                },
            })
            .collect(),
    });
    let shared_lo = raw.context.shared_lo_group.as_ref().map(|s| !s.is_empty());
    Ok(assemble(
        analysis_spec.parse()?,
        raw.context,
        shared_lo,
        raw.decoder_version,
        batches,
    ))
}

#[derive(Deserialize)]
struct Generator {
    model: String,
    depth: f64,
    linewidth_hz: f64,
    first_if_hz: BTreeMap<String, i64>,
    step_hz: i64,
    points_per_window: usize,
    noise: String,
}

#[derive(Deserialize)]
struct GeneratedBatch {
    lo_readback_hz: Option<i64>,
    center_if_hz: BTreeMap<String, i64>,
}

#[derive(Deserialize)]
struct ReadoutContext {
    #[serde(flatten)]
    context: Context,
    shared_lo_confirmed: Option<bool>,
    resonators: Vec<String>,
    axis: String,
}

impl Generator {
    fn channel(&self, context: &Context, id: &str, center: i64) -> Channel {
        let if_hz: Vec<_> = (0..self.points_per_window)
            .map(|n| self.first_if_hz[id] + i64::try_from(n).unwrap() * self.step_hz)
            .collect();
        let response = if_hz
            .iter()
            .map(|frequency| {
                // 1 - depth / (1 + j x), x = 2 (IF - center) / linewidth.
                let x = 2.0 * (frequency - center) as f64 / self.linewidth_hz;
                let real_dip = self.depth / (1.0 + x * x);
                [1.0 - real_dip, real_dip * x]
            })
            .collect();
        Channel {
            id: id.to_owned(),
            port: Some(context.namespace.clone()),
            lo_group: context.shared_lo_group.clone(),
            device_candidates: vec![id.into()],
            device_history: vec![],
            port_history: vec![],
            axis: FrequencyAxis::UnsignedIf(if_hz),
            valid_mask: vec![true; self.points_per_window],
            samples: Samples::Complex64(response),
        }
    }
}

pub fn readout(doc: &Value, case_id: &str) -> SweepInput {
    let case = doc["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == case_id)
        .expect("unknown readout case");
    let mut source = serde_json::json!({"context": doc["context"], "captures": doc["captures"]});
    for path in case["omit"].as_array().unwrap() {
        let (parent, key) = path.as_str().unwrap().rsplit_once('.').unwrap();
        let pointer = format!("/{}", parent.replace('.', "/"));
        source
            .pointer_mut(&pointer)
            .unwrap()
            .as_object_mut()
            .unwrap()
            .remove(key)
            .expect("missing omission target");
    }
    let spec: Spec = serde_json::from_value(doc["analysis_spec"].clone()).unwrap();
    let mut context: ReadoutContext = serde_json::from_value(source["context"].take()).unwrap();
    let batches: BTreeMap<String, GeneratedBatch> =
        serde_json::from_value(source["captures"].take()).unwrap();
    let generator: Generator = serde_json::from_value(doc["generator"].clone()).unwrap();
    assert_eq!(context.axis, "unsigned_if_hz");
    assert_eq!(
        generator.model,
        "1 - depth / (1 + 2j * (if_hz - center_if_hz) / linewidth_hz)"
    );
    assert_eq!(generator.noise, "none");
    assert!(generator.linewidth_hz > 0.0);

    // 专题 00 第 2 节规定单级上边带模型。边带和共用关系仍取各变体的实际声明。
    // resonators 明确列出仿真对象，readout_line_id 是模型的读出线。
    context.context.mixing_stages.get_or_insert(1);
    if context.shared_lo_confirmed == Some(true) {
        context.context.shared_lo_group = Some(context.context.namespace.clone());
    }
    let revision = format!("simulation-v{}", doc["example_version"].as_u64().unwrap());
    let captures = spec.batch_order.each_ref().map(|id| {
        let batch = &batches[id];
        Capture {
            id: id.clone(),
            scope: context.context.scope(),
            source: Some(CaptureSource {
                dataset_id: format!("generated-{id}"),
                source_ref: format!("{revision}/{id}"),
                config_revision: revision.clone(),
                binding_revision: revision.clone(),
                path_revision: revision.clone(),
                acquisition: Acquisition::Simulation,
                lo_at: None,
                lo_source_ref: None,
                conditions_source_ref: None,
            }),
            lo_readback_hz: batch.lo_readback_hz,
            conditions: None,
            channels: context
                .resonators
                .iter()
                .map(|name| generator.channel(&context.context, name, batch.center_if_hz[name]))
                .collect(),
        }
    });
    assemble(
        spec.parse().unwrap(),
        context.context,
        context.shared_lo_confirmed,
        "complex-f64-v1".into(),
        captures,
    )
}
