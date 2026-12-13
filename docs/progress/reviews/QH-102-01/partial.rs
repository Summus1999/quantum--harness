//! 在独立源码副本的 tests/ 下复跑，分别删除一项证据，不读取 expected。
mod support;
use quantum_engine::science::{AnalysisManifest, Environment};

fn remove_fact(object: &str, field: &str) {
    let mut input = support::mixed_document()["input"].take();
    let record = input.pointer_mut(object).unwrap().as_object_mut().unwrap();
    record.remove(field).unwrap();
    let sweep = support::decode_mixed(input).unwrap();
    let manifest = AnalysisManifest::freeze(
        sweep,
        &[
            ("A", "R1"),
            ("A", "R2"),
            ("A", "R3"),
            ("B", "R1"),
            ("B", "R2"),
            ("B", "R3"),
        ],
        Environment {
            implementation_version: "review".into(),
            implementation_sha256: [42; 32],
            numeric_environment: "review".into(),
        },
    )
    .unwrap();
    assert_eq!(manifest.input().spec.requested_quantities.len(), 5);
    assert_eq!(
        manifest.input().captures[1]
            .conditions
            .as_ref()
            .unwrap()
            .bias_mv,
        Some(120)
    );
}

#[test]
fn missing_power() {
    remove_fact("/captures/1/conditions", "readout_power_dbm");
}
#[test]
fn missing_plane() {
    remove_fact("/captures/1/conditions", "reference_plane");
}
#[test]
fn missing_stability() {
    remove_fact("/shared_context", "lo_constant_within_capture");
}
