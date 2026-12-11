//! Catalogue extensions preserve the shared model's validation trust boundary.

use datalog_structural_model::{
    AggregateBody, AggregateComputation, Aggregator, Atom, BindExpr, Literal, LiteralIndex,
    LiteralPath, PredicateSymbol, Program, Rule, Term, VariableSymbol,
};
use rdf_reasoning::Preset;

fn aggregate_extension(preset: &Preset, result: &str) -> Program {
    let group = VariableSymbol::new("group");
    let input = VariableSymbol::new("input");
    let mut program = preset.program();
    // bounded: one authored extension of each finite catalogue.
    program.rules.push(Rule::new(
        Atom {
            predicate: PredicateSymbol::new("urn:test:result"),
            terms: vec![Term::Variable(VariableSymbol::new(result))],
        },
        vec![Literal::Aggregate(AggregateBody {
            bindings: vec![datalog_structural_model::AggregateBinding {
                result_var: VariableSymbol::new(result),
                computation: AggregateComputation::Fold {
                    aggregator: Aggregator::CountDistinct,
                    input: BindExpr::Term(Term::Variable(input.clone())),
                },
                mode: datalog_structural_model::AggregateMode::Stable,
            }],
            grouping: datalog_structural_model::AggregateGrouping::Keys(
                datalog_structural_model::GroupKeys::try_new(vec![group.clone()]).unwrap(),
            ),
            inner_body: vec![Literal::Positive(Atom {
                predicate: PredicateSymbol::new("urn:test:input"),
                terms: vec![Term::Variable(group), Term::Variable(input)],
            })],
        })],
    ));
    program
}

#[test]
fn aggregate_result_cannot_overwrite_a_catalogue_extensions_group_key() {
    for preset in Preset::ALL {
        assert!(aggregate_extension(preset, "group").validate().is_err());
    }
}

#[test]
fn json_cannot_admit_an_aggregate_result_that_overwrites_its_group_key() {
    for preset in Preset::ALL {
        let json = serde_json::to_string(&aggregate_extension(preset, "group")).unwrap();
        assert!(serde_json::from_str::<Program>(&json).is_err());
    }
}

#[test]
fn postcard_cannot_admit_an_aggregate_result_that_overwrites_its_group_key() {
    for preset in Preset::ALL {
        let bytes = postcard::to_allocvec(&aggregate_extension(preset, "group")).unwrap();
        assert!(postcard::from_bytes::<Program>(&bytes).is_err());
    }
}

#[test]
fn an_aggregate_result_may_shadow_an_inner_only_input_name() {
    for preset in Preset::ALL {
        let program = aggregate_extension(preset, "input");
        program.validate().unwrap();
        assert_eq!(
            serde_json::from_str::<Program>(&serde_json::to_string(&program).unwrap()).unwrap(),
            program
        );
        assert_eq!(
            postcard::from_bytes::<Program>(&postcard::to_allocvec(&program).unwrap()).unwrap(),
            program
        );
    }
}

#[test]
fn json_literal_paths_require_an_outer_position_before_diagnostics_use_them() {
    assert!(serde_json::from_str::<LiteralPath>("[]").is_err());
    let path = LiteralPath::top(LiteralIndex::new(0)).inner(LiteralIndex::new(2));
    let decoded: LiteralPath =
        serde_json::from_str(&serde_json::to_string(&path).unwrap()).unwrap();
    assert_eq!(decoded, path);
    assert_eq!(decoded.outer(), LiteralIndex::new(0));
    assert_eq!(decoded.to_string(), "body literal 0 > inner literal 2");
}

#[test]
fn postcard_literal_paths_require_an_outer_position_before_diagnostics_use_them() {
    let empty = postcard::to_allocvec(&Vec::<LiteralIndex>::new()).unwrap();
    assert!(postcard::from_bytes::<LiteralPath>(&empty).is_err());
    let path = LiteralPath::top(LiteralIndex::new(0)).inner(LiteralIndex::new(2));
    let decoded: LiteralPath =
        postcard::from_bytes(&postcard::to_allocvec(&path).unwrap()).unwrap();
    assert_eq!(decoded, path);
    assert_eq!(decoded.outer(), LiteralIndex::new(0));
    assert_eq!(decoded.to_string(), "body literal 0 > inner literal 2");
}
