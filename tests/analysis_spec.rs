mod support;

use quantum_engine::domain::Samples;
use quantum_engine::domain::spec::{Coordinate, Quantity, QuantityError, Window, WindowError};
use quantum_engine::science::{
    AnalysisError as Error, AnalysisManifest, Environment, ShapeError, SweepInput,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use support::{decode_mixed, mixed, mixed_document, readout, readout_document};

const GRANTS: &[(&str, &str)] = &[
    ("A", "R1"),
    ("A", "R2"),
    ("A", "R3"),
    ("B", "R1"),
    ("B", "R2"),
    ("B", "R3"),
];

fn environment() -> Environment {
    // 测试构建绑定实际登记源码。此处没有数值执行器。
    Environment {
        implementation_version: env!("CARGO_PKG_VERSION").into(),
        implementation_sha256: Sha256::digest(include_bytes!("../src/science/method.rs")).into(),
        numeric_environment: "synthetic-iq-v1".into(),
    }
}

fn freeze(input: SweepInput) -> AnalysisManifest {
    AnalysisManifest::freeze(input, GRANTS, environment()).unwrap()
}

fn original() -> SweepInput {
    mixed(&mixed_document(), None)
}

fn reject(input: SweepInput, grants: &[(&str, &str)], expected: Error) {
    let error = AnalysisManifest::freeze(input, grants, environment()).unwrap_err();
    assert_eq!(error, expected);
    println!("rejected {error}");
}

fn reject_field(path: &str, replacement: Value, expected: Error) {
    let mut input = mixed_document()["input"].take();
    *input.pointer_mut(path).unwrap() = replacement;
    let error = decode_mixed(input)
        .and_then(|input| AnalysisManifest::freeze(input, GRANTS, environment()))
        .unwrap_err();
    assert_eq!(error, expected, "{path}");
    println!("rejected {path} {error}");
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut result = String::new();
    for b in bytes {
        write!(result, "{b:02x}").unwrap();
    }
    result
}

#[test]
fn five_ordered_questions_and_ambiguous_evidence_survive_freezing() {
    let frozen = freeze(original());
    let spec = &frozen.input().spec;
    assert_eq!(spec.batch_order, ["A", "B"]);
    assert_eq!(spec.difference, "B-A");
    assert_eq!(
        spec.requested_quantities,
        [
            Quantity::RfDipChange("R1".into()),
            Quantity::RfDipChange("R2".into()),
            Quantity::RfDipChange("R3".into()),
            Quantity::RfSpacingChange(["R2".into(), "R1".into()]),
            Quantity::RfSpacingChange(["R2".into(), "R3".into()]),
        ]
    );
    assert_eq!(
        frozen.input().captures[1].channels[2].device_candidates,
        ["d3", "d4"]
    );
    assert_eq!(
        spec.window,
        Window {
            coordinate: Coordinate::Index,
            range: 0..7
        }
    );
    assert!(spec.window_overrides.is_empty());
    assert_eq!(frozen.method().algorithm_version, "grid-min-v1");
    assert_eq!(spec.algorithm_version, frozen.method().algorithm_version);
    assert!(spec.parameters.is_empty());
    assert_eq!(spec.numeric_policy_version, "iq-order-v2");
    assert_eq!(spec.quality_version, "single-dip-v1");
    assert_eq!(spec.condition_rule_version, "readout-conditions-v1");
    assert_eq!(spec.evidence_rule_version, "pairwise-v2");
    assert_eq!(frozen.environment(), &environment());
    println!("{spec:?}");
    println!("manifest-v2-hex {}", hex(frozen.canonical_bytes()));
}

#[test]
fn reversed_pair_changes_only_the_requested_direction_and_digests() {
    let base = freeze(original());
    let reverse = freeze(mixed(&mixed_document(), Some("reverse_pair")));
    let mut expected = base.input().clone();
    expected.spec.requested_quantities[3] = Quantity::RfSpacingChange(["R1".into(), "R2".into()]);
    assert_eq!(reverse.input(), &expected);
    // 独立按 v1 字段顺序和大端长度编码计算的协议向量。
    assert_eq!(
        hex(&base.spec_digest()),
        "e4e002ca45b2c1d802953712573724ff54c20e0860fd66513f73c10da4abe66b"
    );
    assert_eq!(
        hex(&reverse.spec_digest()),
        "79712fd16370d7c487e39a274521a622e9a68827184462cf5d1d583dbe1f3884"
    );
    assert_ne!(base.digest(), reverse.digest());
    for (name, m) in [("R2-R1", base), ("R1-R2", reverse)] {
        println!(
            "{name} spec={} manifest={}",
            hex(&m.spec_digest()),
            hex(&m.digest())
        );
    }
}

#[test]
fn both_directions_can_coexist_and_permutation_is_significant() {
    let mut input = original();
    input
        .spec
        .requested_quantities
        .push(Quantity::RfSpacingChange(["R1".into(), "R2".into()]));
    let both = freeze(input.clone());
    assert_eq!(both.input().spec.requested_quantities.len(), 6);
    input.spec.requested_quantities.swap(0, 1);
    let reordered = freeze(input);
    assert_ne!(both.spec_digest(), reordered.spec_digest());
    assert_ne!(both.digest(), reordered.digest());
}

#[test]
fn batches_must_be_distinct_and_rebound_before_swapping() {
    reject_field(
        "/analysis_spec/batch_order",
        json!(["A", "A"]),
        Error::BatchOrder,
    );
    reject_field(
        "/analysis_spec/batch_order",
        json!(["B", "A"]),
        Error::BatchOrder,
    );
    reject_field(
        "/analysis_spec/difference",
        json!("A-B"),
        Error::Difference("A-B".into()),
    );
    let mut input = original();
    input.spec.batch_order.swap(0, 1);
    input.captures.swap(0, 1);
    let ordered = freeze(input);
    assert_eq!(
        ordered.input().captures[0]
            .source
            .as_ref()
            .unwrap()
            .dataset_id,
        "sweep-B"
    );
    assert_ne!(ordered.spec_digest(), freeze(original()).spec_digest());
}

#[test]
fn empty_unknown_wrong_arity_and_duplicate_quantities_name_the_bad_slot() {
    use QuantityError::*;
    reject_field(
        "/analysis_spec/requested_quantities",
        json!([]),
        Error::EmptyRequests,
    );
    for (kind, channels, reason) in [
        ("drift", json!(["R2"]), Unknown("drift".into())),
        (
            "rf_dip_change",
            json!([]),
            ChannelCount {
                expected: 1,
                actual: 0,
            },
        ),
        (
            "rf_dip_change",
            json!(["R1", "R2"]),
            ChannelCount {
                expected: 1,
                actual: 2,
            },
        ),
        (
            "rf_spacing_change",
            json!(["R1"]),
            ChannelCount {
                expected: 2,
                actual: 1,
            },
        ),
        (
            "rf_spacing_change",
            json!(["R1", "R2", "R3"]),
            ChannelCount {
                expected: 2,
                actual: 3,
            },
        ),
        ("rf_spacing_change", json!(["R2", "R2"]), SameChannel),
        ("rf_dip_change", json!([" "]), EmptyChannel),
        ("rf_dip_change", json!(["R3"]), Duplicate { first: 2 }),
        (
            "rf_spacing_change",
            json!(["R2", "R1"]),
            Duplicate { first: 3 },
        ),
    ] {
        reject_field(
            "/analysis_spec/requested_quantities/4",
            json!({"quantity":kind,"channels":channels}),
            Error::Quantity { index: 4, reason },
        );
    }
}

#[test]
fn grants_are_per_capture_and_also_cover_materialized_traces() {
    let denied = || Error::Unauthorized {
        capture: "B".into(),
        channel: "R3".into(),
    };
    let mut input = original();
    reject(input.clone(), &GRANTS[..5], denied());
    input.spec.requested_quantities.truncate(1);
    reject(input.clone(), &GRANTS[..5], denied());
    input.captures[1].channels.pop();
    assert!(AnalysisManifest::freeze(input, &GRANTS[..5], environment()).is_ok());
    reject_field(
        "/analysis_spec/requested_quantities/3/channels",
        json!(["R1", "R9"]),
        Error::Unauthorized {
            capture: "A".into(),
            channel: "R9".into(),
        },
    );
}

#[test]
fn authorized_but_missing_observations_do_not_shift_subsequent_requests() {
    let mut input = original();
    let expected = input.spec.requested_quantities.clone();
    input.captures[1].channels.remove(1);
    input.captures[1].lo_readback_hz = None;
    let frozen = freeze(input);
    assert_eq!(frozen.input().spec.requested_quantities, expected);
    assert_eq!(frozen.window_for("B", "R2").unwrap().range, 0..7);
    assert_ne!(frozen.digest(), freeze(original()).digest());
}

#[test]
fn malformed_traces_and_ambiguous_channel_keys_are_rejected() {
    let mut input = original();
    let duplicate = input.captures[0].channels[1].clone();
    input.captures[0].channels.push(duplicate);
    reject(
        input,
        GRANTS,
        Error::DuplicateChannel {
            capture: "A".into(),
            channel: "R2".into(),
        },
    );
    let mut input = original();
    input.captures[1].channels[0].valid_mask.pop();
    reject(
        input,
        GRANTS,
        Error::Shape(ShapeError::InconsistentSamples {
            capture: 1,
            channel: 0,
        }),
    );
}

fn override_window(capture: &str, channel: &str, coordinate: Value, start: i64, end: i64) -> Value {
    json!({"capture_id":capture,"channel_id":channel,
        "window":{"coordinate":coordinate,"start":start,"end_exclusive":end}})
}

fn with_overrides(overrides: Vec<Value>) -> Result<AnalysisManifest, Error> {
    let mut input = mixed_document()["input"].take();
    input["captures"][1]["lo"] = Value::Null;
    input["analysis_spec"]["window_overrides"] = Value::Array(overrides);
    let mut sweep = decode_mixed(input)?;
    sweep.spec.requested_quantities = vec![Quantity::RfSpacingChange(["R2".into(), "R1".into()])];
    AnalysisManifest::freeze(sweep, GRANTS, environment())
}

#[test]
fn half_open_windows_use_only_the_exact_override_even_without_lo() {
    let a = override_window("A", "R2", json!("if_hz"), 47_000_000, 50_000_000);
    let b = override_window("B", "R2", json!("rf_hz"), 6_499_000_000, 6_501_000_000);
    let m = with_overrides(vec![a.clone(), b.clone()]).unwrap();
    assert_eq!(
        m.window_for("A", "R2").unwrap(),
        &Window {
            coordinate: Coordinate::IfHz,
            range: 47_000_000..50_000_000
        }
    );
    let rf = m.window_for("B", "R2").unwrap();
    assert_eq!(rf.coordinate, Coordinate::RfHz);
    assert!(rf.range.contains(&6_499_000_000));
    assert!(!rf.range.contains(&6_501_000_000));
    assert_eq!(m.input().captures[1].lo_readback_hz, None);
    assert_eq!(m.window_for("B", "R1").unwrap().range, 0..7);
    assert!(m.window_for("B", "R3").is_none());
    assert!(m.window_for("X", "R2").is_none());
    let other = with_overrides(vec![b, a]).unwrap();
    assert_ne!(m.spec_digest(), other.spec_digest());
    assert_eq!(m.window_for("A", "R2"), other.window_for("A", "R2"));
}

#[test]
fn invalid_coordinates_ranges_and_effective_index_bounds() {
    for (coordinate, start, end, reason) in [
        (
            "seconds",
            0,
            7,
            WindowError::Coordinate(Some("seconds".into())),
        ),
        ("index", -1, 7, WindowError::NegativeIndex),
        ("index", 1, 1, WindowError::EmptyOrReversed),
        ("rf_hz", 2, 1, WindowError::EmptyOrReversed),
    ] {
        reject_field(
            "/analysis_spec/window",
            json!({"coordinate":coordinate,"start":start,"end_exclusive":end}),
            Error::Window {
                override_index: None,
                reason,
            },
        );
    }
    let mut input = original();
    input.spec.window.range = 6..7;
    assert_eq!(freeze(input).window_for("B", "R2").unwrap().range, 6..7);
    let err = with_overrides(vec![override_window("B", "R2", json!("index"), 0, 8)]).unwrap_err();
    assert_eq!(
        err,
        Error::IndexOutOfBounds {
            capture: "B".into(),
            channel: "R2".into(),
            end: 8,
            length: 7
        }
    );
    println!("rejected {err}");
}

#[test]
fn duplicate_out_of_scope_and_untyped_overrides_are_rejected() {
    let item = override_window("B", "R2", json!("index"), 0, 6);
    let mut missing = item.clone();
    missing["window"]
        .as_object_mut()
        .unwrap()
        .remove("coordinate");
    for (other, reason) in [
        (item.clone(), WindowError::Duplicate { first: 0 }),
        (
            override_window("B", "R2", json!("if_hz"), 1, 2),
            WindowError::Duplicate { first: 0 },
        ),
        (
            override_window("C", "R2", json!("index"), 0, 7),
            WindowError::OutsideRequest,
        ),
        (
            override_window("A", "R3", json!("index"), 0, 7),
            WindowError::OutsideRequest,
        ),
        (missing, WindowError::Coordinate(None)),
        (
            override_window("A", "R2", json!("index"), 2, 2),
            WindowError::EmptyOrReversed,
        ),
    ] {
        let error = with_overrides(vec![item.clone(), other]).unwrap_err();
        assert_eq!(
            error,
            Error::Window {
                override_index: Some(1),
                reason
            }
        );
        println!("rejected {error}");
    }
}

#[test]
fn method_parameter_and_all_rule_versions_fail_closed() {
    reject_field(
        "/analysis_spec/algorithm_version",
        json!("grid-min-v2"),
        Error::UnknownMethod("grid-min-v2".into()),
    );
    reject_field(
        "/analysis_spec/parameters",
        json!({"smooth":0}),
        Error::UnknownParameter("smooth".into()),
    );
    for field in [
        "numeric_policy_version",
        "quality_version",
        "condition_rule_version",
        "evidence_rule_version",
    ] {
        reject_field(
            &format!("/analysis_spec/{field}"),
            json!("latest"),
            Error::UnknownRule {
                field,
                version: "latest".into(),
            },
        );
    }
    reject_field(
        "/captures/1/config_revision",
        json!(""),
        Error::MissingVersion {
            field: "config_revision",
            capture: Some("B".into()),
        },
    );
}

#[test]
fn rereading_and_changing_work_ids_or_answers_does_not_change_science() {
    let base = freeze(original());
    let mut doc = mixed_document();
    doc["expected"] = json!("not a result");
    doc["variants"][0]["expected_delta"] = Value::Null;
    for key in [
        "analysis_id",
        "task_id",
        "target_id",
        "compute_attempt_id",
        "generation",
        "purpose",
    ] {
        doc["input"][key] = json!("different");
    }
    doc["input"]["analysis_spec"]["window_overrides"] = json!([]);
    for _ in 0..4 {
        let doc = serde_json::from_str(&serde_json::to_string_pretty(&doc).unwrap()).unwrap();
        let same = freeze(mixed(&doc, None));
        assert_eq!(base.spec_digest(), same.spec_digest());
        assert_eq!(base.canonical_bytes(), same.canonical_bytes());
        assert_eq!(base.digest(), same.digest());
    }
    assert_eq!(
        freeze(mixed(&doc, Some("reverse_pair"))).digest(),
        freeze(mixed(&mixed_document(), Some("reverse_pair"))).digest()
    );
}

#[test]
fn changing_one_input_or_revision_affects_only_manifest_identity() {
    let base = freeze(original());
    for (path, replacement) in [
        ("/captures/0/dataset_id", json!("second")),
        ("/captures/1/source_ref", json!("another")),
        ("/captures/1/config_revision", json!("3")),
        ("/captures/0/binding_revision", json!("2")),
        ("/captures/0/path_revision", json!("2")),
        ("/captures/1/lo/source_ref", json!("other-source")),
        ("/captures/1/channels/1/port", json!("p4")),
        ("/captures/1/channels/2/device_candidates", json!(["d3"])),
        ("/captures/1/channels/1/Q/1", json!(-3)),
        ("/shared_context/decoder_version", json!("new-decoder")),
        ("/shared_context/scale/Q", json!("0.5")),
        ("/shared_context/axes_hz/R2/0", json!(46_999_999)),
        ("/shared_context/valid_mask/6", json!(false)),
        ("/shared_context/shared_lo_group", json!("lo-2")),
    ] {
        let mut input = mixed_document()["input"].take();
        *input.pointer_mut(path).unwrap() = replacement;
        let m = freeze(decode_mixed(input).unwrap());
        assert_eq!(base.spec_digest(), m.spec_digest(), "{path}");
        assert_ne!(base.digest(), m.digest(), "{path}");
    }
    let mut input = original();
    input.captures[1].channels.swap(0, 2);
    assert_ne!(base.digest(), freeze(input).digest());
    for env in [
        Environment {
            implementation_sha256: [1; 32],
            ..environment()
        },
        Environment {
            implementation_version: "0.1.1".into(),
            ..environment()
        },
        Environment {
            numeric_environment: "alternate".into(),
            ..environment()
        },
    ] {
        let m = AnalysisManifest::freeze(original(), GRANTS, env).unwrap();
        assert_eq!(m.spec_digest(), base.spec_digest());
        assert_ne!(m.digest(), base.digest());
    }
}

#[test]
fn missing_is_distinct_from_zero_for_bias_lo_and_shared_reference() {
    let mut absent = mixed(&mixed_document(), Some("bias_missing"));
    let mut zero = absent.clone();
    zero.captures[1].conditions.as_mut().unwrap().bias_mv = Some(0);
    let missing_bias = freeze(absent.clone());
    let zero_bias = freeze(zero);
    assert_ne!(missing_bias.digest(), zero_bias.digest());
    println!(
        "bias absent={} zero={}",
        hex(&missing_bias.digest()),
        hex(&zero_bias.digest())
    );
    absent.captures[1].lo_readback_hz = None;
    let mut zero = absent.clone();
    zero.captures[1].lo_readback_hz = Some(0);
    assert_ne!(freeze(absent.clone()).digest(), freeze(zero).digest());
    absent.shared_lo_confirmed = None;
    let mut no = absent.clone();
    no.shared_lo_confirmed = Some(false);
    assert_ne!(freeze(absent).digest(), freeze(no).digest());
}

#[test]
fn frozen_input_owns_its_data_and_binds_float_bits() {
    let mut input = readout(&readout_document(), "full");
    let frozen = freeze(input.clone());
    let Samples::Complex64(points) = &mut input.captures[0].channels[0].samples else {
        unreachable!()
    };
    points[0][1] = f64::from_bits(points[0][1].to_bits() ^ 1);
    assert_ne!(freeze(input.clone()).digest(), frozen.digest());
    input.spec.requested_quantities.clear();
    assert_eq!(frozen.input().spec.requested_quantities.len(), 5);
    assert_eq!(frozen.input().point_count(), Ok(966));
    assert_eq!(frozen.input(), &readout(&readout_document(), "full"));
}

#[test]
fn missing_power_or_plane_keeps_the_other_conditions_and_all_five_requests() {
    let mut input = mixed_document()["input"].take();
    let baseline = freeze(original());
    input["captures"][1]["conditions"]
        .as_object_mut()
        .unwrap()
        .remove("readout_power_dbm");
    let missing = freeze(decode_mixed(input.clone()).unwrap());
    let known = missing.input().captures[1].conditions.as_ref().unwrap();
    assert_eq!(known.readout_power_dbm, None);
    assert_eq!(known.reference_plane.as_deref(), Some("source-output"));
    assert_eq!(known.bias_mv, Some(120));
    input["captures"][1]["conditions"]["readout_power_dbm"] = json!(0);
    let zero = freeze(decode_mixed(input.clone()).unwrap());
    assert_ne!(missing.digest(), zero.digest());
    input["captures"][1]["conditions"]["reference_plane"] = Value::Null;
    let no_plane = freeze(decode_mixed(input).unwrap());
    let remaining = no_plane.input().captures[1].conditions.as_ref().unwrap();
    assert_eq!(remaining.reference_plane, None);
    assert_eq!(remaining.readout_power_dbm, Some(0));
    assert_eq!(remaining.bias_mv, Some(120));
    assert_ne!(no_plane.digest(), zero.digest());
    for m in [missing, zero, no_plane] {
        assert_eq!(m.input().spec, baseline.input().spec);
        assert_eq!(m.spec_digest(), baseline.spec_digest());
        assert_ne!(m.digest(), baseline.digest());
    }
}

#[test]
fn missing_lo_stability_is_distinct_from_confirmed_true_and_false() {
    let mut input = mixed_document()["input"].take();
    input["shared_context"]
        .as_object_mut()
        .unwrap()
        .remove("lo_constant_within_capture");
    let missing = freeze(decode_mixed(input.clone()).unwrap());
    assert_eq!(missing.input().lo_constant_within_capture, None);
    assert_eq!(missing.input().shared_lo_confirmed, Some(true));
    for status in [true, false] {
        input["shared_context"]["lo_constant_within_capture"] = json!(status);
        let confirmed = freeze(decode_mixed(input.clone()).unwrap());
        assert_eq!(missing.input().spec, confirmed.input().spec);
        assert_eq!(confirmed.input().lo_constant_within_capture, Some(status));
        assert_ne!(missing.digest(), confirmed.digest());
    }
}
