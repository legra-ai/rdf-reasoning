//! Authored similarity contracts cross catalogue boundaries without execution.
use datalog_structural_model::*;
use rdf_reasoning::Preset;
use serde_json::json;

fn operand(name: &str) -> BindExpr {
    BindExpr::Term(Term::Variable(VariableSymbol::new(name)))
}
fn similarity(left: &str, right: &str) -> BindExpr {
    serde_json::from_value(json!({"SemanticSimilarity": [operand(left), operand(right)]}))
        .expect("published model must retain similarity operands")
}
fn extension(preset: &Preset, expr: BindExpr) -> Program {
    let mut p = preset.program();
    p.rules.push(Rule::new(
        Atom {
            predicate: PredicateSymbol::new("urn:consumer:similarity:output"),
            terms: vec![Term::Variable(VariableSymbol::new("out"))],
        },
        vec![
            Literal::Positive(Atom {
                predicate: PredicateSymbol::new("urn:consumer:similarity:input"),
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
    p.validate().unwrap();
    let json: Program = serde_json::from_str(&serde_json::to_string(p).unwrap()).unwrap();
    let binary: Program = postcard::from_bytes(&postcard::to_allocvec(p).unwrap()).unwrap();
    assert_eq!(json, *p);
    assert_eq!(binary, *p);
    assert_eq!(binary.digest(), p.digest());
    for mode in [EqualityMode::Default, EqualityMode::SameAs] {
        let profile = DatalogProfile::new(p.required_capabilities(), mode);
        assert_eq!(binary.validate_for(&profile), p.validate_for(&profile));
        assert_eq!(
            binary.check_weak_acyclicity_with_equality_mode(mode),
            p.check_weak_acyclicity_with_equality_mode(mode)
        );
    }
}
#[test]
fn ordered_similarity_operands_survive_all_catalogues_and_exact_profiles() {
    let kind: BindingKind = serde_json::from_str("\"SemanticSimilarity\"").unwrap();
    let missing = DatalogFeature::Binding(kind);
    let mut supported = DatalogCapabilities::positive();
    for feature in DatalogCapabilities::all_model_features().iter() {
        if *feature != missing {
            supported = supported.with(*feature);
        }
    }
    for preset in Preset::ALL {
        let p = extension(preset, similarity("x", "y"));
        assert!(p.required_capabilities().contains(&missing));
        assert_ne!(p.digest(), extension(preset, similarity("y", "x")).digest());
        verify(&p);
        for mode in [EqualityMode::Default, EqualityMode::SameAs] {
            p.validate_for(&DatalogProfile::new(p.required_capabilities(), mode))
                .unwrap();
            match p.validate_for(&DatalogProfile::new(supported.clone(), mode)) {
                Err(ProfileCheckError::Unsupported(error)) => assert_eq!(
                    error.missing(),
                    &DatalogCapabilities::positive().with(missing)
                ),
                other => panic!("wrong consumer profile admission {other:?}"),
            }
        }
    }
}
#[test]
fn similarity_cannot_hide_an_unbound_operand_or_external_context_cycle() {
    for preset in Preset::ALL {
        for (left, right) in [("ghost", "y"), ("x", "ghost")] {
            let p = extension(preset, similarity(left, right));
            assert!(matches!(
                p.validate(),
                Err(ProgramValidationError::UnsafeBind { .. })
            ));
            assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
            assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
        }
        let fixed = BindExpr::Term(Term::Constant(ConstantSymbol::new("text")));
        let expr: BindExpr =
            serde_json::from_value(json!({"SemanticSimilarity": [fixed, fixed]})).unwrap();
        let mut p = extension(
            preset,
            BindExpr::Boolean(Box::new(BuiltinFilter::Bound(expr))),
        );
        let rule = p.rules.last_mut().unwrap();
        let RuleHead::Atom(head) = &mut rule.head else {
            panic!("head")
        };
        head.predicate = PredicateSymbol::new("urn:consumer:similarity:input");
        head.terms.push(Term::Variable(VariableSymbol::new("y")));
        for mode in [EqualityMode::Default, EqualityMode::SameAs] {
            assert!(p.check_weak_acyclicity_with_equality_mode(mode).is_err());
        }
        verify(&p);
    }
}
#[test]
fn existing_numeric_scalar_remains_the_valid_control() {
    for preset in Preset::ALL {
        let p = extension(
            preset,
            BindExpr::Hypot(Box::new(operand("x")), Box::new(operand("y"))),
        );
        for mode in [EqualityMode::Default, EqualityMode::SameAs] {
            p.validate_for(&DatalogProfile::new(p.required_capabilities(), mode))
                .unwrap();
        }
        verify(&p);
    }
}
