//! Shared model selection remains explicit across RDF catalogue boundaries.
use datalog_structural_model::{
    Atom, BindExpr, DatalogCapabilities, DatalogFeature, DatalogProfile, EqualityMode, Literal,
    PredicateSymbol, ProfileCheckError, Program, Rule, Term, VariableSymbol,
};
use rdf_reasoning::Preset;

const ORDERED: &str =
    r#"{"Coalesce":[{"Term":{"Constant":"first"}},{"Term":{"Constant":"second"}}]}"#;
const CLOCKED: &str = r#"{"Coalesce":["Now",{"Term":{"Variable":"x"}}]}"#;

fn extension(expression: BindExpr, recursive: bool) -> Program {
    let atom = |predicate: &str, variable: &str| Atom {
        predicate: PredicateSymbol::new(format!("urn:consumer:coalesce:{predicate}")),
        terms: vec![Term::Variable(VariableSymbol::new(variable))],
    };
    Program::try_new(vec![Rule::new(
        atom(if recursive { "input" } else { "output" }, "out"),
        vec![
            Literal::Positive(atom("input", "x")),
            Literal::Bind {
                var: VariableSymbol::new("out"),
                expr: expression,
            },
        ],
    )])
    .unwrap()
}

fn catalogues(extension: &Program) -> impl Iterator<Item = Program> + '_ {
    // bounded: finite authored rules for each fixed published preset.
    Preset::ALL.iter().map(|preset| {
        let mut program = preset.program();
        program.rules.extend(extension.rules.clone());
        program.validate().unwrap();
        program
    })
}

fn round_trip(program: &Program) {
    let json = serde_json::to_string(program).unwrap();
    let decoded: Program = serde_json::from_str(&json).unwrap();
    assert_eq!(&decoded, program);
    assert_eq!(decoded.digest(), program.digest());
    let decoded: Program = postcard::from_bytes(&postcard::to_allocvec(program).unwrap()).unwrap();
    assert_eq!(&decoded, program);
    assert_eq!(decoded.digest(), program.digest());
}

#[test]
fn authored_coalesce_rules_round_trip_with_every_catalogue() {
    let expression: BindExpr = serde_json::from_str(ORDERED).unwrap();
    for program in catalogues(&extension(expression, false)) {
        round_trip(&program);
    }
}

#[test]
fn authored_coalesce_requires_its_exact_capability() {
    let feature: DatalogFeature = serde_json::from_str(r#"{"Binding":"Coalesce"}"#).unwrap();
    let expression: BindExpr = serde_json::from_str(ORDERED).unwrap();
    let without = DatalogCapabilities::all_model_features()
        .iter()
        .filter(|candidate| **candidate != feature)
        .fold(DatalogCapabilities::positive(), |caps, candidate| {
            caps.with(*candidate)
        });
    for program in catalogues(&extension(expression, false)) {
        match program.validate_for(&DatalogProfile::new(without.clone(), EqualityMode::Default)) {
            Err(ProfileCheckError::Unsupported(missing)) => {
                assert_eq!(
                    missing.missing(),
                    &DatalogCapabilities::positive().with(feature)
                );
            }
            other => panic!("expected exact capability rejection, got {other:?}"),
        }
        program
            .validate_for(&DatalogProfile::new(
                without.clone().with(feature),
                EqualityMode::Default,
            ))
            .unwrap();
    }
}

#[test]
fn coalesce_cannot_hide_recursive_clock_dependence_from_catalogue_validation() {
    let expression: BindExpr = serde_json::from_str(CLOCKED).unwrap();
    for program in catalogues(&extension(expression, true)) {
        for mode in [EqualityMode::Default, EqualityMode::SameAs] {
            assert!(
                program
                    .check_weak_acyclicity_with_equality_mode(mode)
                    .is_err()
            );
        }
    }
}

#[test]
fn a_later_coalesce_operand_cannot_hide_an_unbound_variable() {
    let expression: BindExpr = serde_json::from_str(
        r#"{"Coalesce":[{"Term":{"Constant":"first"}},{"Term":{"Variable":"missing"}}]}"#,
    )
    .unwrap();
    let atom = Atom {
        predicate: PredicateSymbol::new("urn:consumer:coalesce:output"),
        terms: vec![Term::Variable(VariableSymbol::new("out"))],
    };
    assert!(
        Program::try_new(vec![Rule::new(
            atom,
            vec![Literal::Bind {
                var: VariableSymbol::new("out"),
                expr: expression,
            }]
        )])
        .is_err()
    );
}

#[test]
fn existing_identity_rules_keep_their_catalogue_transport() {
    let expression: BindExpr = serde_json::from_str(r#"{"Term":{"Variable":"x"}}"#).unwrap();
    for program in catalogues(&extension(expression, false)) {
        round_trip(&program);
    }
}
