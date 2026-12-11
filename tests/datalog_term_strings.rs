//! Term conversion admission and transport; no value evaluation is asserted.
use datalog_structural_model::*;
use rdf_reasoning::Preset;
const X: &str = r#"{"Term":{"Variable":"x"}}"#;
const NAMES: &[&str] = &["TermString", "IriToUri", "EscapeHtmlUri"];
fn expression(name: &str, operand: &str) -> String {
    format!(r#"{{"{name}":{operand}}}"#)
}
fn extend(preset: &Preset, wire: &str) -> Program {
    let expr: BindExpr = serde_json::from_str(wire).expect("missing term conversion contract");
    let mut p = preset.program();
    p.rules.push(Rule::new(
        Atom {
            predicate: PredicateSymbol::new("urn:adoption:term-conversion-result"),
            terms: vec![Term::Variable(VariableSymbol::new("out"))],
        },
        vec![
            Literal::Positive(Atom {
                predicate: PredicateSymbol::new("urn:adoption:term-conversion-input"),
                terms: vec![
                    Term::Variable(VariableSymbol::new("x")),
                    Term::Variable(VariableSymbol::new("y")),
                ],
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
fn catalogue_extensions_retain_distinct_conversions_and_opaque_payloads() {
    let text = serde_json::to_string("https://example.org/a b/é%G0").unwrap();
    let payload = format!(r#"{{"Term":{{"Constant":{text}}}}}"#);
    for preset in Preset::ALL {
        // bounded: six authored conversion operations, not catalogue facts.
        let mut identities = std::collections::BTreeSet::new();
        for name in [
            "Str",
            "CastString",
            "EncodeForUri",
            "TermString",
            "IriToUri",
            "EscapeHtmlUri",
        ] {
            let wire = expression(name, &payload);
            let expected: BindExpr = serde_json::from_str(&wire).unwrap();
            let p = extend(preset, &wire);
            assert!(identities.insert(p.digest().to_string()));
            verify(&p);
            let Literal::Bind { expr, .. } = &p.rules.last().unwrap().body[1] else {
                panic!("bind")
            };
            assert_eq!(expr, &expected);
        }
        for name in NAMES {
            let failing = expression(name, r#"{"Coalesce":[]}"#);
            verify(&extend(
                preset,
                &format!(r#"{{"Coalesce":[{failing},{X}]}}"#),
            ));
        }
    }
}
#[test]
fn lexical_cast_and_component_encoding_do_not_admit_other_conversions() {
    for name in NAMES {
        let kind: BindingKind = serde_json::from_str(&format!("\"{name}\"")).unwrap();
        let missing = DatalogFeature::Binding(kind);
        for preset in Preset::ALL {
            let p = extend(preset, &expression(name, X));
            let mut supported = DatalogCapabilities::positive()
                .with(DatalogFeature::Binding(BindingKind::Str))
                .with(DatalogFeature::Binding(BindingKind::CastString))
                .with(DatalogFeature::Binding(BindingKind::EncodeForUri));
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
                other => panic!("incorrect term conversion admission {other:?}"),
            }
        }
    }
}
#[test]
fn unsourced_operands_remain_invalid_in_catalogue_extensions() {
    let ghost = r#"{"Term":{"Variable":"ghost"}}"#;
    for name in NAMES {
        for preset in Preset::ALL {
            let p = extend(preset, &expression(name, ghost));
            assert!(matches!(
                p.validate(),
                Err(ProgramValidationError::UnsafeBind { .. })
            ));
            assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
            assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
        }
    }
}
#[test]
fn lexical_string_and_component_encoding_are_existing_positive_controls() {
    for name in ["Str", "EncodeForUri"] {
        for preset in Preset::ALL {
            verify(&extend(preset, &expression(name, X)));
        }
    }
}
