//! Prospective predicate transport and admission; no RDF term evaluation is asserted.
use datalog_structural_model::*;
use rdf_reasoning::Preset;
fn extend(preset: &Preset, name: &str) -> Program {
    let expr: BindExpr = serde_json::from_str(&format!(
        r#"{{"Boolean":{{"{name}":{{"Term":{{"Variable":"x"}}}}}}}}"#
    ))
    .expect("missing exact numeric predicate");
    let mut p = preset.program();
    p.rules.push(Rule::new(
        Atom {
            predicate: PredicateSymbol::new("urn:adoption:numeric-result"),
            terms: vec![Term::Variable(VariableSymbol::new("out"))],
        },
        vec![
            Literal::Positive(Atom {
                predicate: PredicateSymbol::new("urn:adoption:numeric-input"),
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
fn catalogue_extensions_preserve_distinct_integer_and_decimal_predicates() {
    for preset in Preset::ALL {
        let integer = extend(preset, "IsInteger");
        let decimal = extend(preset, "IsDecimal");
        assert_ne!(integer.digest(), decimal.digest());
        verify(&integer);
        verify(&decimal);
    }
}
#[test]
fn numeric_or_sibling_admission_does_not_cover_the_required_exact_predicate() {
    for preset in Preset::ALL {
        for (name, sibling) in [("IsInteger", "IsDecimal"), ("IsDecimal", "IsInteger")] {
            let kind: FilterKind = serde_json::from_str(&format!("\"{name}\"")).unwrap();
            let other: FilterKind = serde_json::from_str(&format!("\"{sibling}\"")).unwrap();
            let missing = DatalogFeature::Filter(kind);
            let p = extend(preset, name);
            let mut supported = DatalogCapabilities::positive()
                .with(DatalogFeature::Filter(FilterKind::IsNumeric))
                .with(DatalogFeature::Filter(other));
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
                other => panic!("incorrect consumer admission {other:?}"),
            }
        }
    }
}
#[test]
fn existing_numeric_predicate_is_the_positive_control() {
    for preset in Preset::ALL {
        verify(&extend(preset, "IsNumeric"));
    }
}
