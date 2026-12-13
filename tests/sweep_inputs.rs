mod support;

use quantum_engine::domain::Samples;
use quantum_engine::domain::spec::Coordinate;
use quantum_engine::science::{Quantity, ShapeError, SweepInput};
use serde_json::json;
use support::{mixed, mixed_document, readout, readout_document};

const VARIANTS: [&str; 4] = [
    "reverse_pair",
    "bias_missing",
    "bias_changed",
    "integer_tie",
];
const CASES: [&str; 3] = ["full", "missing_lo_value", "missing_frequency_mapping"];

fn check_dimensions(input: &SweepInput, points: usize) {
    let count = input.point_count().unwrap();
    assert_eq!(count, 2 * 3 * points);
    assert_eq!(input.spec.window.coordinate, Coordinate::Index);
    assert_eq!(input.spec.window.range, 0..points as i64);
    assert_eq!(input.spec.batch_order, ["A", "B"]);
    assert_eq!(input.spec.difference, "B-A");
    assert_eq!(input.spec.requested_quantities.len(), 5);
    for (capture, id) in input.captures.iter().zip(["A", "B"]) {
        assert_eq!(capture.id, id);
        assert_eq!(capture.channels.len(), 3);
        for (channel, name) in capture.channels.iter().zip(["R1", "R2", "R3"]) {
            assert_eq!(channel.id, name);
            assert_eq!(channel.axis.raw_hz().len(), points);
            assert_eq!(channel.valid_mask, vec![true; points]);
        }
    }
    println!("A/B × R1/R2/R3 × {points} = {count} complex samples");
}

#[test]
fn mixed_42_points_keep_integer_codes_and_ambiguous_identity() {
    let input = mixed(&mixed_document(), None);
    check_dimensions(&input, 7);
    let b = &input.captures[1];
    assert_eq!(b.lo_readback_hz, Some(6_452_000_000));
    assert_eq!(b.channels[1].axis.raw_hz()[2], 48_350_000);
    assert_eq!(b.channels[2].device_candidates, ["d3", "d4"]);
    assert_eq!(
        b.channels[1].samples,
        Samples::Int16 {
            i: vec![9, 7, 2, 6, 7, 8, 9],
            q: vec![1; 7],
            scale_i: "0.1".into(),
            scale_q: "0.1".into(),
        }
    );
    assert_eq!(
        input.spec.requested_quantities[3],
        Quantity::RfSpacingChange(["R2".into(), "R1".into()])
    );
}

#[test]
fn all_four_replacements_are_independent_from_the_original_and_each_other() {
    let doc = mixed_document();
    let original = mixed(&doc, None);
    assert_eq!(doc["variants"].as_array().unwrap().len(), VARIANTS.len());
    assert_eq!(
        original.captures[1].conditions.as_ref().unwrap().bias_mv,
        Some(120)
    );

    // 用原例逐个构造期望输入，整对象比较也会检查所有未替换的字段。
    let mut expected = VARIANTS.each_ref().map(|_| original.clone());
    expected[0].spec.requested_quantities[3] =
        Quantity::RfSpacingChange(["R1".into(), "R2".into()]);
    expected[1].captures[1].conditions.as_mut().unwrap().bias_mv = None;
    expected[2].captures[1].conditions.as_mut().unwrap().bias_mv = Some(135);
    expected[3].captures[1].channels[1].samples = Samples::Int16 {
        i: vec![12, 10, 1, 5, 9, 10, 12],
        q: vec![1, 1, 7, 5, 1, 1, 1],
        scale_i: "0.1".into(),
        scale_q: "0.1".into(),
    };

    for (name, wanted) in VARIANTS.into_iter().zip(expected).rev() {
        let actual = mixed(&doc, Some(name));
        check_dimensions(&actual, 7);
        assert_eq!(actual, wanted, "{name}");
        println!("{name}: only declared replacements differ from the original");
    }
    assert_eq!(mixed(&doc, None), original);
}

#[test]
fn changing_mixed_answers_has_no_effect_but_changing_a_sample_does() {
    let original = mixed_document();
    let mut altered = original.clone();
    altered["expected"] = json!({"claims": "invalid answer"});
    for variant in altered["variants"].as_array_mut().unwrap() {
        variant["expected_delta"] = json!("invalid delta");
    }
    for name in std::iter::once(None).chain(VARIANTS.map(Some)) {
        assert_eq!(mixed(&original, name), mixed(&altered, name));
    }
    altered["input"]["captures"][0]["channels"][0]["I"][0] = json!(-17);
    assert_ne!(mixed(&original, None), mixed(&altered, None));
}

#[test]
fn inconsistent_iq_axis_or_mask_is_rejected_without_truncation() {
    for path in [
        "/input/captures/0/channels/0/I",
        "/input/captures/0/channels/0/Q",
        "/input/shared_context/axes_hz/R1",
        "/input/shared_context/valid_mask",
    ] {
        let mut doc = mixed_document();
        doc.pointer_mut(path).unwrap().as_array_mut().unwrap().pop();
        assert_eq!(
            mixed(&doc, None).point_count(),
            Err(ShapeError::InconsistentSamples {
                capture: 0,
                channel: 0,
            }),
            "{path}"
        );
    }
}

#[test]
fn empty_captures_and_short_complex_data_identify_the_failing_trace() {
    let mut input = readout(&readout_document(), "full");
    let Samples::Complex64(values) = &mut input.captures[1].channels[2].samples else {
        panic!("expected complex responses")
    };
    values.pop();
    assert_eq!(
        input.point_count(),
        Err(ShapeError::InconsistentSamples {
            capture: 1,
            channel: 2
        })
    );
    input.captures[1].channels.clear();
    assert_eq!(
        input.point_count(),
        Err(ShapeError::NoChannels { capture: 1 })
    );
}

#[test]
#[should_panic(expected = "invalid replacement")]
fn invalid_replacement_cannot_invent_an_input_field() {
    let mut doc = mixed_document();
    doc["variants"][0]["replace"] = json!({"/captures/2/channels": []});
    mixed(&doc, Some("reverse_pair"));
}

#[test]
fn readout_966_points_follow_the_axis_and_complex_response_on_both_sides() {
    let input = readout(&readout_document(), "full");
    check_dimensions(&input, 161);
    // 每路独立核对中心与两侧半线宽处的实虚部及符号。
    for (batch, centers) in input.captures.iter().zip([[80, 80, 80], [40, 47, 40]]) {
        for ((trace, center), start) in batch
            .channels
            .iter()
            .zip(centers)
            .zip([26_000_000, 46_000_000, 66_000_000])
        {
            let Samples::Complex64(values) = &trace.samples else {
                panic!("expected complex responses")
            };
            assert_eq!(trace.axis.raw_hz()[0], start);
            assert!(
                trace
                    .axis
                    .raw_hz()
                    .windows(2)
                    .all(|pair| pair[1] - pair[0] == 50_000)
            );
            for (index, re, im) in [
                (center - 10, 0.65, -0.35),
                (center, 0.3, 0.0),
                (center + 10, 0.65, 0.35),
            ] {
                let [i, q] = values[index];
                assert!((i - re).abs() < 1e-14 && (q - im).abs() < 1e-14);
            }
        }
    }
}

#[test]
fn readout_missing_metadata_does_not_change_samples_or_other_cases() {
    let doc = readout_document();
    let mut input = readout(&doc, "full");
    assert_eq!(input.captures[1].lo_readback_hz, Some(6_452_000_000));
    assert_eq!(input.shared_lo_confirmed, Some(true));
    assert_eq!(input.shared_lo_group.as_deref(), Some("feedline-A"));
    assert_eq!(input.sideband.as_deref(), Some("upper"));
    input.captures[1].lo_readback_hz = None;
    assert_eq!(readout(&doc, "missing_lo_value"), input);
    input.shared_lo_confirmed = None;
    input.shared_lo_group = None;
    for batch in &mut input.captures {
        for channel in &mut batch.channels {
            channel.lo_group = None;
        }
    }
    input.sideband = None;
    assert_eq!(readout(&doc, "missing_frequency_mapping"), input);
}

#[test]
fn changing_all_readout_answers_leaves_each_analysis_input_identical() {
    let original = readout_document();
    let mut altered = original.clone();
    altered["expected_if_change_hz"] = json!("invalid frequency");
    altered["common_expectations"] = json!(null);
    assert_eq!(altered["cases"].as_array().unwrap().len(), CASES.len());
    for case in altered["cases"].as_array_mut().unwrap() {
        case["expected"] = json!({"invalid": true});
    }
    for id in CASES {
        assert_eq!(readout(&original, id), readout(&altered, id), "{id}");
    }
}

#[test]
fn generator_centers_affect_only_generated_samples() {
    let mut before = readout_document();
    let mut after = before.clone();
    after["captures"]["B"]["center_if_hz"]["R2"] = json!(48_400_000);
    let baseline = readout(&before, "full");
    let mut shifted = readout(&after, "full");
    assert_ne!(
        baseline.captures[1].channels[1].samples,
        shifted.captures[1].channels[1].samples
    );
    shifted.captures[1].channels[1].samples = baseline.captures[1].channels[1].samples.clone();
    assert_eq!(baseline, shifted);

    // 零深度下响应为常数。若中心本身泄漏到分析输入，整对象比较就会失败。
    before["generator"]["depth"] = json!(0.0);
    after["generator"]["depth"] = json!(0.0);
    assert_eq!(readout(&before, "full"), readout(&after, "full"));
}
