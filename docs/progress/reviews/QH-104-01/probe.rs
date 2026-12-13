//! 在临时检出中调用公开接口，导出观测数据。判定由外部独立对照程序完成。
mod support;
use quantum_engine::domain::{BoundedIq, Interval, Samples};
use quantum_engine::science::grid_min::Comparison;
use quantum_engine::science::{AnalysisManifest, Environment, SweepInput};
use serde_json::{Value, json};
use support::{mixed, mixed_document, readout, readout_document};

fn observe(input: SweepInput, batch: &str, channel: &str) -> Value {
    let grants = [
        ("A", "R1"),
        ("A", "R2"),
        ("A", "R3"),
        ("B", "R1"),
        ("B", "R2"),
        ("B", "R3"),
    ];
    let frozen = AnalysisManifest::freeze(
        input,
        &grants,
        Environment {
            implementation_version: "independent-probe".into(),
            implementation_sha256: [104; 32],
            numeric_environment: "binary64".into(),
        },
    )
    .unwrap();
    let r = frozen.grid_min(batch, channel).unwrap();
    let stats = r.statistics.unwrap();
    let pair = |v: Interval| [v.lower, v.upper];
    let scores = match stats.comparison {
        Comparison::Integer { minimum, runner_up } => json!([minimum, runner_up]),
        Comparison::Bounded { minimum, runner_up } => json!([pair(minimum), pair(runner_up)]),
    };
    let candidates: Vec<_> = stats
        .candidates
        .into_iter()
        .map(|c| (c.index, pair(c.power)))
        .collect();
    let codes: Vec<_> = r.diagnostics.iter().map(|d| d.code.as_str()).collect();
    json!({"dip":r.dip.map(|d|d.index),"scores":scores,"candidates":candidates,"codes":codes,
           "ties":stats.tie_count,"count":r.valid_count})
}

#[test]
fn export_results() {
    let rows: Vec<Value> = serde_json::from_slice(&std::fs::read("vectors.json").unwrap()).unwrap();
    let mut doc = mixed_document();
    doc.as_object_mut().unwrap().remove("expected");
    doc.as_object_mut().unwrap().remove("variants");
    let mut input = mixed(&doc, None);
    let mut out = Vec::new();
    for row in rows {
        input.captures[1].channels[1].samples = if row["kind"] == "int" {
            Samples::Int16 {
                i: serde_json::from_value(row["i"].clone()).unwrap(),
                q: serde_json::from_value(row["q"].clone()).unwrap(),
                scale_i: row["si"].as_str().unwrap().into(),
                scale_q: row["sq"].as_str().unwrap().into(),
            }
        } else {
            let bounds: Vec<[[u64; 2]; 2]> = serde_json::from_value(row["bits"].clone()).unwrap();
            Samples::BoundedComplex64(
                bounds
                    .into_iter()
                    .map(|iq| {
                        let limits = iq.map(|[a, b]| Interval {
                            lower: f64::from_bits(a),
                            upper: f64::from_bits(b),
                        });
                        BoundedIq {
                            value: limits.map(|x| x.lower),
                            bounds: Some(limits),
                        }
                    })
                    .collect(),
            )
        };
        out.push(observe(input.clone(), "B", "R2"));
    }
    // 用缺少生成预期的原始仿真响应，导出存储位型供逐点核对。
    let mut doc = readout_document();
    doc.as_object_mut().unwrap().remove("expected_if_change_hz");
    doc.as_object_mut().unwrap().remove("common_expectations");
    for c in doc["cases"].as_array_mut().unwrap() {
        c.as_object_mut().unwrap().remove("expected");
    }
    let s = readout(&doc, "full");
    for capture in &s.captures {
        for trace in &capture.channels {
            let Samples::Complex64(points) = &trace.samples else {
                panic!()
            };
            let mut row = observe(s.clone(), &capture.id, &trace.id);
            row["samples"] = json!(points);
            out.push(row);
        }
    }
    std::fs::write("observed.json", serde_json::to_vec(&out).unwrap()).unwrap();
}
