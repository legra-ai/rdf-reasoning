//! Positive atoms bind a scope regardless of where its BIND literals appear.

use datalog_structural_model::{
    AggregateBody, AggregateComputation, Aggregator, BindExpr, DatalogCapabilities, DatalogProfile,
    EqualityMode, Literal, ProfileCheckError, Program, Rule, VariableSymbol,
};
use datalog_structural_model::{Atom, ConstantSymbol, PredicateSymbol, Term};
use rdf_reasoning::Preset;

fn var(name: &str) -> Term {
    Term::Variable(VariableSymbol::new(name))
}
fn constant(name: &str) -> Term {
    Term::Constant(ConstantSymbol::new(name))
}
fn atom(name: &str, terms: Vec<Term>) -> Atom {
    Atom {
        predicate: PredicateSymbol::new(format!("urn:consumer:{name}")),
        terms,
    }
}
fn increment(input: &str, output: &str) -> Literal {
    binding(
        output,
        BindExpr::Concat(vec![
            BindExpr::Str(Box::new(BindExpr::Term(var(input)))),
            BindExpr::Term(constant("suffix")),
        ]),
    )
}

fn binding(name: &str, expr: BindExpr) -> Literal {
    Literal::Bind {
        var: VariableSymbol::new(name),
        expr,
    }
}

fn program(head: &str, body: Vec<Literal>) -> Program {
    Program::try_new(vec![Rule::new(atom(head, vec![var("out")]), body)]).unwrap()
}

fn assert_recursive(extension: Program) {
    for preset in Preset::ALL {
        let mut value = preset.program();
        value.rules.extend(extension.rules.clone());
        for mode in [EqualityMode::Default, EqualityMode::SameAs] {
            assert!(
                value
                    .check_weak_acyclicity_with_equality_mode(mode)
                    .is_err(),
                "a later positive atom must feed the earlier binding under {mode:?}"
            );
            let profile = DatalogProfile::new(DatalogCapabilities::all_model_features(), mode);
            assert!(matches!(
                value.validate_for(&profile),
                Err(ProfileCheckError::TerminationUncertified(_))
            ));
        }
    }
}

fn assert_finite(extension: Program, depth: usize, edges: usize) {
    for preset in Preset::ALL {
        let mut value = preset.program();
        value.rules.extend(extension.rules.clone());
        value.validate().unwrap();
        let certificate = value.check_weak_acyclicity().unwrap();
        assert_eq!(certificate.law_version().get(), 6);
        assert_eq!(certificate.skolem_depth(), depth);
        assert_eq!(certificate.special_edges(), edges);
        let json = serde_json::to_string(&certificate).unwrap();
        assert_eq!(
            serde_json::from_str::<datalog_structural_model::WeakAcyclicity>(&json).unwrap(),
            certificate
        );
        let bytes = postcard::to_allocvec(&certificate).unwrap();
        assert_eq!(
            postcard::from_bytes::<datalog_structural_model::WeakAcyclicity>(&bytes).unwrap(),
            certificate
        );
    }
}

#[test]
fn binding_before_its_positive_source_cannot_hide_recursive_invention() {
    assert_recursive(program(
        "p",
        vec![
            increment("x", "out"),
            Literal::Positive(atom("p", vec![var("x")])),
        ],
    ));
}

#[test]
fn binding_aliases_before_the_positive_source_preserve_invention() {
    assert_recursive(program(
        "p",
        vec![
            increment("x", "next"),
            binding("out", BindExpr::Term(var("next"))),
            Literal::Positive(atom("p", vec![var("x")])),
        ],
    ));
}

#[test]
fn every_positive_source_is_retained_even_when_one_precedes_the_binding() {
    assert_recursive(program(
        "p",
        vec![
            Literal::Positive(atom("seed", vec![var("x")])),
            increment("x", "out"),
            Literal::Positive(atom("p", vec![var("x")])),
        ],
    ));
}

#[test]
fn acyclic_forward_bindings_retain_their_invention_depth() {
    let value = program(
        "q",
        vec![
            increment("x", "out"),
            Literal::Positive(atom("p", vec![var("x")])),
        ],
    );
    assert_finite(value, 1, 1);
}

#[test]
fn aggregate_inner_forward_bindings_feed_exported_values() {
    for group_key in [false, true] {
        let aggregate = AggregateBody {
            bindings: vec![datalog_structural_model::AggregateBinding {
                result_var: VariableSymbol::new("fold"),
                computation: AggregateComputation::Fold {
                    aggregator: Aggregator::CountAll,
                    input: BindExpr::Term(Term::Variable(VariableSymbol::new(if group_key {
                        "x"
                    } else {
                        "generated"
                    }))),
                },
                mode: datalog_structural_model::AggregateMode::Stable,
            }],
            grouping: if group_key {
                datalog_structural_model::AggregateGrouping::Keys(
                    datalog_structural_model::GroupKeys::try_new(vec![VariableSymbol::new(
                        "generated",
                    )])
                    .unwrap(),
                )
            } else {
                datalog_structural_model::AggregateGrouping::Global {
                    empty: datalog_structural_model::EmptyGroupPolicy::Omit,
                }
            },
            inner_body: vec![
                increment("x", "generated"),
                Literal::Positive(atom("p", vec![var("x")])),
            ],
        };
        let value = program(
            "q",
            vec![
                Literal::Aggregate(aggregate),
                binding(
                    "out",
                    BindExpr::Term(var(if group_key { "generated" } else { "fold" })),
                ),
            ],
        );
        assert_finite(value, 1, 1);
    }
}

#[test]
fn constant_bindings_before_recursive_guards_remain_finite() {
    let value = program(
        "p",
        vec![
            binding("out", BindExpr::Term(constant("fixed"))),
            Literal::Positive(atom("p", vec![var("x")])),
        ],
    );
    assert_finite(value, 0, 0);
}

#[derive(serde::Serialize)]
struct LawThreeCertificate {
    law_version: u32,
    equality_mode: EqualityMode,
    positions: usize,
    special_edges: usize,
    skolem_depth: usize,
    deepest: Option<datalog_structural_model::ArgumentPosition>,
}

#[test]
fn cached_law_three_certificates_cannot_cross_the_consumer_boundary() {
    let nested = vec![vec![LawThreeCertificate {
        law_version: 3,
        equality_mode: EqualityMode::Default,
        positions: 0,
        special_edges: 0,
        skolem_depth: 0,
        deepest: None,
    }]];
    let json = serde_json::to_string(&nested).unwrap();
    assert!(
        serde_json::from_str::<Vec<Vec<datalog_structural_model::WeakAcyclicity>>>(&json).is_err()
    );
    let bytes = postcard::to_allocvec(&nested).unwrap();
    assert!(
        postcard::from_bytes::<Vec<Vec<datalog_structural_model::WeakAcyclicity>>>(&bytes).is_err()
    );
}
