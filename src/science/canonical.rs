//! SPEC-01 规格 v1、清单 v2。字段按下列固定顺序编码，集合有长度，整数大端，缺失有独立标签。
//! 大数组在原始顺序上流式摘要，不把整份 I/Q 复制到清单。更改格式时须升级域标识。

use super::{Environment, SweepInput};
use crate::domain::spec::{AnalysisSpec, Coordinate, Quantity, Window};
use crate::domain::{Capture, Channel, Samples};
use sha2::{Digest, Sha256};

pub(super) fn digest(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

struct Encoder(Vec<u8>);

impl Encoder {
    fn new(domain: &str) -> Self {
        let mut e = Self(Vec::new());
        e.text(domain);
        e
    }

    fn length(&mut self, tag: u8, n: usize) {
        self.0.push(tag);
        self.0.extend((n as u64).to_be_bytes());
    }

    fn text(&mut self, s: &str) {
        self.length(b's', s.len());
        self.0.extend(s.as_bytes());
    }

    fn strings(&mut self, items: &[String]) {
        self.length(b'a', items.len());
        for item in items {
            self.text(item);
        }
    }

    fn integer(&mut self, value: i64) {
        self.0.push(b'i');
        self.0.extend(value.to_be_bytes());
    }

    fn boolean(&mut self, value: bool) {
        self.0.push(if value { b't' } else { b'f' });
    }

    fn hash(&mut self, digest: &[u8; 32]) {
        self.0.push(b'h');
        self.0.extend(digest);
    }

    fn optional<T>(&mut self, value: Option<T>, write: impl FnOnce(&mut Self, T)) {
        if let Some(value) = value {
            self.0.push(b'+');
            write(self, value);
        } else {
            self.0.push(b'-');
        }
    }

    fn window(&mut self, window: &Window) {
        self.text(match window.coordinate {
            Coordinate::Index => "index",
            Coordinate::IfHz => "if_hz",
            Coordinate::RfHz => "rf_hz",
        });
        self.integer(window.range.start);
        self.integer(window.range.end);
    }

    fn capture(&mut self, batch: &Capture) {
        self.text(&batch.id);
        self.optional(batch.source.as_ref(), |e, source| {
            e.text(&source.dataset_id);
            e.text(&source.source_ref);
            e.text(&source.config_revision);
            e.text(&source.binding_revision);
            e.text(&source.path_revision);
            e.strings(&source.interval_utc);
            e.optional(source.lo_at.as_deref(), Self::text);
            e.optional(source.lo_source_ref.as_deref(), Self::text);
            e.optional(source.conditions_source_ref.as_deref(), Self::text);
        });
        self.optional(batch.lo_readback_hz, Self::integer);
        self.optional(batch.conditions.as_ref(), |e, c| {
            e.optional(c.readout_power_dbm.map(i64::from), Self::integer);
            e.optional(c.reference_plane.as_deref(), Self::text);
            e.optional(c.bias_mv.map(i64::from), Self::integer);
        });
        self.length(b'a', batch.channels.len());
        for channel in &batch.channels {
            self.text(&channel.id);
            self.optional(channel.port.as_deref(), Self::text);
            self.strings(&channel.device_candidates);
            self.length(b'n', channel.if_hz.len());
            if let Samples::Int16 {
                scale_i, scale_q, ..
            } = &channel.samples
            {
                self.text("int16-iq");
                self.text(scale_i);
                self.text(scale_q);
            } else {
                self.text("complex-f64");
            }
            self.hash(&content_digest(channel));
        }
    }
}

// 仅对已经过 point_count 核实的等长内联数组调用。保留原始浮点位型与掩码。
fn content_digest(channel: &Channel) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(b"qh/if-hz-mask-iq/v1");
    h.update((channel.if_hz.len() as u64).to_be_bytes());
    for hz in &channel.if_hz {
        h.update(hz.to_be_bytes());
    }
    for &valid in &channel.valid_mask {
        h.update([u8::from(valid)]);
    }
    match &channel.samples {
        Samples::Int16 { i, q, .. } => {
            h.update(b"i16");
            for code in i.iter().chain(q) {
                h.update(code.to_be_bytes());
            }
        }
        Samples::Complex64(points) => {
            h.update(b"f64");
            for component in points.iter().flatten() {
                h.update(component.to_be_bytes());
            }
        }
    }
    h.finalize().into()
}

pub(super) fn spec(spec: &AnalysisSpec) -> Vec<u8> {
    let mut e = Encoder::new("qh/spec/v1");
    e.strings(&spec.batch_order);
    e.text(&spec.difference);
    e.length(b'a', spec.requested_quantities.len());
    for item in &spec.requested_quantities {
        e.text(match item {
            Quantity::RfDipChange(_) => "rf_dip_change",
            Quantity::RfSpacingChange(_) => "rf_spacing_change",
        });
        e.strings(item.channels());
    }
    e.window(&spec.window);
    e.length(b'a', spec.window_overrides.len());
    for item in &spec.window_overrides {
        e.text(&item.capture_id);
        e.text(&item.channel_id);
        e.window(&item.window);
    }
    e.text(&spec.algorithm_version);
    e.length(b'm', spec.parameters.len());
    for (name, value) in &spec.parameters {
        e.text(name);
        e.text(value);
    }
    e.text(&spec.numeric_policy_version);
    e.text(&spec.quality_version);
    e.text(&spec.condition_rule_version);
    e.text(&spec.evidence_rule_version);
    e.0
}

pub(super) fn manifest(spec: &[u8], input: &SweepInput, environment: &Environment) -> Vec<u8> {
    let mut e = Encoder::new("qh/manifest/v2");
    e.length(b'b', spec.len());
    e.0.extend(spec);
    e.text(&environment.implementation_version);
    e.hash(&environment.implementation_sha256);
    e.text(&environment.numeric_environment);
    e.optional(input.lab_id.as_deref(), Encoder::text);
    e.text(&input.chip_id);
    e.optional(input.mount_id.as_deref(), Encoder::text);
    e.text(&input.cooldown_id);
    e.text(&input.namespace);
    e.optional(input.clock_id.as_deref(), Encoder::text);
    e.optional(input.condition_scope.as_deref(), Encoder::text);
    e.optional(input.shared_lo_group.as_deref(), Encoder::text);
    e.optional(input.shared_lo_confirmed, Encoder::boolean);
    e.optional(input.lo_constant_within_capture, Encoder::boolean);
    e.optional(input.sideband.as_deref(), Encoder::text);
    e.optional(input.mixing_stages.map(i64::from), Encoder::integer);
    e.text(&input.decoder_version);
    e.length(b'a', input.captures.len());
    for batch in &input.captures {
        e.capture(batch);
    }
    e.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_rule_version_participates_in_the_spec_digest() {
        // 在编码层逐字段扰动，不在生产登记表里开放不存在的规则。
        let base = AnalysisSpec {
            batch_order: ["left".into(), "right".into()],
            difference: "B-A".into(),
            requested_quantities: vec![Quantity::RfDipChange("r".into())],
            window: Window {
                coordinate: Coordinate::Index,
                range: 0..5,
            },
            window_overrides: vec![],
            algorithm_version: "grid-min-v1".into(),
            parameters: Default::default(),
            numeric_policy_version: "iq-order-v2".into(),
            quality_version: "single-dip-v1".into(),
            condition_rule_version: "readout-conditions-v1".into(),
            evidence_rule_version: "pairwise-v2".into(),
        };
        let original = digest(&spec(&base));
        for changed in [
            AnalysisSpec {
                numeric_policy_version: "next".into(),
                ..base.clone()
            },
            AnalysisSpec {
                quality_version: "next".into(),
                ..base.clone()
            },
            AnalysisSpec {
                condition_rule_version: "next".into(),
                ..base.clone()
            },
            AnalysisSpec {
                evidence_rule_version: "next".into(),
                ..base
            },
        ] {
            assert_ne!(digest(&spec(&changed)), original);
        }
    }
}
