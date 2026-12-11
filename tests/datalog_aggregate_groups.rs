//! Catalogue admission of shared groups, independent of execution.
use datalog_structural_model::*;
use rdf_reasoning::Preset;

const X: &str = r#"{"Term":{"Variable":"x"}}"#;
const GLOBAL: &str = r#"{"Global":{"empty":"Omit"}}"#;
fn binding(target: &str, input: &str, mode: &str) -> String {
    format!(
        r#"{{"result_var":"{target}","computation":{{"Fold":{{"aggregator":"SumAll","input":{input}}}}},"mode":"{mode}"}}"#
    )
}
fn group(bindings: &str, grouping: &str) -> String {
    format!(
        r#"{{"bindings":[{bindings}],"grouping":{grouping},"inner_body":[{{"Positive":{{"predicate":"urn:adoption:rows","terms":[{{"Variable":"x"}},{{"Variable":"y"}}]}}}}]}}"#
    )
}
fn extension(preset: &Preset, body: &str, exports: &[&str]) -> Program {
    let body: AggregateBody = serde_json::from_str(body).expect("shared group contract missing");
    let mut program = preset.program();
    // bounded: at most two authored result slots, never input rows.
    let terms = exports
        .iter()
        .map(|v| Term::Variable(VariableSymbol::new(*v)))
        .collect();
    program.rules.push(Rule::new(
        Atom {
            predicate: PredicateSymbol::new("urn:adoption:out"),
            terms,
        },
        vec![Literal::Aggregate(body)],
    ));
    program
}
fn verify(program: &Program) {
    program
        .validate_for(&DatalogProfile::new(
            program.required_capabilities(),
            EqualityMode::Default,
        ))
        .unwrap();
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
fn zero_results_project_catalogue_group_keys_without_a_dummy_aggregate() {
    for preset in Preset::ALL {
        verify(&extension(preset, &group("", r#"{"Keys":["x"]}"#), &["x"]));
    }
}
#[test]
fn zero_result_global_groups_retain_the_explicit_empty_input_policy() {
    for preset in Preset::ALL {
        let omit = extension(preset, &group("", GLOBAL), &[]);
        let emit = extension(preset, &group("", r#"{"Global":{"empty":"Emit"}}"#), &[]);
        verify(&omit);
        verify(&emit);
        assert_ne!(omit.digest(), emit.digest());
    }
}
#[test]
fn mixed_modes_and_binding_order_survive_each_catalogue_boundary() {
    let a = binding("a", X, "Stable");
    let b = binding("b", X, "Relaxed");
    for preset in Preset::ALL {
        let ab = extension(preset, &group(&format!("{a},{b}"), GLOBAL), &["a", "b"]);
        let ba = extension(preset, &group(&format!("{b},{a}"), GLOBAL), &["a", "b"]);
        verify(&ab);
        verify(&ba);
        assert_ne!(ab.digest(), ba.digest());
        let duplicate = extension(preset, &group(&format!("{a},{a}"), GLOBAL), &["a"]);
        assert!(duplicate.validate().is_err());
        let dependent = binding("b", r#"{"Term":{"Variable":"a"}}"#, "Relaxed");
        let invalid = extension(preset, &group(&format!("{a},{dependent}"), GLOBAL), &["b"]);
        assert!(invalid.validate().is_err());
    }
}
#[test]
fn one_result_generator_does_not_taint_an_independent_shared_result() {
    let a = binding("a", X, "Stable");
    for generator in ["Now", "Rand", "Uuid", "StrUuid", "FreshBNode"] {
        let b = binding("b", &format!("\"{generator}\""), "Relaxed");
        for preset in Preset::ALL {
            let base = preset
                .program()
                .check_weak_acyclicity()
                .unwrap()
                .special_edges();
            for ordered in [format!("{a},{b}"), format!("{b},{a}")] {
                let copied = extension(preset, &group(&ordered, GLOBAL), &["a"]);
                let generated = extension(preset, &group(&ordered, GLOBAL), &["b"]);
                verify(&copied);
                verify(&generated);
                assert_eq!(
                    copied.check_weak_acyclicity().unwrap().special_edges(),
                    base + 1
                );
                assert_eq!(
                    generated.check_weak_acyclicity().unwrap().special_edges(),
                    base + 2
                );
            }
        }
    }
}
#[test]
fn existing_catalogues_and_primitive_scalar_transport_are_positive_controls() {
    for preset in Preset::ALL {
        verify(&preset.program());
    }
    for name in ["CastInteger", "CastString"] {
        let expr: BindExpr =
            serde_json::from_str(&format!(r#"{{"{name}":{{"Term":{{"Constant":"1"}}}}}}"#))
                .unwrap();
        let binary: BindExpr =
            postcard::from_bytes(&postcard::to_allocvec(&expr).unwrap()).unwrap();
        assert_eq!(expr, binary);
    }
}
