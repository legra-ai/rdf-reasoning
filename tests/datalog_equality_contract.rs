//! Catalogue extensions retain the selected equality regime in termination evidence.
use datalog_structural_model::{
    ArgumentPosition, Atom, BindExpr, ConstantSymbol, DatalogCapabilities, DatalogProfile,
    EqualityMode, LawVersion, Literal, PredicateSymbol, ProfileCheckError, Program, Rule,
    SpecialEdge, Term, TerminationCriterion, TerminationViolation, VariableSymbol, WeakAcyclicity,
};
use rdf_reasoning::Preset;
use serde::{Deserialize, Serialize};

fn variable(name: &str) -> Term {
    Term::Variable(VariableSymbol::new(name))
}
fn constant(name: &str) -> Term {
    Term::Constant(ConstantSymbol::new(name))
}
fn tagged(preset: &Preset, output: Term, binding: Option<BindExpr>) -> Program {
    let mut program = preset.program();
    // bounded: one custom rule added to each finite catalogue.
    let mut body = vec![Literal::Positive(Atom {
        predicate: PredicateSymbol::new("urn:consumer:tagged"),
        terms: vec![variable("x"), constant("urn:consumer:seed")],
    })];
    if let Some(expr) = binding {
        body.push(Literal::Bind {
            var: VariableSymbol::new("generated"),
            expr,
        });
    }
    program.rules.push(Rule::new(
        Atom {
            predicate: PredicateSymbol::new("urn:consumer:tagged"),
            terms: vec![output, constant("urn:consumer:derived")],
        },
        body,
    ));
    program
}
fn profile(mode: EqualityMode) -> DatalogProfile {
    // This is a language-analysis contract, not an engine-support declaration.
    DatalogProfile::new(DatalogCapabilities::all_model_features(), mode)
}
fn skolem() -> Term {
    Term::Skolem {
        name: ConstantSymbol::new("next"),
        args: vec![variable("x")],
    }
}
fn assert_equality_cycle(program: &Program) {
    program
        .validate_for(&profile(EqualityMode::Default))
        .unwrap();
    assert!(
        matches!(
            program.validate_for(&profile(EqualityMode::SameAs)),
            Err(ProfileCheckError::TerminationUncertified(_))
        ),
        "equality can merge the tags and make value invention recursive"
    );
}
fn violation() -> TerminationViolation {
    let atom = |term| Atom {
        predicate: PredicateSymbol::new("urn:consumer:cycle"),
        terms: vec![term],
    };
    Program::try_new(vec![Rule::positive(
        atom(skolem()),
        vec![atom(variable("x"))],
    )])
    .unwrap()
    .check_weak_acyclicity()
    .unwrap_err()
}

#[test]
fn catalogue_skolem_extensions_use_the_profile_equality_regime() {
    for preset in Preset::ALL {
        assert_equality_cycle(&tagged(preset, skolem(), None));
    }
}
#[test]
fn catalogue_binding_extensions_use_the_profile_equality_regime() {
    for preset in Preset::ALL {
        let expression = BindExpr::Concat(vec![
            BindExpr::Str(Box::new(BindExpr::Term(variable("x")))),
            BindExpr::Term(constant("suffix")),
        ]);
        assert_equality_cycle(&tagged(preset, variable("generated"), Some(expression)));
    }
}
#[test]
fn constant_output_extensions_remain_finite_under_equality() {
    for preset in Preset::ALL {
        let program = tagged(preset, constant("fixed"), None);
        program
            .validate_for(&profile(EqualityMode::SameAs))
            .unwrap();
        let certificate = program
            .check_weak_acyclicity_with_equality_mode(EqualityMode::SameAs)
            .unwrap();
        assert_eq!(certificate.law_version().get(), 4);
        assert_eq!(certificate.equality_mode(), EqualityMode::SameAs);
        let nested = vec![vec![certificate]];
        assert_eq!(
            serde_json::from_str::<Vec<Vec<WeakAcyclicity>>>(
                &serde_json::to_string(&nested).unwrap()
            )
            .unwrap(),
            nested
        );
        assert_eq!(
            postcard::from_bytes::<Vec<Vec<WeakAcyclicity>>>(
                &postcard::to_allocvec(&nested).unwrap()
            )
            .unwrap(),
            nested
        );
    }
}

// Project only producing identity here; the actual report decoders check the full shape.
#[derive(Deserialize)]
struct EvidenceIdentity {
    law_version: LawVersion,
    equality_mode: EqualityMode,
}
#[test]
fn catalogue_certificates_serialize_their_producing_law_and_mode() {
    for preset in Preset::ALL {
        let certificate = preset.program().check_weak_acyclicity().unwrap();
        let identity: EvidenceIdentity =
            serde_json::from_str(&serde_json::to_string(&certificate).unwrap()).unwrap();
        assert_eq!(identity.law_version.get(), 4);
        assert_eq!(identity.equality_mode, EqualityMode::Default);
    }
}
#[test]
fn violations_serialize_their_producing_law_and_mode() {
    let identity: EvidenceIdentity =
        serde_json::from_str(&serde_json::to_string(&violation()).unwrap()).unwrap();
    assert_eq!(identity.law_version.get(), 4);
    assert_eq!(identity.equality_mode, EqualityMode::Default);
}

#[derive(Serialize)]
struct CertificateWithoutMode<'a> {
    law_version: LawVersion,
    positions: usize,
    special_edges: usize,
    skolem_depth: usize,
    deepest: Option<&'a ArgumentPosition>,
}
fn without_mode(value: &WeakAcyclicity) -> CertificateWithoutMode<'_> {
    CertificateWithoutMode {
        law_version: value.criterion().law_version(),
        positions: value.positions(),
        special_edges: value.special_edges(),
        skolem_depth: value.skolem_depth(),
        deepest: value.deepest(),
    }
}
#[derive(Serialize)]
struct ViolationWithoutMode<'a> {
    law_version: LawVersion,
    criterion: TerminationCriterion,
    edge: &'a SpecialEdge,
    // bounded: one component of a finite authored program.
    component: &'a [ArgumentPosition],
}
fn violation_without_mode(value: &TerminationViolation) -> ViolationWithoutMode<'_> {
    ViolationWithoutMode {
        law_version: value.criterion().law_version(),
        criterion: value.criterion(),
        edge: value.edge(),
        component: value.component(),
    }
}
#[test]
fn nested_json_certificates_require_a_recorded_equality_mode() {
    let value = Preset::None.program().check_weak_acyclicity().unwrap();
    let bytes = serde_json::to_string(&vec![vec![without_mode(&value)]]).unwrap();
    assert!(serde_json::from_str::<Vec<Vec<WeakAcyclicity>>>(&bytes).is_err());
}
#[test]
fn nested_postcard_certificates_require_a_recorded_equality_mode() {
    let value = Preset::None.program().check_weak_acyclicity().unwrap();
    let bytes = postcard::to_allocvec(&vec![vec![without_mode(&value)]]).unwrap();
    assert!(postcard::from_bytes::<Vec<Vec<WeakAcyclicity>>>(&bytes).is_err());
}
#[test]
fn nested_json_violations_require_a_recorded_equality_mode() {
    let value = violation();
    let bytes = serde_json::to_string(&vec![vec![violation_without_mode(&value)]]).unwrap();
    assert!(serde_json::from_str::<Vec<Vec<TerminationViolation>>>(&bytes).is_err());
}
#[test]
fn nested_postcard_violations_require_a_recorded_equality_mode() {
    let value = violation();
    let bytes = postcard::to_allocvec(&vec![vec![violation_without_mode(&value)]]).unwrap();
    assert!(postcard::from_bytes::<Vec<Vec<TerminationViolation>>>(&bytes).is_err());
}
