//! Definedness admission and static safety; no expression evaluation is asserted.
use datalog_structural_model::*;
use rdf_reasoning::Preset;
fn extend(preset: &Preset, name: &str, operand: &str) -> Program {
    let expr: BindExpr = serde_json::from_str(&format!(r#"{{"Boolean":{{"{name}":{operand}}}}}"#))
        .expect("missing definedness contract");
    let mut p = preset.program();
    p.rules.push(Rule::new(
        Atom {
            predicate: PredicateSymbol::new("urn:adoption:definedness-result"),
            terms: vec![Term::Variable(VariableSymbol::new("out"))],
        },
        vec![
            Literal::Positive(Atom {
                predicate: PredicateSymbol::new("urn:adoption:definedness-input"),
                terms: vec![Term::Variable(VariableSymbol::new("x"))],
            }),
            Literal::Bind {
                var: VariableSymbol::new("out"),
                expr,
            },
        ],
    ));
    p
}
const X: &str = r#"{"Term":{"Variable":"x"}}"#;
fn verify(p: &Program) {
    p.validate_for(&DatalogProfile::new(
        p.required_capabilities(),
        EqualityMode::Default,
    ))
    .unwrap();
    let json: Program = serde_json::from_str(&serde_json::to_string(p).unwrap()).unwrap();
    let bin: Program = postcard::from_bytes(&postcard::to_allocvec(p).unwrap()).unwrap();
    assert_eq!(json, *p);
    assert_eq!(bin, *p);
    assert_eq!(bin.digest(), p.digest());
}
#[test]
fn catalogue_extensions_retain_value_and_undefined_operand_contexts() {
    for preset in Preset::ALL {
        let value = extend(preset, "Bound", X);
        let undefined = extend(preset, "Bound", r#"{"Coalesce":[]}"#);
        assert_ne!(value.digest(), undefined.digest());
        verify(&value);
        verify(&undefined);
    }
}
#[test]
fn literal_classification_does_not_admit_definedness_in_catalogues() {
    let kind: FilterKind = serde_json::from_str("\"Bound\"").unwrap();
    let missing = DatalogFeature::Filter(kind);
    for preset in Preset::ALL {
        let p = extend(preset, "Bound", X);
        let mut supported =
            DatalogCapabilities::positive().with(DatalogFeature::Filter(FilterKind::IsLiteral));
        for f in p.required_capabilities().iter() {
            if *f != missing {
                supported = supported.with(*f);
            }
        }
        match p.validate_for(&DatalogProfile::new(supported, EqualityMode::Default)) {
            Err(ProfileCheckError::Unsupported(error)) => assert_eq!(
                error.missing(),
                &DatalogCapabilities::positive().with(missing)
            ),
            other => panic!("incorrect definedness admission {other:?}"),
        }
    }
}
#[test]
fn definedness_does_not_admit_unbound_rule_variables() {
    let ghost = r#"{"Term":{"Variable":"ghost"}}"#;
    for preset in Preset::ALL {
        let p = extend(preset, "Bound", ghost);
        assert!(matches!(
            p.validate(),
            Err(ProgramValidationError::UnsafeBind { .. })
        ));
        assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
        assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
    }
}
#[test]
fn existing_literal_classification_is_the_positive_control() {
    for preset in Preset::ALL {
        verify(&extend(preset, "IsLiteral", X));
    }
}
