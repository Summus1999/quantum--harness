//! 只在临时副本中运行。验证整个排列空间和每个单独撤权点。
mod support;
use quantum_engine::domain::spec::{Coordinate, Quantity, Window, WindowOverride};
use quantum_engine::science::{AnalysisError, AnalysisManifest, Environment, SweepInput};
use std::collections::HashSet;

const GRANTS: [(&str, &str); 6] = [
    ("A", "R1"),
    ("A", "R2"),
    ("A", "R3"),
    ("B", "R1"),
    ("B", "R2"),
    ("B", "R3"),
];

fn run(s: SweepInput, grants: &[(&str, &str)]) -> Result<AnalysisManifest, AnalysisError> {
    let env = Environment {
        implementation_version: "probe".into(),
        implementation_sha256: [42; 32],
        numeric_environment: "probe".into(),
    };
    AnalysisManifest::freeze(s, grants, env)
}

#[test]
fn all_permutations() {
    let mut spec_hashes = HashSet::new();
    let mut manifest_hashes = HashSet::new();
    let mut data = support::mixed_document();
    data.as_object_mut().unwrap().remove("expected");
    data.as_object_mut().unwrap().remove("variants");
    let original = support::mixed(&data, None);
    for mut n in 0..120 {
        let mut free = original.spec.requested_quantities.clone();
        let mut order = Vec::new();
        for slots in (1..=5).rev() {
            order.push(free.remove(n % slots));
            n /= slots;
        }
        let mut trial = original.clone();
        trial.spec.requested_quantities = order.clone();
        let frozen = run(trial, &GRANTS).unwrap();
        assert_eq!(frozen.input().spec.requested_quantities, order);
        assert!(spec_hashes.insert(frozen.spec_digest()));
        assert!(manifest_hashes.insert(frozen.digest()));
    }
    assert_eq!((spec_hashes.len(), manifest_hashes.len()), (120, 120));
    println!("120 orders preserved, 120 distinct spec hashes and 120 distinct manifest hashes");
}

#[test]
fn each_denied_grant() {
    let input = support::readout(&support::readout_document(), "missing_frequency_mapping");
    for (i, (capture, channel)) in GRANTS.iter().enumerate() {
        let mut authorized = GRANTS.to_vec();
        authorized.remove(i);
        assert_eq!(
            run(input.clone(), &authorized).unwrap_err(),
            AnalysisError::Unauthorized {
                capture: capture.to_string(),
                channel: channel.to_string()
            }
        );
    }
    println!("6 single-grant removals rejected on the correct capture and channel");
}

#[test]
fn only_the_effective_window_limits_index_bounds() {
    let mut input = support::mixed(&support::mixed_document(), None);
    input.spec.requested_quantities = vec![Quantity::RfDipChange("R2".into())];
    input.spec.window.range = 0..i64::MAX;
    for capture in ["A", "B"] {
        input.spec.window_overrides.push(WindowOverride {
            capture_id: capture.into(),
            channel_id: "R2".into(),
            window: Window {
                coordinate: Coordinate::Index,
                range: 1..7,
            },
        });
    }
    let m = run(input.clone(), &GRANTS).unwrap();
    assert_eq!(m.window_for("A", "R2").unwrap().range, 1..7);
    input.spec.window_overrides.pop();
    assert_eq!(
        run(input, &GRANTS).unwrap_err(),
        AnalysisError::IndexOutOfBounds {
            capture: "B".into(),
            channel: "R2".into(),
            end: i64::MAX,
            length: 7
        }
    );
}

#[test]
fn rule_snapshot() {
    let input = support::mixed(&support::mixed_document(), None);
    let frozen = run(input, &GRANTS).unwrap();
    println!(
        "SNAPSHOT {:02x?} {:02x?}",
        frozen.spec_digest(),
        frozen.digest()
    );
}
