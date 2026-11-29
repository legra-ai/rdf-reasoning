//! Catalogue extensions must not reuse obsolete termination evidence.

use datalog_structural_model::{
    ArgumentPosition, Atom, BindExpr, Literal, PredicateSymbol, Program, Rule, Term,
    TerminationViolation, VariableSymbol, WeakAcyclicity,
};
use rdf_reasoning::Preset;

fn variable(name: &str) -> Term {
    Term::Variable(VariableSymbol::new(name))
}

fn atom(name: &str, term: Term) -> Atom {
    Atom {
        predicate: PredicateSymbol::new(name),
        terms: vec![term],
    }
}

fn extension(preset: &Preset, expression: BindExpr, recursive: bool) -> Program {
    let mut program = preset.program();
    // bounded: two additional authored rules per finite catalogue.
    program.rules.push(Rule::new(
        atom("urn:test:clock-output", variable("observed")),
        vec![
            Literal::Positive(atom("urn:test:clock-input", variable("previous"))),
            Literal::Bind {
                var: VariableSymbol::new("observed"),
                expr: expression,
            },
        ],
    ));
    if recursive {
        program.rules.push(Rule::positive(
            atom("urn:test:clock-input", variable("copied")),
            vec![atom("urn:test:clock-output", variable("copied"))],
        ));
    }
    program
}

#[test]
fn recursive_clock_extensions_do_not_receive_finite_closure_certificates() {
    for preset in Preset::ALL {
        let program = extension(preset, BindExpr::Now, true);
        program.validate().unwrap();
        assert!(program.check_weak_acyclicity().is_err());
    }
}

#[test]
fn wrapping_clock_values_in_a_pure_expression_does_not_restore_a_certificate() {
    for preset in Preset::ALL {
        let program = extension(preset, BindExpr::Str(Box::new(BindExpr::Now)), true);
        program.validate().unwrap();
        assert!(program.check_weak_acyclicity().is_err());
    }
}

#[test]
fn noninventing_recursion_and_acyclic_clocks_keep_valid_certificates() {
    for preset in Preset::ALL {
        let mut copy_cycle = preset.program();
        copy_cycle.rules.extend([
            Rule::positive(
                atom("urn:test:clock-output", variable("copied")),
                vec![atom("urn:test:clock-input", variable("copied"))],
            ),
            Rule::positive(
                atom("urn:test:clock-input", variable("copied")),
                vec![atom("urn:test:clock-output", variable("copied"))],
            ),
        ]);
        for program in [copy_cycle, extension(preset, BindExpr::Now, false)] {
            program.validate().unwrap();
            let certificate = program.check_weak_acyclicity().unwrap();
            assert_eq!(
                serde_json::from_str::<WeakAcyclicity>(
                    &serde_json::to_string(&certificate).unwrap()
                )
                .unwrap(),
                certificate
            );
            assert_eq!(
                postcard::from_bytes::<WeakAcyclicity>(
                    &postcard::to_allocvec(&certificate).unwrap()
                )
                .unwrap(),
                certificate
            );
        }
    }
}

#[test]
fn catalogue_certificates_explicitly_identify_the_clock_aware_law() {
    for preset in Preset::ALL {
        let certificate = preset.program().check_weak_acyclicity().unwrap();
        let json = serde_json::to_value(&certificate).unwrap();
        assert_eq!(json["law_version"], 2);
        assert_eq!(certificate.criterion().law_version().get(), 2);
    }
}

#[test]
fn lawless_json_evidence_cannot_be_relabelled_as_a_current_certificate() {
    let certificate = Preset::None.program().check_weak_acyclicity().unwrap();
    let mut legacy = serde_json::to_value(certificate).unwrap();
    legacy.as_object_mut().unwrap().remove("law_version");
    assert!(serde_json::from_value::<WeakAcyclicity>(legacy).is_err());
}

#[test]
fn lawless_postcard_evidence_cannot_be_relabelled_as_a_current_certificate() {
    // The old empty-program evidence encoded these four fields without a law.
    let legacy =
        postcard::to_allocvec(&(0_usize, 0_usize, 0_usize, None::<ArgumentPosition>)).unwrap();
    assert!(postcard::from_bytes::<WeakAcyclicity>(&legacy).is_err());
}

#[test]
fn lawless_json_violations_cannot_be_relabelled_as_current_evidence() {
    let violation = extension(
        &Preset::RdfsCore,
        BindExpr::Str(Box::new(BindExpr::Term(variable("previous")))),
        true,
    )
    .check_weak_acyclicity()
    .unwrap_err();
    let mut legacy = serde_json::to_value(violation).unwrap();
    legacy.as_object_mut().unwrap().remove("law_version");
    assert!(serde_json::from_value::<TerminationViolation>(legacy).is_err());
}

#[test]
fn lawless_postcard_violations_cannot_be_relabelled_as_current_evidence() {
    let violation = extension(
        &Preset::RdfsCore,
        BindExpr::Str(Box::new(BindExpr::Term(variable("previous")))),
        true,
    )
    .check_weak_acyclicity()
    .unwrap_err();
    let legacy = postcard::to_allocvec(&(
        violation.criterion(),
        violation.edge(),
        violation.component(),
    ))
    .unwrap();
    assert!(postcard::from_bytes::<TerminationViolation>(&legacy).is_err());
}
