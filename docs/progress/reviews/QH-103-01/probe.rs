//! 仅复制到被测提交的临时副本。测试按 input 和生成参数重建，不使用样例预期。
mod support;
use quantum_engine::domain::{
    TimedId,
    spec::{Coordinate, Window},
};
use quantum_engine::science::{AnalysisManifest, Binding, Environment, Frequency, SweepInput};
use serde_json::{Value, json};
use support::{mixed, mixed_document, readout, readout_document};

fn freeze(mut s: SweepInput) -> AnalysisManifest {
    s.captures.swap(0, 1);
    s.order_imports().unwrap();
    AnalysisManifest::freeze(
        s,
        &[
            ("B", "R3"),
            ("B", "R2"),
            ("B", "R1"),
            ("A", "R3"),
            ("A", "R2"),
            ("A", "R1"),
        ],
        Environment {
            implementation_version: "independent".into(),
            implementation_sha256: [42; 32],
            numeric_environment: "offline".into(),
        },
    )
    .unwrap()
}

#[test]
fn export_coordinates_without_answers_or_index_windows() {
    let input = mixed_document()["input"].take();
    let mut cases = vec![("mixed", mixed(&json!({"input":input}), None))];
    let mut doc = readout_document();
    doc.as_object_mut().unwrap().remove("expected_if_change_hz");
    doc.as_object_mut().unwrap().remove("common_expectations");
    for c in doc["cases"].as_array_mut().unwrap() {
        c.as_object_mut().unwrap().remove("expected");
    }
    for case in ["full", "missing_lo_value", "missing_frequency_mapping"] {
        cases.push((case, readout(&doc, case)));
    }
    let mut out = json!({});
    for (name, mut data) in cases {
        data.spec.window = Window {
            coordinate: Coordinate::IfHz,
            range: 20_000_000..80_000_000,
        };
        let m = freeze(data);
        let r = m.references();
        out[name]["available"] = json!(
            r.requests
                .iter()
                .map(|q| q.can_compare())
                .collect::<Vec<_>>()
        );
        for batch in &m.input().captures {
            for trace in &batch.channels {
                let c = r.channel(&batch.id, &trace.id).unwrap();
                let axis = trace.axis.raw_hz();
                let rf: Vec<_> = (0..axis.len()).map(|i| c.rf_at(i).ok()).collect();
                out[name][&batch.id][&trace.id] = json!({"axis":axis,"rf":rf});
            }
        }
    }
    std::fs::write("coordinates.json", serde_json::to_vec(&out).unwrap()).unwrap();
}

#[test]
fn exact_decimal_vectors() {
    let cases: Vec<(String, String, Value)> =
        serde_json::from_slice(&std::fs::read("decimal.json").unwrap()).unwrap();
    for (value, unit, expected) in cases {
        let got = match Frequency::parse(&value, &unit) {
            Ok(x) => json!(x.hz),
            Err(reason) => json!(format!("{reason:?}")),
        };
        assert_eq!(got, expected, "{value} {unit}");
    }
}

#[test]
fn every_second_around_capture_is_half_open() {
    let mut s = mixed(&mixed_document(), None);
    let stamp = |n: usize| format!("2026-12-02T09:{:02}:{:02}+08:00", n / 60, n % 60);
    for second in 0..=61 {
        let at = if second == 0 {
            "2026-12-02T08:59:59+08:00".to_string()
        } else {
            stamp(second - 1)
        };
        s.captures[1].source.as_mut().unwrap().lo_at = Some(at);
        let m = freeze(s.clone());
        let r = m.references();
        let inside = (1..=60).contains(&second);
        assert_eq!(r.requests[1].can_compare(), inside);
        assert_eq!(r.requests[3].can_compare(), inside);
    }
    for n in 1..60 {
        s.captures[1].channels[0].device_history = vec![
            TimedId {
                id: "d1".into(),
                interval: [stamp(n), stamp(60)],
            },
            TimedId {
                id: "d1".into(),
                interval: [stamp(0), stamp(n)],
            },
        ];
        let m = freeze(s.clone());
        assert_eq!(
            m.references().channel("B", "R1").unwrap().device,
            Binding::Matched("d1")
        );
        s.captures[1].channels[0].device_history[0].interval[0] = stamp(n - 1);
        let m = freeze(s.clone());
        assert!(matches!(
            m.references().channel("B", "R1").unwrap().device,
            Binding::Ambiguous(_)
        ));
    }
    println!("62 timestamps, 59 adjacent and 59 overlapping histories");
}
