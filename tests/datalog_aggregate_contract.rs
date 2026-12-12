//! Prospective shared-model aggregate admission; no rule execution is asserted.
use datalog_structural_model::*;
use rdf_reasoning::Preset;
const X: &str = r#"{"Term":{"Variable":"x"}}"#;
const Y: &str = r#"{"Term":{"Variable":"y"}}"#;
const FIXED: &str = r#"{"Term":{"Constant":"fixed"}}"#;
const GLOBAL: &str = r#"{"Global":{"empty":"Omit"}}"#;
fn wire(computation: &str, mode: &str, grouping: &str) -> String {
    format!(
        r#"{{"bindings":[{{"result_var":"out","computation":{computation},"mode":"{mode}"}}],"grouping":{grouping},"inner_body":[{{"Positive":{{"predicate":"urn:adoption:rows","terms":[{{"Variable":"x"}},{{"Variable":"y"}}]}}}}]}}"#
    )
}
fn extend(preset: &Preset, computation: &str, mode: &str, grouping: &str) -> Program {
    let body: AggregateBody = serde_json::from_str(&wire(computation, mode, grouping))
        .expect("missing aggregate-v4 consumer contract");
    let mut p = preset.program();
    p.rules.push(Rule::new(
        Atom {
            predicate: PredicateSymbol::new("urn:adoption:result"),
            terms: vec![Term::Variable(VariableSymbol::new("out"))],
        },
        vec![Literal::Aggregate(body)],
    ));
    p
}
fn verify(p: &Program) {
    p.validate_for(&DatalogProfile::new(
        p.required_capabilities(),
        EqualityMode::Default,
    ))
    .unwrap();
    let json: Program = serde_json::from_str(&serde_json::to_string(p).unwrap()).unwrap();
    let binary: Program = postcard::from_bytes(&postcard::to_allocvec(p).unwrap()).unwrap();
    assert_eq!(json, *p);
    assert_eq!(binary, *p);
    assert_eq!(binary.digest(), p.digest());
    assert_eq!(
        binary.check_weak_acyclicity().unwrap(),
        p.check_weak_acyclicity().unwrap()
    );
}
#[test]
fn every_catalogue_retains_explicit_grouping_and_empty_group_policies() {
    let c = r#"{"CountRows":{"multiplicity":"All"}}"#;
    for preset in Preset::ALL {
        for mode in ["Stable", "Relaxed"] {
            for grouping in [
                GLOBAL,
                r#"{"Global":{"empty":"Emit"}}"#,
                r#"{"Keys":["x"]}"#,
            ] {
                verify(&extend(preset, c, mode, grouping));
            }
        }
    }
}
#[test]
fn exact_percentile_precision_survives_catalogue_transport() {
    for preset in Preset::ALL {
        let c = |value: &str| {
            format!(
                r#"{{"Percentile":{{"aggregator":"ContinuousDistinct","input":{X},"percentile":"{value}"}}}}"#
            )
        };
        let simple = extend(preset, &c("0.5"), "Stable", GLOBAL);
        let precise = extend(
            preset,
            &c("0.50000000000000000000000000000000000001"),
            "Stable",
            GLOBAL,
        );
        assert_ne!(simple.digest(), precise.digest());
        verify(&simple);
        verify(&precise);
    }
}
#[test]
fn row_tuple_and_unary_counts_have_distinct_catalogue_identities() {
    let row = r#"{"CountRows":{"multiplicity":"Distinct"}}"#;
    let tuple = format!(r#"{{"CountTuple":{{"multiplicity":"Distinct","inputs":[{X},{Y}]}}}}"#);
    let unary = format!(r#"{{"Fold":{{"aggregator":"CountDistinct","input":{X}}}}}"#);
    for preset in Preset::ALL {
        let a = extend(preset, row, "Relaxed", GLOBAL);
        let b = extend(preset, &tuple, "Relaxed", GLOBAL);
        let c = extend(preset, &unary, "Relaxed", GLOBAL);
        assert_ne!(a.digest(), b.digest());
        assert_ne!(a.digest(), c.digest());
        assert_ne!(b.digest(), c.digest());
        verify(&a);
        verify(&b);
        verify(&c);
    }
}
#[test]
fn legacy_aggregate_wire_fields_are_rejected_at_the_consumer_boundary() {
    let legacy = r#"{"result_var":"out","aggregator":"CountAll","input_var":"x","group_by":[],"inner_body":[{"Positive":{"predicate":"urn:adoption:rows","terms":[{"Variable":"x"}]}}]}"#;
    assert!(serde_json::from_str::<AggregateBody>(legacy).is_err());
}
#[test]
fn nested_timezone_targets_preserve_catalogue_generation_evidence() {
    for preset in Preset::ALL {
        let base = preset
            .program()
            .check_weak_acyclicity()
            .unwrap()
            .special_edges();
        for generator in ["Now", "Rand", "Uuid", "StrUuid", "FreshBNode"] {
            let c = format!(
                r#"{{"CountTuple":{{"multiplicity":"All","inputs":[{FIXED},{{"ToTimezone":{{"value":{FIXED},"timezone":"{generator}"}}}}]}}}}"#
            );
            let p = extend(preset, &c, "Stable", GLOBAL);
            assert_eq!(p.check_weak_acyclicity().unwrap().special_edges(), base + 2);
            verify(&p);
        }
    }
}
#[test]
fn existing_catalogues_are_the_positive_control() {
    for preset in Preset::ALL {
        verify(&preset.program());
    }
}
