mod support;

use quantum_engine::domain::spec::{Coordinate, Window, WindowOverride};
use quantum_engine::domain::{Acquisition, FrequencyAxis, TimedId};
use quantum_engine::science::{
    AnalysisError, AnalysisManifest, Binding, BindingIssue, Environment, Frequency, FrequencyBasis,
    FrequencyError, Mapping, ReferenceError as Error, RequestReference, SweepInput,
};
use sha2::{Digest, Sha256};
use support::{mixed, mixed_document, readout, readout_document};

fn original() -> SweepInput {
    mixed(&mixed_document(), None)
}

fn freeze(input: SweepInput) -> AnalysisManifest {
    let grants = [
        ("A", "R1"),
        ("A", "R2"),
        ("A", "R3"),
        ("B", "R1"),
        ("B", "R2"),
        ("B", "R3"),
    ];
    AnalysisManifest::freeze(
        input,
        &grants,
        Environment {
            implementation_version: env!("CARGO_PKG_VERSION").into(),
            implementation_sha256: Sha256::digest(include_bytes!("../src/science/method.rs"))
                .into(),
            numeric_environment: "synthetic-iq-v1".into(),
        },
    )
    .unwrap()
}

fn timed(id: &str, start: &str, end: &str) -> TimedId {
    TimedId {
        id: id.into(),
        interval: [start.into(), end.into()],
    }
}

const START: &str = "2026-12-02T01:00:00Z";
const MID: &str = "2026-12-02T01:00:30Z";
const END: &str = "2026-12-02T01:01:00Z";

fn audit(name: &str, m: &AnalysisManifest) -> Vec<bool> {
    let r = m.references();
    let digest = m
        .digest()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    println!("case {name} manifest={digest}");
    for capture in &m.input().captures {
        let src = capture.source.as_ref().unwrap();
        for trace in &capture.channels {
            let c = r.channel(&capture.id, &trace.id).unwrap();
            println!(
                "{}/{} dataset={} binding={} path={} device={:?} port={:?} map={:?}",
                capture.id,
                trace.id,
                src.dataset_id,
                src.binding_revision,
                src.path_revision,
                c.device,
                c.port,
                c.mapping
            );
        }
    }
    for (entry, quantity) in r.requests.iter().zip(&m.input().spec.requested_quantities) {
        assert_eq!(entry.quantity, quantity);
        println!(
            "{quantity:?} {:?} same_devices={} available={}",
            entry.batches,
            entry.same_devices,
            entry.can_compare()
        );
    }
    r.requests
        .iter()
        .map(RequestReference::can_compare)
        .collect()
}

#[test]
fn reverse_import_preserves_revisions_candidates_and_original_observations() {
    let expected = freeze(original());
    let mut input = original();
    input.captures.swap(0, 1);
    input.order_imports().unwrap();
    let reordered = freeze(input);
    assert_eq!(reordered.canonical_bytes(), expected.canonical_bytes());
    assert_eq!(
        audit("reverse-import", &reordered),
        [true, true, false, true, false]
    );
    let r = reordered.references();
    assert_eq!(r.requests, expected.references().requests);
    let b3 = r.channel("B", "R3").unwrap();
    assert_eq!(b3.device, Binding::Ambiguous(vec!["d3", "d4"]));
    assert_eq!(b3.port, Binding::Matched("p3"));
    assert_eq!(b3.channel, &expected.input().captures[1].channels[2]);
    assert_eq!(b3.rf_at(2), Ok(6_520_000_000));
    assert_eq!(b3.capture.source.as_ref().unwrap().path_revision, "2");
    assert_eq!(r.channel("A", "R3").unwrap().device, Binding::Matched("d3"));
    let mut malformed = original();
    malformed.captures[0].id = "C".into();
    assert_eq!(malformed.order_imports(), Err(AnalysisError::BatchOrder));
}

#[test]
fn time_zone_boundaries_and_history_order_are_resolved_per_capture() {
    let mut data = original();
    let history = vec![
        timed("old", "2026-11-30T00:00:00Z", START),
        timed(
            "current",
            "2026-12-02T09:00:00+08:00",
            "2026-12-02T09:01:00+08:00",
        ),
        timed("future", END, "2027-01-01T00:00:00Z"),
    ];
    for capture in &mut data.captures {
        let r2 = &mut capture.channels[1];
        r2.device_candidates.clear();
        r2.device_history = history.clone();
    }
    for _ in 0..2 {
        let m = freeze(data.clone());
        let r = m.references();
        assert_eq!(
            r.channel("A", "R2").unwrap().device,
            Binding::Matched("old")
        );
        assert_eq!(
            r.channel("B", "R2").unwrap().device,
            Binding::Matched("current")
        );
        assert!(!r.requests[1].same_devices);
        assert!(!r.requests[3].same_devices);
        assert!(r.requests[0].can_compare());
        for batch in &mut data.captures {
            batch.channels[1].device_history.reverse();
        }
    }
    println!("A/R2=old B/R2=current half-open UTC and +08:00, same result in both history orders");
}

#[test]
fn conflicting_ids_gaps_and_port_overlap_do_not_contaminate_other_traces() {
    let mut data = original();
    let r2 = &mut data.captures[1].channels[1];
    r2.device_history = vec![timed("d7", START, END)];
    r2.port_history = vec![timed("p2", START, MID), timed("p2", MID, END)];
    let m = freeze(data.clone());
    let r = m.references();
    assert_eq!(
        r.channel("B", "R2").unwrap().device,
        Binding::Ambiguous(vec!["d2", "d7"])
    );
    assert_eq!(r.channel("B", "R2").unwrap().rf_at(2), Ok(6_500_350_000));
    assert!(!r.requests[1].can_compare());
    let r2 = &mut data.captures[1].channels[1];
    r2.device_history = vec![timed("d2", MID, END)];
    r2.port_history = vec![timed("p2", START, END), timed("p2", MID, END)];
    let other = freeze(data);
    let refs = other.references();
    let c = refs.channel("B", "R2").unwrap();
    assert_eq!(c.device, Binding::Unknown(BindingIssue::IncompleteCoverage));
    assert_eq!(c.mapping, Err(Error::PortConflict));
    assert!(refs.requests[0].can_compare());
    assert_ne!(m.digest(), other.digest());
}

#[test]
fn missing_scope_source_or_invalid_clock_never_infers_device_from_channel_name() {
    for (i, reason) in [
        BindingIssue::MissingScope,
        BindingIssue::MissingScope,
        BindingIssue::MissingSource,
        BindingIssue::InvalidTime,
        BindingIssue::InvalidTime,
        BindingIssue::InvalidTime,
    ]
    .into_iter()
    .enumerate()
    {
        let mut s = original();
        match i {
            0 => s.captures[1].scope.chip_id.clear(),
            1 => s.captures[1].scope.mount_id = None,
            2 => s.captures[1].source = None,
            3 => s.captures[1].scope.clock_id = None,
            4 => {
                s.captures[1].source.as_mut().unwrap().acquisition =
                    Acquisition::Recorded([END.into(), START.into()])
            }
            _ => {
                s.captures[1].source.as_mut().unwrap().acquisition =
                    Acquisition::Recorded(["2026-02-30T01:00:00Z".into(), END.into()])
            }
        }
        let m = freeze(s);
        let r = m.references();
        assert_eq!(
            r.channel("B", "R2").unwrap().device,
            Binding::Unknown(reason)
        );
        assert!(!r.requests[1].can_compare());
    }
}

#[test]
fn missing_port_and_identical_device_aliases_block_only_dependent_questions() {
    let mut s = original();
    s.captures[1].channels[1].port = None;
    let m = freeze(s);
    let r = m.references();
    assert_eq!(
        r.channel("B", "R2").unwrap().mapping,
        Err(Error::PortUnknown(BindingIssue::MissingId))
    );
    assert!(r.requests[0].can_compare());
    assert!(!r.requests[3].can_compare());
    let mut s = original();
    for c in &mut s.captures {
        c.channels[1].device_candidates = vec!["d1".into()];
    }
    let m = freeze(s);
    assert!(!m.references().requests[3].same_devices);
}

#[test]
fn both_fixtures_agree_at_the_recorded_r2_coordinate() {
    for (s, idx) in [(original(), 2), (readout(&readout_document(), "full"), 47)] {
        let m = freeze(s);
        let refs = m.references();
        let c = refs.channel("B", "R2").unwrap();
        assert_eq!(
            c.channel.axis.raw_hz()[idx],
            Frequency::parse("48.35", "MHz").unwrap().hz
        );
        assert_eq!(
            c.mapping,
            Ok(Mapping::UpperSideband {
                lo_hz: 6_452_000_000
            })
        );
        assert_eq!(c.rf_at(idx), Ok(6_500_350_000));
        assert_eq!(c.rf_at(usize::MAX), Err(Error::IndexOutOfBounds));
        println!(
            "B/R2 index={idx} LO={:?} IF={} RF={:?} Hz",
            c.capture.lo_readback_hz,
            c.channel.axis.raw_hz()[idx],
            c.rf_at(idx)
        );
    }
}

#[test]
fn direct_rf_is_not_mixed_again_and_unverified_rf_is_not_promoted() {
    let mut s = original();
    let axis = vec![6_500_350_000; 7];
    s.captures[1].channels[1].axis = FrequencyAxis::ConfirmedRf(axis.clone());
    let direct = freeze(s.clone());
    let refs = direct.references();
    let c = refs.channel("B", "R2").unwrap();
    assert_eq!(c.rf_at(2), Ok(6_500_350_000));
    assert_eq!(c.mapping, Ok(Mapping::DirectRf));
    assert!(matches!(
        refs.requests[3].batches[1],
        Ok(FrequencyBasis::RfPair([
            Mapping::DirectRf,
            Mapping::UpperSideband { .. }
        ]))
    ));
    s.captures[1].channels[1].axis = FrequencyAxis::UnverifiedRf(axis);
    let unverified = freeze(s);
    assert_eq!(
        unverified.references().channel("B", "R2").unwrap().rf_at(2),
        Err(Error::UnverifiedAxis)
    );
    assert_ne!(direct.digest(), unverified.digest());
    println!(
        "direct RF={} Hz even with LO present, unverified RF withheld",
        c.rf_at(2).unwrap()
    );
}

#[test]
fn decimal_to_hz_is_exact_at_i64_boundaries() {
    use FrequencyError::*;
    for (s, unit, expected) in [
        ("6.5003500000", "GHz", 6_500_350_000),
        ("6500.35", "MHz", 6_500_350_000),
        ("0.001", "kHz", 1),
        ("0.00000100", "MHz", 1),
        ("+0", "Hz", 0),
        ("9223372036854.775807", "MHz", i64::MAX),
        ("-9223372036.854775808", "GHz", i64::MIN),
    ] {
        let parsed = Frequency::parse(s, unit).unwrap();
        assert_eq!(
            (parsed.original, parsed.unit, parsed.hz),
            (s, unit, expected)
        );
    }
    for (s, unit, reason) in [
        ("6500.3500001", "MHz", SubHertz),
        ("1.1", "Hz", SubHertz),
        ("9223372036854.775808", "MHz", Overflow),
        ("-9223372036854775809", "Hz", Overflow),
        ("1.2.3", "MHz", InvalidDecimal),
        ("1e3", "Hz", InvalidDecimal),
        ("NaN", "GHz", InvalidDecimal),
        ("1", "rad/s", UnknownUnit),
    ] {
        assert_eq!(Frequency::parse(s, unit), Err(reason));
        println!("rejected {s} {unit} {reason:?}");
    }
    assert_eq!(
        Mapping::UpperSideband { lo_hz: i64::MAX }.rf_hz(1),
        Err(Error::Overflow)
    );
}

#[test]
fn three_reference_cases_keep_966_samples_and_all_ordered_slots() {
    for (case, expected) in [
        ("full", [true; 5]),
        ("missing_lo_value", [false, false, false, true, true]),
        ("missing_frequency_mapping", [false; 5]),
    ] {
        let m = freeze(readout(&readout_document(), case));
        assert_eq!(m.input().point_count(), Ok(966));
        assert_eq!(audit(case, &m), expected);
        let r = m.references();
        assert_eq!(
            r.channel("B", "R2").unwrap().channel.axis.raw_hz()[47],
            48_350_000
        );
        match case {
            "full" => assert!(matches!(
                r.requests[3].batches[1],
                Ok(FrequencyBasis::RfPair(_))
            )),
            "missing_lo_value" => {
                assert_eq!(r.requests[1].batches[1], Err(Error::MissingReadback));
                assert_eq!(r.requests[3].batches[1], Ok(FrequencyBasis::SharedLo));
            }
            _ => assert_eq!(r.requests[3].batches[1], Err(Error::MissingSideband)),
        }
    }
}

#[test]
fn rf_override_excludes_shared_lo_cancellation_for_that_channel_only() {
    let mut s = readout(&readout_document(), "missing_lo_value");
    s.spec.window_overrides.push(WindowOverride {
        capture_id: "B".into(),
        channel_id: "R1".into(),
        window: Window {
            coordinate: Coordinate::RfHz,
            range: 6_479_000_000..6_481_000_000,
        },
    });
    let m = freeze(s);
    let r = m.references();
    assert_eq!(r.requests[3].batches[1], Err(Error::WindowUnresolved));
    assert!(r.requests[3].batches[0].is_ok());
    assert_eq!(r.requests[4].batches[1], Ok(FrequencyBasis::SharedLo));
    assert_eq!(
        audit("B/R1-rf-window", &m),
        [false, false, false, false, true]
    );
}

#[test]
fn shared_lo_requires_positive_evidence_and_the_upper_sideband_contract() {
    let mut base = original();
    base.captures[1].lo_readback_hz = None;
    let m = freeze(base.clone());
    assert_eq!(audit("mixed-no-lo", &m), [false, false, false, true, false]);
    for (index, reason) in [
        Error::SharedReferenceUnconfirmed,
        Error::SharedReferenceUnconfirmed,
        Error::UnconfirmedStability,
        Error::UnsupportedMixing,
        Error::UnsupportedSideband,
        Error::MissingSideband,
        Error::NegativeFrequency,
    ]
    .into_iter()
    .enumerate()
    {
        let mut s = base.clone();
        match index {
            0 => s.shared_lo_group = None,
            1 => s.shared_lo_confirmed = Some(false),
            2 => s.lo_constant_within_capture = Some(false),
            3 => s.mixing_stages = Some(2),
            4 => s.sideband = Some("lower".into()),
            5 => s.sideband = None,
            _ => s.captures[1].channels[0].axis = FrequencyAxis::UnsignedIf(vec![-1; 7]),
        }
        let m = freeze(s);
        assert_eq!(m.references().requests[3].batches[1], Err(reason));
    }
}

#[test]
fn readback_at_end_or_without_evidence_cannot_fall_back_to_shared_lo() {
    for (time, expected) in [
        (
            Some(START),
            Ok(Mapping::UpperSideband {
                lo_hz: 6_452_000_000,
            }),
        ),
        (
            Some("2026-12-02T09:00:59.999999999+08:00"),
            Ok(Mapping::UpperSideband {
                lo_hz: 6_452_000_000,
            }),
        ),
        (Some(END), Err(Error::ReadbackOutsideCapture)),
        (
            Some("2026-12-02T00:59:59Z"),
            Err(Error::ReadbackOutsideCapture),
        ),
        (
            Some("2026-12-02T01:00:00.0000000001Z"),
            Err(Error::UnverifiedReadback),
        ),
        (None, Err(Error::UnverifiedReadback)),
    ] {
        let mut input = original();
        input.captures[1].source.as_mut().unwrap().lo_at = time.map(Into::into);
        let m = freeze(input);
        let refs = m.references();
        assert_eq!(refs.channel("B", "R2").unwrap().mapping, expected);
        assert_eq!(refs.requests[3].can_compare(), expected.is_ok());
    }
    let mut s = original();
    s.captures[1].source.as_mut().unwrap().lo_source_ref = None;
    assert_eq!(
        freeze(s).references().requests[3].batches[1],
        Err(Error::UnverifiedReadback)
    );
}

#[test]
fn changing_fixture_answers_cannot_change_bindings_or_references() {
    let mut doc = mixed_document();
    let base = freeze(mixed(&doc, None));
    doc.as_object_mut().unwrap().remove("expected");
    doc.as_object_mut().unwrap().remove("variants");
    let other = freeze(mixed(&doc, None));
    assert_eq!(base.digest(), other.digest());
    assert_eq!(base.references().requests, other.references().requests);
    assert_eq!(audit("mixed", &other), [true, true, false, true, false]);
}

#[test]
fn sharing_must_cover_both_members_of_the_ordered_pair_in_this_capture() {
    let s = readout(&readout_document(), "missing_lo_value");
    let reference = freeze(s.clone());
    for group in [None, Some("independent-reference".to_string())] {
        let mut changed = s.clone();
        changed.captures[1].channels[0].lo_group = group;
        let m = freeze(changed);
        assert_ne!(reference.digest(), m.digest());
        let r = m.references();
        assert!(r.requests[3].batches[0].is_ok());
        assert_eq!(
            r.requests[3].batches[1],
            Err(Error::SharedReferenceUnconfirmed)
        );
        assert_eq!(r.requests[4].batches[1], Ok(FrequencyBasis::SharedLo));
        assert!(r.requests[4].can_compare());
    }
}

#[test]
fn history_and_axis_provenance_are_bound_even_for_identical_ticks() {
    let mut input = original();
    let baseline = freeze(input.clone());
    let ticks = input.captures[1].channels[1].axis.raw_hz().to_vec();
    input.captures[1].channels[1].axis = FrequencyAxis::ConfirmedRf(ticks);
    let rf = freeze(input.clone());
    assert_ne!(baseline.digest(), rf.digest());
    assert_eq!(baseline.spec_digest(), rf.spec_digest());
    input.captures[1].channels[1]
        .device_history
        .push(timed("d2", START, END));
    let recorded = freeze(input.clone());
    input.captures[1].channels[1].device_history[0].interval[0] = MID.into();
    let changed = freeze(input);
    assert_ne!(rf.digest(), recorded.digest());
    assert_ne!(recorded.digest(), changed.digest());
    assert!(recorded.references().requests[1].can_compare());
    assert!(!changed.references().requests[1].can_compare());
}

#[test]
fn physical_identity_is_scoped_to_lab_and_chip_but_survives_remounting() {
    let mut s = original();
    let initial = freeze(s.clone());
    assert_eq!(initial.references().cross_cooldown, Some(false));
    s.captures[1].scope.cooldown_id = "cd-08".into();
    s.captures[1].scope.mount_id = Some("mount-02".into());
    let remounted = freeze(s.clone());
    let r = remounted.references();
    assert_eq!(r.cross_cooldown, Some(true));
    assert!(r.requests[1].same_devices);
    assert_ne!(initial.digest(), remounted.digest());
    for change_chip in [true, false] {
        let mut other = s.clone();
        if change_chip {
            other.captures[1].scope.chip_id = "chip-02".into();
        } else {
            other.captures[1].scope.lab_id = Some("another-lab".into());
        }
        let other = freeze(other);
        assert!(!other.references().requests[1].same_devices);
        assert_ne!(remounted.digest(), other.digest());
    }
}

#[test]
fn absent_acquisition_time_cannot_be_replaced_with_readback_time() {
    let mut doc = mixed_document();
    doc["input"]["captures"][1]
        .as_object_mut()
        .unwrap()
        .remove("interval_utc");
    let m = freeze(mixed(&doc, None));
    let refs = m.references();
    let r = refs.channel("B", "R2").unwrap();
    assert_eq!(r.device, Binding::Unknown(BindingIssue::InvalidTime));
    assert_eq!(r.port, Binding::Unknown(BindingIssue::InvalidTime));
    assert_eq!(r.channel.axis.raw_hz()[2], 48_350_000);
    assert!(!refs.requests.iter().any(RequestReference::can_compare));
}
