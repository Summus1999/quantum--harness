mod support;
use quantum_engine::{
    domain::Samples,
    science::{Quantity, SweepInput},
};
use serde_json::{Value, json};
use support::{mixed, mixed_document, readout, readout_document};

fn dump(input: SweepInput) -> Value {
    let count = input.point_count().unwrap();
    let quantities: Vec<_> = input
        .requested_quantities
        .iter()
        .map(|q| match q {
            Quantity::RfDipChange(id) => json!({"quantity":"rf_dip_change","channels":[id]}),
            Quantity::RfSpacingChange(ids) => {
                json!({"quantity":"rf_spacing_change","channels":ids})
            }
        })
        .collect();
    let batches: Vec<_> = input.captures.iter().map(|batch| {
        let rows: Vec<_> = batch.channels.iter().map(|row| {
            let samples = match &row.samples {
                Samples::Int16{i,q,scale_i,scale_q} =>
                    json!({"I":i,"Q":q,"scale":{"I":scale_i,"Q":scale_q}}),
                Samples::Complex64(p) => json!(p),
            };
            json!({"id":row.id, "devices":row.device_candidates, "if":row.if_hz,
                    "valid":row.valid_mask, "iq":samples})
        }).collect();
        json!({"id":batch.id,"lo":batch.lo_readback_hz,"bias":batch.conditions.as_ref().and_then(|c| c.bias_mv),"rows":rows})
    }).collect();
    json!({"count":count,"batches":batches,"requests":quantities,
           "shared":input.shared_lo_confirmed,"sideband":input.sideband,
           "window":[input.index_window.start,input.index_window.end]})
}

#[test]
fn review_inputs_without_any_answers() {
    let original = mixed_document();
    let mut m = original.clone();
    m.as_object_mut().unwrap().remove("expected").unwrap();
    for v in m["variants"].as_array_mut().unwrap() {
        v.as_object_mut().unwrap().remove("expected_delta").unwrap();
    }
    let model = readout_document();
    let mut r = model.clone();
    r.as_object_mut()
        .unwrap()
        .remove("expected_if_change_hz")
        .unwrap();
    r.as_object_mut()
        .unwrap()
        .remove("common_expectations")
        .unwrap();
    for case in r["cases"].as_array_mut().unwrap() {
        case.as_object_mut().unwrap().remove("expected").unwrap();
    }
    let mut out = json!({});
    for name in [
        "integer_tie",
        "bias_missing",
        "reverse_pair",
        "bias_changed",
        "base",
    ] {
        let key = (name != "base").then_some(name);
        let input = mixed(&m, key);
        assert_eq!(input, mixed(&original, key));
        out[name] = dump(input);
    }
    for name in ["missing_frequency_mapping", "full", "missing_lo_value"] {
        let input = readout(&r, name);
        assert_eq!(input, readout(&model, name));
        out[name] = dump(input);
    }
    std::fs::write("../observed.json", serde_json::to_vec(&out).unwrap()).unwrap();
}
