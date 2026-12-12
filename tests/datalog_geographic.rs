//! Geographic admission and transport; no distance calculation is asserted.
use datalog_structural_model::*;
use rdf_reasoning::Preset;
const X: &str = r#"{"Term":{"Variable":"x"}}"#;
const NAMES: &[&str] = &["0", "1", "2", "3"];
fn expression(name: &str, operand: &str) -> String {
    if name.starts_with("Cast") {
        return format!(r#"{{"{name}":{operand}}}"#);
    }
    let mut operands = [r#"{"Term":{"Constant":"fixed"}}"#; 4];
    operands[name.parse::<usize>().unwrap()] = operand;
    format!(
        r#"{{"GeoDistance":{{"latitude_a":{},"longitude_a":{},"latitude_b":{},"longitude_b":{}}}}}"#,
        operands[0], operands[1], operands[2], operands[3]
    )
}
fn extend(preset: &Preset, wire: &str) -> Program {
    let expr: BindExpr = serde_json::from_str(wire).expect("missing geographic distance operation");
    let mut p = preset.program();
    p.rules.push(Rule::new(
        Atom {
            predicate: PredicateSymbol::new("urn:adoption:geographic-result"),
            terms: vec![Term::Variable(VariableSymbol::new("out"))],
        },
        vec![
            Literal::Positive(Atom {
                predicate: PredicateSymbol::new("urn:adoption:geographic-input"),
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
fn catalogue_extensions_retain_coordinate_roles_and_opaque_operands() {
    let text = serde_json::to_string(" not a valid typed value é ").unwrap();
    let payload = format!(r#"{{"Term":{{"Constant":{text}}}}}"#);
    for preset in Preset::ALL {
        // bounded: four authored coordinate roles, not input facts.
        let mut identities = std::collections::BTreeSet::new();
        for name in NAMES {
            let wire = expression(name, &payload);
            let expected: BindExpr = serde_json::from_str(&wire).unwrap();
            let p = extend(preset, &wire);
            assert!(identities.insert(p.digest().to_string()));
            verify(&p);
            let Literal::Bind { expr, .. } = &p.rules.last().unwrap().body[1] else {
                panic!("bind")
            };
            assert_eq!(expr, &expected);
            let failing = expression(name, r#"{"Coalesce":[]}"#);
            verify(&extend(
                preset,
                &format!(r#"{{"Coalesce":[{failing},{X}]}}"#),
            ));
        }
        assert_eq!(identities.len(), 4);
    }
}
#[test]
fn other_capabilities_do_not_admit_distance_in_catalogues() {
    for name in NAMES {
        let kind: BindingKind = serde_json::from_str("\"GeoDistance\"").unwrap();
        let missing = DatalogFeature::Binding(kind);
        for preset in Preset::ALL {
            let p = extend(preset, &expression(name, X));
            let supported = DatalogCapabilities::all_model_features();
            let supported = supported
                .iter()
                .filter(|feature| **feature != missing)
                .fold(DatalogCapabilities::positive(), |set, feature| {
                    set.with(*feature)
                });
            match p.validate_for(&DatalogProfile::new(supported, EqualityMode::Default)) {
                Err(ProfileCheckError::Unsupported(error)) => assert_eq!(
                    error.missing(),
                    &DatalogCapabilities::positive().with(missing)
                ),
                other => panic!("incorrect distance admission {other:?}"),
            }
        }
    }
}
#[test]
fn unsourced_coordinates_remain_invalid_in_catalogues() {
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
fn original_primitive_casts_are_positive_controls() {
    for name in ["CastInteger", "CastString"] {
        for preset in Preset::ALL {
            verify(&extend(preset, &expression(name, X)));
        }
    }
}
