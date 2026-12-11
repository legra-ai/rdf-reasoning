//! Catalogue extensions preserve per-call generation and law-bound evidence.
use datalog_structural_model::{
    ArgumentPosition, BindExpr, DatalogCapabilities, DatalogFeature, DatalogProfile, EqualityMode,
    Literal, PredicateSymbol, ProfileCheckError, Program, Rule, SpecialEdge, Term,
    TerminationCriterion, TerminationViolation, VariableSymbol, WeakAcyclicity,
};
use rdf_reasoning::Preset;

const GENERATORS: [&str; 4] = ["Rand", "Uuid", "StrUuid", "FreshBNode"];
fn variable(name: &str) -> Term {
    Term::Variable(VariableSymbol::new(name))
}
fn atom(name: &str, term: Term) -> datalog_structural_model::Atom {
    datalog_structural_model::Atom {
        predicate: PredicateSymbol::new(name),
        terms: vec![term],
    }
}
fn extension(preset: &Preset, expr: BindExpr, recursive: bool) -> Program {
    // bounded: one authored extension of one finite built-in catalogue.
    let mut program = preset.program();
    program.rules.push(Rule::new(
        atom("urn:test:generated", variable("generated")),
        vec![
            Literal::Bind {
                var: VariableSymbol::new("generated"),
                expr,
            },
            Literal::Positive(atom(
                if recursive {
                    "urn:test:generated"
                } else {
                    "urn:test:input"
                },
                variable("input"),
            )),
        ],
    ));
    program.validate().unwrap();
    program
}
fn generated(name: &str) -> BindExpr {
    serde_json::from_str(&format!("\"{name}\"")).unwrap()
}
fn round_trip(program: &Program) {
    let json: Program = serde_json::from_str(&serde_json::to_string(program).unwrap()).unwrap();
    let binary: Program = postcard::from_bytes(&postcard::to_allocvec(program).unwrap()).unwrap();
    assert_eq!(&json, program);
    assert_eq!(&binary, program);
    assert_eq!(program.digest(), binary.digest());
}

#[test]
fn every_catalogue_rejects_recursive_per_call_generation() {
    for preset in Preset::ALL {
        for name in GENERATORS {
            let program = extension(preset, generated(name), true);
            round_trip(&program);
            for mode in [EqualityMode::Default, EqualityMode::SameAs] {
                assert!(
                    program
                        .check_weak_acyclicity_with_equality_mode(mode)
                        .is_err()
                );
            }
        }
    }
}

#[test]
fn acyclic_generated_extensions_retain_exact_requirements_and_transport() {
    for preset in Preset::ALL {
        for name in GENERATORS {
            let expr = generated(name);
            let feature = DatalogFeature::Binding(expr.kind());
            let program = extension(preset, expr, false);
            round_trip(&program);
            assert!(program.required_capabilities().contains(&feature));
            let mut without = DatalogCapabilities::positive();
            for &requirement in program.required_capabilities().iter() {
                if requirement != feature {
                    without = without.with(requirement);
                }
            }
            match program.validate_for(&DatalogProfile::new(without, EqualityMode::Default)) {
                Err(ProfileCheckError::Unsupported(error)) => assert_eq!(
                    error.missing(),
                    &DatalogCapabilities::positive().with(feature),
                ),
                result => panic!("expected exact generator requirement: {result:?}"),
            }
            program
                .validate_for(&DatalogProfile::new(
                    program.required_capabilities(),
                    EqualityMode::Default,
                ))
                .unwrap();
            assert!(program.check_weak_acyclicity().unwrap().special_edges() > 0);
        }
    }
}

#[derive(serde::Serialize)]
struct CertificateWire<'a> {
    law_version: u32,
    equality_mode: EqualityMode,
    positions: usize,
    special_edges: usize,
    skolem_depth: usize,
    deepest: Option<&'a ArgumentPosition>,
}
#[derive(serde::Serialize)]
struct ViolationWire<'a> {
    law_version: u32,
    equality_mode: EqualityMode,
    criterion: TerminationCriterion,
    edge: &'a SpecialEdge,
    component: &'a [ArgumentPosition],
}

#[test]
fn law_five_certificates_are_rejected_with_otherwise_valid_producing_identity() {
    for preset in Preset::ALL {
        let certificate = preset.program().check_weak_acyclicity().unwrap();
        for law in [5, 6] {
            // bounded: one report nested twice to exercise checked loading.
            let wire = vec![vec![CertificateWire {
                law_version: law,
                equality_mode: certificate.equality_mode(),
                positions: certificate.positions(),
                special_edges: certificate.special_edges(),
                skolem_depth: certificate.skolem_depth(),
                deepest: certificate.deepest(),
            }]];
            let json = serde_json::to_string(&wire).unwrap();
            let bytes = postcard::to_allocvec(&wire).unwrap();
            assert_eq!(
                serde_json::from_str::<Vec<Vec<WeakAcyclicity>>>(&json).is_ok(),
                law == 6
            );
            assert_eq!(
                postcard::from_bytes::<Vec<Vec<WeakAcyclicity>>>(&bytes).is_ok(),
                law == 6
            );
        }
    }
}

#[test]
fn law_five_violations_are_rejected_with_otherwise_valid_producing_identity() {
    let program = extension(
        &Preset::None,
        BindExpr::Str(Box::new(BindExpr::Term(variable("input")))),
        true,
    );
    for mode in [EqualityMode::Default, EqualityMode::SameAs] {
        let violation = program
            .check_weak_acyclicity_with_equality_mode(mode)
            .unwrap_err();
        for law in [5, 6] {
            // bounded: one finite-program diagnostic nested twice.
            let wire = vec![vec![ViolationWire {
                law_version: law,
                equality_mode: violation.equality_mode(),
                criterion: violation.criterion(),
                edge: violation.edge(),
                component: violation.component(),
            }]];
            let json = serde_json::to_string(&wire).unwrap();
            let bytes = postcard::to_allocvec(&wire).unwrap();
            assert_eq!(
                serde_json::from_str::<Vec<Vec<TerminationViolation>>>(&json).is_ok(),
                law == 6
            );
            assert_eq!(
                postcard::from_bytes::<Vec<Vec<TerminationViolation>>>(&bytes).is_ok(),
                law == 6
            );
        }
    }
}

#[test]
fn ordinary_catalogue_term_bindings_are_the_acyclic_control() {
    for preset in Preset::ALL {
        let program = extension(preset, BindExpr::Term(variable("input")), false);
        round_trip(&program);
        program.check_weak_acyclicity().unwrap();
    }
}
