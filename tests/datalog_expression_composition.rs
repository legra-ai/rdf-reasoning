//! Catalogue composition admits exact model contracts without claiming execution.
use datalog_structural_model::{
    Atom, BindExpr, DatalogCapabilities, DatalogFeature, DatalogProfile, EqualityMode, Literal,
    PredicateSymbol, ProfileCheckError, Program, Rule, Term, VariableSymbol,
};
use rdf_reasoning::Preset;

const COMPOSED: &str = r#"{"If":{"condition":{"Boolean":{"SameTerm":[{"Coalesce":[{"Div":[{"Term":{"Variable":"x"}},{"Term":{"Constant":"zero"}}]},{"Term":{"Constant":"fallback"}}]},{"Term":{"Constant":"expected"}}]}},"then_branch":{"Term":{"Variable":"x"}},"else_branch":{"Term":{"Constant":"otherwise"}}}}"#;

fn extension(expression: &str, recursive: bool) -> Program {
    let atom = |name: &str, variable: &str| Atom {
        predicate: PredicateSymbol::new(format!("urn:consumer:expression:{name}")),
        terms: vec![Term::Variable(VariableSymbol::new(variable))],
    };
    Program::try_new(vec![Rule::new(
        atom(if recursive { "input" } else { "output" }, "out"),
        vec![
            Literal::Positive(atom("input", "x")),
            Literal::Bind {
                var: VariableSymbol::new("out"),
                expr: serde_json::from_str::<BindExpr>(expression).unwrap(),
            },
        ],
    )])
    .unwrap()
}

fn catalogues(extension: &Program) -> impl Iterator<Item = Program> + '_ {
    // bounded: fixed finite published preset rules plus one authored rule.
    Preset::ALL.iter().map(|preset| {
        let mut program = preset.program();
        program.rules.extend(extension.rules.clone());
        program.validate().unwrap();
        program
    })
}

fn round_trip(program: &Program) {
    let json: Program = serde_json::from_str(&serde_json::to_string(program).unwrap()).unwrap();
    let binary: Program = postcard::from_bytes(&postcard::to_allocvec(program).unwrap()).unwrap();
    for decoded in [json, binary] {
        assert_eq!(&decoded, program);
        assert_eq!(decoded.digest(), program.digest());
    }
}

#[test]
fn composed_conditionals_round_trip_with_every_catalogue() {
    for program in catalogues(&extension(COMPOSED, false)) {
        round_trip(&program);
        program
            .validate_for(&DatalogProfile::new(
                program.required_capabilities(),
                EqualityMode::Default,
            ))
            .unwrap();
    }
}

#[test]
fn exact_nested_operations_cannot_be_replaced_by_equality_support() {
    for feature in [r#"{"Filter":"SameTerm"}"#, r#"{"Binding":"Div"}"#] {
        let feature: DatalogFeature = serde_json::from_str(feature).unwrap();
        for program in catalogues(&extension(COMPOSED, false)) {
            let supported = program
                .required_capabilities()
                .iter()
                .filter(|candidate| **candidate != feature)
                .fold(DatalogCapabilities::positive(), |caps, candidate| {
                    caps.with(*candidate)
                });
            let equality: DatalogFeature = serde_json::from_str(r#"{"Filter":"Eq"}"#).unwrap();
            match program.validate_for(&DatalogProfile::new(
                supported.with(equality),
                EqualityMode::Default,
            )) {
                Err(ProfileCheckError::Unsupported(error)) => assert_eq!(
                    error.missing(),
                    &DatalogCapabilities::positive().with(feature)
                ),
                result => panic!("expected exact nested capability rejection: {result:?}"),
            }
        }
    }
}

#[test]
fn unselected_branch_variables_remain_unsafe_in_checked_catalogue_transport() {
    for mut program in catalogues(&extension(COMPOSED, false)) {
        let last = program.rules.last_mut().unwrap();
        let Literal::Bind { expr, .. } = &mut last.body[1] else {
            panic!("expected authored binding")
        };
        *expr = serde_json::from_str(
            &COMPOSED
                .replace("otherwise", "missing")
                .replace(r#"{"Constant":"missing"}"#, r#"{"Variable":"missing"}"#),
        )
        .unwrap();
        assert!(program.validate().is_err());
        assert!(
            serde_json::from_str::<Program>(&serde_json::to_string(&program).unwrap()).is_err()
        );
        assert!(
            postcard::from_bytes::<Program>(&postcard::to_allocvec(&program).unwrap()).is_err()
        );
    }
}

#[test]
fn conditional_clock_branches_remain_visible_to_termination_analysis() {
    let clocked = COMPOSED.replace(r#"{"Term":{"Constant":"otherwise"}}"#, r#""Now""#);
    for program in catalogues(&extension(&clocked, true)) {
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
fn existing_identity_bindings_keep_catalogue_transport() {
    for program in catalogues(&extension(r#"{"Term":{"Variable":"x"}}"#, false)) {
        round_trip(&program);
    }
}
