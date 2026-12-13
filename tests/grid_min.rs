mod support;

use quantum_engine::domain::spec::{Coordinate, Window, WindowOverride};
use quantum_engine::domain::{BoundedIq, FrequencyAxis, Interval, Samples};
use quantum_engine::science::grid_min::{
    Comparison, Diagnostic, GridError, GridMinimum, QualityCode,
};
use quantum_engine::science::{AnalysisManifest, Environment, SweepInput};
use sha2::{Digest, Sha256};
use support::{mixed, mixed_document, readout, readout_document};

fn freeze(input: SweepInput) -> AnalysisManifest {
    let grants = [
        ("A", "R1"),
        ("A", "R2"),
        ("A", "R3"),
        ("B", "R1"),
        ("B", "R2"),
        ("B", "R3"),
    ];
    let implementation = Sha256::new()
        .chain_update(include_bytes!("../src/science/method.rs"))
        .chain_update(include_bytes!("../src/science/grid_min.rs"))
        .chain_update(include_bytes!("../src/science/grid_min/numeric.rs"));
    AnalysisManifest::freeze(
        input,
        &grants,
        Environment {
            implementation_version: env!("CARGO_PKG_VERSION").into(),
            implementation_sha256: implementation.finalize().into(),
            numeric_environment: "iq-order-v2/binary64".into(),
        },
    )
    .unwrap()
}

fn original() -> SweepInput {
    mixed(&mixed_document(), None)
}

fn with_samples(samples: Samples) -> AnalysisManifest {
    let mut input = original();
    input.captures[1].channels[1].samples = samples;
    freeze(input)
}

fn codes(i: [i16; 7], q: [i16; 7], si: &str, sq: &str) -> Samples {
    Samples::Int16 {
        i: i.to_vec(),
        q: q.to_vec(),
        scale_i: si.into(),
        scale_q: sq.into(),
    }
}

fn interval(lower: f64, upper: f64) -> Interval {
    Interval { lower, upper }
}

fn point(i: f64, q: f64) -> BoundedIq {
    BoundedIq {
        value: [i, q],
        bounds: Some([interval(i, i), interval(q, q)]),
    }
}

fn uncertain(low: f64, high: f64) -> BoundedIq {
    BoundedIq {
        value: [low, 0.0],
        bounds: Some([interval(low, high), interval(0.0, 0.0)]),
    }
}

fn bounded(a: BoundedIq, b: BoundedIq) -> AnalysisManifest {
    let mut data = vec![point(12.0, 0.0); 7];
    data[2] = a;
    data[3] = b;
    with_samples(Samples::BoundedComplex64(data))
}

fn indices(r: &GridMinimum<'_>) -> Vec<usize> {
    r.statistics
        .as_ref()
        .unwrap()
        .candidates
        .iter()
        .map(|c| c.index)
        .collect()
}

fn reject(r: &GridMinimum<'_>, code: QualityCode, index: Option<usize>) {
    assert_eq!(r.dip, None);
    assert!(r.diagnostics.contains(&Diagnostic { code, index }), "{r:?}");
    println!(
        "{} at {index:?}, valid={} stats={:?}",
        code.as_str(),
        r.valid_count,
        r.statistics
    );
}

fn audit(case: &str, m: &AnalysisManifest) {
    let hash = m
        .digest()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    println!("case {case} manifest={hash}");
    for batch in &m.input().captures {
        for trace in &batch.channels {
            let r = m.grid_min(&batch.id, &trace.id).unwrap();
            let codes: Vec<_> = r.diagnostics.iter().map(|d| d.code.as_str()).collect();
            println!(
                "{}/{} {:?} valid={} {:?} dip={:?} quality={codes:?}",
                batch.id, trace.id, r.window.range, r.valid_count, r.statistics, r.dip
            );
        }
    }
}

#[test]
fn integer_fixture_selects_the_unique_interior_sample_before_scaling() {
    let m = freeze(original());
    audit("mixed", &m);
    for (capture, index, runner_up) in [("A", 4, 37), ("B", 2, 37)] {
        for id in ["R1", "R2", "R3"] {
            let r = m.grid_min(capture, id).unwrap();
            assert_eq!(r.manifest_digest, m.digest());
            assert_eq!(r.method.numeric_policy_version, "iq-order-v2");
            assert_eq!(r.method.quality_version, "single-dip-v1");
            assert_eq!(r.valid_count, 7);
            assert!(r.diagnostics.is_empty());
            let dip = r.dip.unwrap();
            assert_eq!(dip.index, index);
            assert_eq!(dip.coordinate, Coordinate::IfHz);
            assert!(dip.power.lower <= 0.05 && dip.power.upper >= 0.05);
            assert!(dip.power.upper - dip.power.lower < 1e-15);
            let stats = r.statistics.unwrap();
            assert_eq!(
                stats.comparison,
                Comparison::Integer {
                    minimum: 5,
                    runner_up
                }
            );
            assert_eq!(stats.tie_count, Some(1));
        }
    }
}

#[test]
fn integer_tie_retains_both_codes_and_does_not_disqualify_other_channels() {
    let m = freeze(mixed(&mixed_document(), Some("integer_tie")));
    audit("integer_tie", &m);
    let r = m.grid_min("B", "R2").unwrap();
    reject(&r, QualityCode::TiedMinimum, None);
    assert_eq!(indices(&r), [2, 3]);
    let stats = r.statistics.unwrap();
    assert_eq!(
        stats.comparison,
        Comparison::Integer {
            minimum: 50,
            runner_up: 50
        }
    );
    assert_eq!(stats.tie_count, Some(2));
    for c in stats.candidates {
        assert!(c.power.lower <= 0.5 && c.power.upper >= 0.5);
    }
    assert_eq!(m.grid_min("B", "R1").unwrap().dip.unwrap().index, 2);
    assert_eq!(m.grid_min("A", "R2").unwrap().dip.unwrap().index, 4);
}

#[test]
fn signed_int16_extremes_are_widened_and_repeated_highs_do_not_tie_the_dip() {
    let mut i = [i16::MIN; 7];
    i[3] = i16::MAX;
    let m = with_samples(codes(i, [i16::MIN; 7], "1", "1"));
    let r = m.grid_min("B", "R2").unwrap();
    assert_eq!(r.dip.unwrap().index, 3);
    assert_eq!(
        r.statistics.as_ref().unwrap().comparison,
        Comparison::Integer {
            minimum: 2_147_418_113,
            runner_up: 2_147_483_648
        }
    );
    println!("widened extrema {:?}", r.statistics);
    let m = with_samples(codes([i16::MIN; 7], [i16::MIN; 7], "1", "1"));
    let r = m.grid_min("B", "R2").unwrap();
    reject(&r, QualityCode::TiedMinimum, None);
    assert_eq!(r.statistics.unwrap().tie_count, Some(7));
}

#[test]
fn decimal_scales_do_not_use_binary_equality_or_drop_q() {
    let i = [10, 9, 2, 6, 9, 9, 10];
    let q = [10, 9, 8, 2, 9, 9, 10];
    let common = with_samples(codes(i, q, "0.1", "+000.100"));
    assert_eq!(common.grid_min("B", "R2").unwrap().dip.unwrap().index, 3);
    let adjusted = with_samples(codes(i, q, "0.1", "0.05"));
    let r = adjusted.grid_min("B", "R2").unwrap();
    assert_eq!(r.dip.unwrap().index, 2);
    assert!(matches!(
        r.statistics.unwrap().comparison,
        Comparison::Bounded { .. }
    ));
    let almost = with_samples(codes(i, q, "0.1", "0.100000000000000001"));
    assert!(matches!(
        almost
            .grid_min("B", "R2")
            .unwrap()
            .statistics
            .unwrap()
            .comparison,
        Comparison::Bounded { .. }
    ));
    let negative = with_samples(codes(i, q, "-0.1", "-0.10"));
    assert_eq!(
        negative.grid_min("B", "R2").unwrap().dip,
        common.grid_min("B", "R2").unwrap().dip
    );
}

#[test]
fn malformed_or_unrepresentable_scales_block_output() {
    for scale in ["0", "-0.0", "NaN", "inf", "1.2.3", ""] {
        let m = with_samples(codes([1; 7], [0; 7], scale, "1"));
        reject(
            &m.grid_min("B", "R2").unwrap(),
            QualityCode::InvalidScale,
            None,
        );
    }
    for scale in [
        format!("1{}", "0".repeat(160)),
        format!("0.{}1", "0".repeat(200)),
    ] {
        let m = with_samples(codes([1; 7], [0; 7], &scale, &scale));
        reject(
            &m.grid_min("B", "R2").unwrap(),
            QualityCode::NumericRange,
            None,
        );
    }
}

#[test]
fn generated_responses_find_grid_indices_without_centers_even_when_lo_is_missing() {
    let mut doc = readout_document();
    doc.as_object_mut().unwrap().remove("expected_if_change_hz");
    doc.as_object_mut().unwrap().remove("common_expectations");
    for case in doc["cases"].as_array_mut().unwrap() {
        case.as_object_mut().unwrap().remove("expected");
    }
    for case in ["full", "missing_lo_value", "missing_frequency_mapping"] {
        let m = freeze(readout(&doc, case));
        if case == "full" {
            audit(case, &m);
        }
        for (capture, expected) in [("A", [80, 80, 80]), ("B", [40, 47, 40])] {
            for (channel, want) in ["R1", "R2", "R3"].into_iter().zip(expected) {
                let r = m.grid_min(capture, channel).unwrap();
                assert_eq!(r.valid_count, 161);
                assert_eq!(r.dip.unwrap().index, want);
                let Comparison::Bounded { minimum, runner_up } = r.statistics.unwrap().comparison
                else {
                    panic!()
                };
                assert!(minimum.upper < runner_up.lower);
            }
        }
        let a = m.grid_min("A", "R2").unwrap().dip.unwrap();
        let b = m.grid_min("B", "R2").unwrap().dip.unwrap();
        assert_eq!(b.hz - a.hz, -1_650_000);
    }
}

#[test]
fn strict_separation_is_required_even_when_intervals_only_touch() {
    for (left, right) in [
        (uncertain(1., 2.), uncertain(2., 3.)),
        (uncertain(1., 2.1), uncertain(2., 3.)),
        (uncertain(1., 2.), uncertain(1., 2.)),
        (uncertain(1., 4.), point(2., 0.)),
    ] {
        let m = bounded(left, right);
        let r = m.grid_min("B", "R2").unwrap();
        reject(&r, QualityCode::PrecisionUnresolved, None);
        assert_eq!(indices(&r), [2, 3]);
        assert_eq!(r.statistics.unwrap().tie_count, None);
    }
    let m = bounded(uncertain(1., 2.), uncertain(2_f64.next_up(), 3.));
    let r = m.grid_min("B", "R2").unwrap();
    assert_eq!(r.dip.unwrap().index, 2);
    assert_eq!(r.dip.unwrap().power, interval(1., 4.));
    println!("strict separation {:?}", r.statistics);
}

#[test]
fn an_exact_tie_is_distinct_from_a_rounded_equality() {
    for (a, b) in [
        (point(1., 7.), point(5., 5.)),
        (point(-0.1, 0.2), point(0.2, 0.1)),
    ] {
        let m = bounded(a, b);
        let r = m.grid_min("B", "R2").unwrap();
        reject(&r, QualityCode::TiedMinimum, None);
        assert_eq!(r.statistics.unwrap().tie_count, Some(2));
    }
    // 1 + 2^-60 在 binary64 最近舍入后等于 1，不能据此证明并列。
    let m = bounded(point(1., 0.), point(1., 2_f64.powi(-30)));
    let r = m.grid_min("B", "R2").unwrap();
    reject(&r, QualityCode::PrecisionUnresolved, None);
    assert_eq!(indices(&r), [2, 3]);
}

#[test]
fn squaring_negative_and_zero_crossing_intervals_uses_extrema() {
    let mut a = point(-1.5, 0.);
    a.bounds = Some([interval(-2., -1.), interval(-1., 2.)]);
    let m = bounded(a, point(3., 0.));
    let r = m.grid_min("B", "R2").unwrap();
    assert_eq!(r.dip.unwrap().power, interval(1., 8.));
    let m = bounded(point(0., 0.), point(1., 0.));
    assert_eq!(
        m.grid_min("B", "R2").unwrap().dip.unwrap().power,
        interval(0., 0.)
    );
}

#[test]
fn invalid_or_missing_numeric_evidence_is_bound_to_the_failing_position() {
    use QualityCode::*;
    let normal = point(1., 0.);
    let mut cases = vec![
        (
            BoundedIq {
                value: [1., 0.],
                bounds: None,
            },
            MissingBounds,
        ),
        (point(f64::NAN, 0.), NonFinite),
        (point(1., f64::NEG_INFINITY), NonFinite),
        (point(f64::MAX, 0.), NumericRange),
        (point(f64::MIN_POSITIVE, 0.), NumericRange),
        (point(1e154, 1e154), NumericRange),
    ];
    for bad in [
        interval(2., 1.),
        interval(2., 3.),
        interval(1., f64::INFINITY),
        interval(f64::NAN, 2.),
    ] {
        cases.push((
            BoundedIq {
                bounds: Some([bad, interval(0., 0.)]),
                ..normal
            },
            InvalidBounds,
        ));
    }
    for (bad, reason) in cases {
        let m = bounded(normal, bad);
        let r = m.grid_min("B", "R2").unwrap();
        reject(&r, reason, Some(3));
        assert_eq!(r.valid_count, 6);
        assert!(r.statistics.is_none());
    }
}

#[test]
fn decoder_or_provenance_cannot_silently_assert_exact_floats() {
    let mut s = readout(&readout_document(), "full");
    s.decoder_version = "unknown".into();
    let m = freeze(s);
    let r = m.grid_min("B", "R2").unwrap();
    reject(&r, QualityCode::MissingBounds, Some(47));
    assert_eq!(r.valid_count, 0);
    let mut s = original();
    s.decoder_version = "complex-f64-v1".into();
    s.captures[1].channels[1].samples = Samples::Complex64(vec![[1., 2.]; 7]);
    let m = freeze(s);
    reject(
        &m.grid_min("B", "R2").unwrap(),
        QualityCode::MissingBounds,
        Some(0),
    );
}

#[test]
fn bounds_participate_in_the_input_digest_and_can_change_the_decision() {
    let base = bounded(point(1., 0.), point(2., 0.));
    let changed = bounded(uncertain(1., 2.), point(2., 0.));
    let absent = bounded(
        BoundedIq {
            value: [1., 0.],
            bounds: None,
        },
        point(2., 0.),
    );
    assert_eq!(base.spec_digest(), changed.spec_digest());
    assert_ne!(base.digest(), changed.digest());
    assert_ne!(base.digest(), absent.digest());
    assert_ne!(changed.digest(), absent.digest());
    assert_eq!(base.grid_min("B", "R2").unwrap().dip.unwrap().index, 2);
    reject(
        &changed.grid_min("B", "R2").unwrap(),
        QualityCode::PrecisionUnresolved,
        None,
    );
}

#[test]
fn a_late_lower_upper_bound_eliminates_noncompeting_points() {
    let m = with_samples(Samples::BoundedComplex64(vec![
        uncertain(10., 12.),
        uncertain(1., 9.),
        uncertain(4., 5.),
        uncertain(6., 8.),
        uncertain(2., 3.),
        point(5., 0.),
        point(7., 0.),
    ]));
    let r = m.grid_min("B", "R2").unwrap();
    reject(&r, QualityCode::PrecisionUnresolved, None);
    assert_eq!(indices(&r), [1, 4]);
    assert_eq!(
        r.statistics.unwrap().comparison,
        Comparison::Bounded {
            minimum: interval(1., 9.),
            runner_up: interval(4., 25.)
        }
    );
}

fn override_b2(input: &mut SweepInput, coordinate: Coordinate, start: i64, end: i64) {
    input.spec.window_overrides = vec![WindowOverride {
        capture_id: "B".into(),
        channel_id: "R2".into(),
        window: Window {
            coordinate,
            range: start..end,
        },
    }];
}

#[test]
fn effective_half_open_window_controls_edges_and_preserves_original_indices() {
    let mut s = original();
    override_b2(&mut s, Coordinate::Index, 1, 4);
    s.captures[1].channels[1].valid_mask[4] = false;
    let m = freeze(s);
    let r = m.grid_min("B", "R2").unwrap();
    assert_eq!(r.dip.unwrap().index, 2);
    assert_eq!(r.dip.unwrap().hz, 48_350_000);
    assert_eq!(r.valid_count, 3);
    for (start, end, code, index) in [
        (2, 7, QualityCode::EdgeMinimum, Some(2)),
        (0, 3, QualityCode::EdgeMinimum, Some(2)),
        (1, 3, QualityCode::TooFewPoints, None),
        (2, 3, QualityCode::TooFewPoints, None),
    ] {
        let mut s = original();
        override_b2(&mut s, Coordinate::Index, start, end);
        let m = freeze(s);
        let r = m.grid_min("B", "R2").unwrap();
        reject(&r, code, index);
        assert_eq!(r.valid_count, (end - start) as usize);
        if index.is_some() {
            assert_eq!(indices(&r), [2]);
        }
        assert!(m.grid_min("A", "R2").unwrap().dip.is_some());
    }
}

#[test]
fn mask_and_invalid_axis_are_not_skipped_to_manufacture_a_minimum() {
    let mut s = original();
    let trace = &mut s.captures[1].channels[1];
    trace.valid_mask[5] = false;
    trace.axis = FrequencyAxis::UnsignedIf(vec![-1, 1, 2, 2, 1, 5, 6]);
    let m = freeze(s);
    let r = m.grid_min("B", "R2").unwrap();
    for (code, index) in [
        (QualityCode::NegativeFrequency, 0),
        (QualityCode::NonIncreasingAxis, 3),
        (QualityCode::NonIncreasingAxis, 4),
        (QualityCode::InvalidPoint, 5),
    ] {
        reject(&r, code, Some(index));
    }
    assert_eq!(r.valid_count, 3);
    let mut s = original();
    s.captures[1].channels[1].valid_mask[2] = false;
    let m = freeze(s);
    let r = m.grid_min("B", "R2").unwrap();
    reject(&r, QualityCode::InvalidPoint, Some(2));
    assert_eq!(r.valid_count, 6);
    assert!(r.statistics.is_none());
}

#[test]
fn raw_axis_type_and_access_scope_are_not_inferred() {
    let mut s = original();
    let axis = (0..7)
        .map(|i| 6_499_000_000 + i * 100_000)
        .collect::<Vec<_>>();
    s.captures[1].channels[1].axis = FrequencyAxis::ConfirmedRf(axis.clone());
    let m = freeze(s.clone());
    let dip = m.grid_min("B", "R2").unwrap().dip.unwrap();
    assert_eq!((dip.coordinate, dip.hz), (Coordinate::RfHz, 6_499_200_000));
    s.captures[1].channels[1].axis = FrequencyAxis::UnverifiedRf(axis);
    assert_eq!(
        freeze(s).grid_min("B", "R2").unwrap_err(),
        GridError::UnverifiedAxis
    );
    let mut s = original();
    s.spec.requested_quantities.truncate(1);
    assert_eq!(
        freeze(s).grid_min("A", "R3").unwrap_err(),
        GridError::OutsideRequest
    );
    let mut s = original();
    s.captures[1].channels.remove(1);
    assert_eq!(
        freeze(s).grid_min("B", "R2").unwrap_err(),
        GridError::MissingChannel
    );
}

#[test]
fn frequency_windows_wait_for_location_without_falling_back_to_all_samples() {
    for coordinate in [Coordinate::IfHz, Coordinate::RfHz] {
        let mut s = original();
        override_b2(&mut s, coordinate, 10, 20);
        let m = freeze(s);
        assert_eq!(
            m.grid_min("B", "R2").unwrap_err(),
            GridError::WindowUnresolved
        );
    }
}

#[test]
fn answers_do_not_affect_the_dip_but_an_observed_sample_does() {
    let mut doc = mixed_document();
    doc.as_object_mut().unwrap().remove("expected");
    doc.as_object_mut().unwrap().remove("variants");
    let m = freeze(mixed(&doc, None));
    assert_eq!(
        m.grid_min("B", "R2").unwrap().dip,
        freeze(original()).grid_min("B", "R2").unwrap().dip
    );
    doc["input"]["captures"][1]["channels"][1]["I"][4] = serde_json::json!(0);
    assert_eq!(
        freeze(mixed(&doc, None))
            .grid_min("B", "R2")
            .unwrap()
            .dip
            .unwrap()
            .index,
        4
    );
}

#[test]
fn truncated_bounded_samples_are_rejected_before_indexing() {
    use quantum_engine::science::ShapeError;
    let mut input = original();
    input.captures[1].channels[1].samples = Samples::BoundedComplex64(vec![point(1., 0.); 6]);
    assert_eq!(
        input.point_count(),
        Err(ShapeError::InconsistentSamples {
            capture: 1,
            channel: 1
        })
    );
}
