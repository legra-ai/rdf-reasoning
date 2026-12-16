//! Shared ordered aggregate contracts cross real catalogue program boundaries.
use datalog_structural_model::*;
use rdf_reasoning::Preset;
use serde_json::{Value, json};

fn input() -> Value {
    json!({"Term": {"Variable": "x"}})
}
fn extension(preset: &Preset, computation: Value, mode: &str) -> Program {
    let body: AggregateBody = serde_json::from_value(json!({
        "bindings": [{"result_var": "result", "computation": computation, "mode": mode}],
        "grouping": {"Global": {"empty": "Emit"}},
        "inner_body": [{"Positive": {"predicate": "urn:consumer:ordered-input", "terms": [
            {"Variable": "x"}, {"Variable": "y"}
        ]}}]
    }))
    .expect("published model must retain the ordered aggregate contract");
    let mut program = preset.program();
    program.rules.push(Rule::new(
        Atom {
            predicate: PredicateSymbol::new("urn:consumer:ordered-output"),
            terms: vec![Term::Variable(VariableSymbol::new("result"))],
        },
        vec![Literal::Aggregate(body)],
    ));
    program
}
fn verify(program: &Program) {
    let features = program.required_capabilities();
    program
        .validate_for(&DatalogProfile::new(
            features.clone(),
            EqualityMode::Default,
        ))
        .unwrap();
    assert!(
        program
            .validate_for(&DatalogProfile::new(features, EqualityMode::SameAs))
            .is_err()
    );
    let json: Program = serde_json::from_str(&serde_json::to_string(program).unwrap()).unwrap();
    let binary: Program = postcard::from_bytes(&postcard::to_allocvec(program).unwrap()).unwrap();
    assert_eq!(json, *program);
    assert_eq!(binary, *program);
    assert_eq!(binary.digest(), program.digest());
    assert_eq!(
        binary.check_weak_acyclicity(),
        program.check_weak_acyclicity()
    );
}

#[test]
fn sampling_contracts_survive_each_catalogue_program_boundary() {
    for preset in Preset::ALL {
        for suffix in ["All", "Distinct"] {
            // bounded: three authored computations, never input result rows.
            let forms = [
                json!({"Fold": {"aggregator": format!("Sample{suffix}"), "input": input()}}),
                json!({"Keyed": {"aggregator": format!("SampleArgMin{suffix}"), "value": input(), "key": {"Term": {"Variable": "y"}}}}),
                json!({"Keyed": {"aggregator": format!("SampleArgMax{suffix}"), "value": input(), "key": {"Term": {"Variable": "y"}}}}),
            ];
            for computation in forms {
                let stable = extension(preset, computation.clone(), "Stable");
                let relaxed = extension(preset, computation, "Relaxed");
                verify(&stable);
                verify(&relaxed);
                assert_ne!(stable.digest(), relaxed.digest());
            }
        }
    }
}

#[test]
fn concatenation_keeps_exact_separator_and_capability_identity() {
    for preset in Preset::ALL {
        for multiplicity in ["All", "Distinct"] {
            let mut identities = std::collections::BTreeSet::new();
            for separator in ["", " ", "λ\0|"] {
                let computation = json!({"GroupConcat": {
                    "multiplicity": multiplicity, "input": input(), "separator": separator
                }});
                let p = extension(preset, computation.clone(), "Stable");
                verify(&p);
                assert!(identities.insert(p.digest()));
                let requirements = serde_json::to_value(p.required_capabilities()).unwrap();
                assert!(
                    requirements
                        .as_array()
                        .unwrap()
                        .contains(&json!({"GroupConcat": multiplicity}))
                );
                let mut invalid = computation;
                invalid["GroupConcat"]
                    .as_object_mut()
                    .unwrap()
                    .remove("separator");
                assert!(serde_json::from_value::<AggregateComputation>(invalid).is_err());
            }
        }
    }
}

#[test]
fn concatenation_cannot_hide_an_unbound_local_operand() {
    for preset in Preset::ALL {
        let p = extension(
            preset,
            json!({"GroupConcat": {
                "multiplicity": "All", "input": {"Term": {"Variable": "missing"}}, "separator": ""
            }}),
            "Stable",
        );
        assert!(p.validate().is_err());
        assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
        assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
    }
}

#[test]
fn existing_sum_contract_is_the_consumer_positive_control() {
    for preset in Preset::ALL {
        preset.program().validate().unwrap();
        verify(&extension(
            preset,
            json!({"Fold": {
                "aggregator": "SumAll", "input": input()
            }}),
            "Stable",
        ));
    }
}
