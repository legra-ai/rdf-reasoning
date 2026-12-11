//! Preset extensions retain whole conditions in the published Datalog model.
use datalog_structural_model::*;
use rdf_reasoning::Preset;

fn var(name: &str) -> Term {
    Term::Variable(VariableSymbol::new(name))
}
fn encoded(value: bool) -> Term {
    // Opaque fixture tokens: real adapters supply their Boolean term encodings.
    Term::Constant(ConstantSymbol::new(if value {
        "fixture:true"
    } else {
        "fixture:false"
    }))
}
fn condition(expression: BindExpr) -> BindExpr {
    BindExpr::If {
        condition: Box::new(expression),
        then_branch: Box::new(BindExpr::Term(encoded(true))),
        else_branch: Box::new(BindExpr::Term(encoded(false))),
    }
}
fn compound() -> BindExpr {
    BindExpr::Boolean(Box::new(BuiltinFilter::Or(
        Box::new(BuiltinFilter::SameTerm(
            condition(BindExpr::Coalesce(vec![])),
            BindExpr::Term(encoded(true)),
        )),
        Box::new(BuiltinFilter::SameTerm(
            condition(BindExpr::Term(encoded(true))),
            BindExpr::Term(encoded(true)),
        )),
    )))
}
fn extension(preset: &Preset, expression: BindExpr, target: &str, exported: &str) -> Program {
    let mut p = preset.program();
    // bounded: one authored custom clause added to a finite preset catalogue.
    p.rules.push(Rule::new(
        Atom {
            predicate: PredicateSymbol::new("urn:filter-test:output"),
            terms: vec![var(exported)],
        },
        vec![
            Literal::Positive(Atom {
                predicate: PredicateSymbol::new("urn:filter-test:input"),
                terms: vec![var("x")],
            }),
            Literal::Bind {
                var: VariableSymbol::new(target),
                expr: condition(expression),
            },
            Literal::Filter(BuiltinFilter::SameTerm(var(target), encoded(true))),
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
    let binary: Program = postcard::from_bytes(&postcard::to_allocvec(p).unwrap()).unwrap();
    assert_eq!(&json, p);
    assert_eq!(&binary, p);
    assert_eq!(binary.digest(), p.digest());
    assert_eq!(binary.check_weak_acyclicity(), p.check_weak_acyclicity());
}
#[test]
fn complete_conditions_round_trip_with_every_catalogue() {
    for preset in Preset::ALL {
        for expression in [
            compound(),
            BindExpr::StrLen(Box::new(BindExpr::Term(var("x")))),
        ] {
            let p = extension(preset, expression.clone(), "guard", "x");
            verify(&p);
            let rule = p.rules.last().unwrap();
            assert_eq!(rule.body.iter().filter(|l| l.is_bind()).count(), 1);
            let Literal::Bind { expr, .. } = &rule.body[1] else {
                panic!("complete condition binding")
            };
            assert_eq!(*expr, condition(expression));
        }
    }
}
#[test]
fn every_nested_operation_is_required_at_the_catalogue_boundary() {
    for preset in Preset::ALL {
        let p = extension(preset, compound(), "guard", "x");
        for missing in [
            DatalogFeature::Binding(BindingKind::If),
            DatalogFeature::Binding(BindingKind::Boolean),
            DatalogFeature::Binding(BindingKind::Coalesce),
            DatalogFeature::Filter(FilterKind::SameTerm),
            DatalogFeature::Filter(FilterKind::Or),
        ] {
            // bounded: the finite authored catalogue's language requirements.
            let supported = p
                .required_capabilities()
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
                other => panic!("missing filter operation admitted: {other:?}"),
            }
        }
    }
}
#[test]
fn unsafe_conditions_and_colliding_targets_cannot_cross_checked_transport() {
    for preset in Preset::ALL {
        for p in [
            extension(preset, BindExpr::Term(var("outside")), "guard", "x"),
            extension(preset, compound(), "x", "x"),
        ] {
            assert!(p.validate().is_err());
            assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
            assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
        }
        verify(&extension(preset, compound(), "fresh", "x"));
    }
}
#[test]
fn only_exported_clock_dependent_results_add_conservative_control_edges() {
    for preset in Preset::ALL {
        let base = preset
            .program()
            .check_weak_acyclicity()
            .unwrap()
            .special_edges();
        let copied = extension(preset, BindExpr::Now, "guard", "x");
        let generated = extension(preset, BindExpr::Now, "guard", "guard");
        assert_eq!(
            copied.check_weak_acyclicity().unwrap().special_edges(),
            base
        );
        assert_eq!(
            generated.check_weak_acyclicity().unwrap().special_edges(),
            base + 1
        );
        verify(&copied);
        verify(&generated);
    }
}

#[test]
fn materialized_conditions_follow_derived_producers_in_every_catalogue() {
    for preset in Preset::ALL {
        let expression = BindExpr::Boolean(Box::new(BuiltinFilter::SameTerm(
            BindExpr::Term(var("derived")),
            BindExpr::Term(encoded(true)),
        )));
        let producer = Literal::Bind {
            var: VariableSymbol::new("derived"),
            expr: BindExpr::Term(var("x")),
        };
        let mut p = extension(preset, expression, "guard", "x");
        let mut original = p.clone();
        let original_rule = original.rules.last_mut().unwrap();
        original_rule.body = vec![
            original_rule.body[0].clone(),
            Literal::Filter(BuiltinFilter::SameTerm(var("derived"), encoded(true))),
            producer.clone(),
        ];
        verify(&original);
        p.rules.last_mut().unwrap().body.push(producer.clone());
        assert!(matches!(
            p.validate(),
            Err(ProgramValidationError::UnsafeBind { .. })
        ));
        assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
        assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
        let rule = p.rules.last_mut().unwrap();
        rule.body.pop().unwrap();
        rule.body.insert(1, producer);
        verify(&p);
    }
}
