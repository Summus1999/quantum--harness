//! 集成测试的两种输入适配器。JSON 文档、答案、变体和生成参数均留在这里。
use quantum_engine::domain::{Capture, Channel, Conditions, Samples};
use quantum_engine::science::{Quantity, SweepInput};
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
    window: Window,
}

#[derive(Deserialize)]
#[serde(tag = "quantity", rename_all = "snake_case")]
enum Request {
    RfDipChange { channels: [String; 1] },
    RfSpacingChange { channels: [String; 2] },
}

#[derive(Deserialize)]
struct Window {
    coordinate: String,
    start: usize,
    end_exclusive: usize,
}

#[derive(Deserialize)]
struct Context {
    chip_id: String,
    cooldown_id: String,
    lo_constant_within_capture: bool,
    sideband: Option<String>,
}

fn assemble(
    spec: Spec,
    context: Context,
    shared_lo: Option<bool>,
    captures: [Capture; 2],
) -> SweepInput {
    assert_eq!(spec.difference, "B-A");
    assert_eq!(spec.window.coordinate, "index");
    assert_eq!(
        spec.batch_order.each_ref(),
        captures.each_ref().map(|c| &c.id)
    );
    let requested_quantities = spec
        .requested_quantities
        .into_iter()
        .map(|request| match request {
            Request::RfDipChange { channels: [id] } => Quantity::RfDipChange(id),
            Request::RfSpacingChange { channels } => Quantity::RfSpacingChange(channels),
        })
        .collect();
    SweepInput {
        chip_id: context.chip_id,
        cooldown_id: context.cooldown_id,
        shared_lo_confirmed: shared_lo,
        lo_constant_within_capture: context.lo_constant_within_capture,
        sideband: context.sideband,
        captures,
        index_window: spec.window.start..spec.window.end_exclusive,
        requested_quantities,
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
    decode_mixed(input)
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
    shared_lo_group: String,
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
    lo: Readback,
    conditions: Settings,
    channels: Vec<RawChannel>,
}

#[derive(Deserialize)]
struct Readback {
    readback_hz: Option<i64>,
}

#[derive(Deserialize)]
struct Settings {
    readout_power_dbm: i32,
    reference_plane: String,
    bias_mv: Option<i32>,
}

#[derive(Deserialize)]
struct RawChannel {
    channel_id: String,
    device_candidates: Vec<String>,
    #[serde(rename = "I")]
    i: Vec<i16>,
    #[serde(rename = "Q")]
    q: Vec<i16>,
}

fn decode_mixed(input: Value) -> SweepInput {
    let MixedInput {
        analysis_spec,
        shared_context: raw,
        captures,
    } = serde_json::from_value(input).unwrap();
    assert_eq!(raw.dtype, "int16");
    assert_eq!(raw.axis, "unsigned_if");
    assert_eq!(raw.unit, "Hz");
    assert_eq!(raw.offset, 0);
    assert_eq!(raw.preprocessing, "none");

    let batches = captures.map(|batch| Capture {
        id: batch.capture_id,
        lo_readback_hz: batch.lo.readback_hz,
        conditions: Some(Conditions {
            readout_power_dbm: batch.conditions.readout_power_dbm,
            reference_plane: batch.conditions.reference_plane,
            bias_mv: batch.conditions.bias_mv,
        }),
        channels: batch
            .channels
            .into_iter()
            .map(|trace| Channel {
                if_hz: raw.axes_hz[&trace.channel_id].clone(),
                id: trace.channel_id,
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
    assemble(
        analysis_spec,
        raw.context,
        Some(!raw.shared_lo_group.is_empty()),
        batches,
    )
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
    fn channel(&self, id: &str, center: i64) -> Channel {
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
            device_candidates: Vec::new(),
            if_hz,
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
    let context: ReadoutContext = serde_json::from_value(source["context"].take()).unwrap();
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

    let captures = spec.batch_order.each_ref().map(|id| {
        let batch = &batches[id];
        Capture {
            id: id.clone(),
            lo_readback_hz: batch.lo_readback_hz,
            conditions: None,
            channels: context
                .resonators
                .iter()
                .map(|name| generator.channel(name, batch.center_if_hz[name]))
                .collect(),
        }
    });
    assemble(spec, context.context, context.shared_lo_confirmed, captures)
}
