//! Independent finite witnesses for twelve OWL 2 RL/RDF contradictions.
#[path = "support/relations.rs"]
mod relations;

use datalog_structural_model::{DatalogProfile, Literal, Program, Term, VariableSymbol};
use rdf_reasoning::{
    OWL_ZERO_CARDINALITY_RELATION, OwlContradictionRuleId as C, Preset, TRIPLE_RELATION,
};
use relations::{Fact, closure};

struct Case {
    id: C,
    name: &'static str,
    input: &'static [[&'static str; 3]],
    expected: &'static [&'static str],
}

// bounded: twelve independent cases, at most six triples and five operands each.
const CASES: &[Case] = &[
    Case {
        id: C::EqDiff1,
        name: "eq-diff1",
        input: &[["a", "owl:sameAs", "b"], ["a", "owl:differentFrom", "b"]],
        expected: &["a", "b"],
    },
    Case {
        id: C::PrpIrp,
        name: "prp-irp",
        input: &[
            ["p", "rdf:type", "owl:IrreflexiveProperty"],
            ["a", "p", "a"],
        ],
        expected: &["p", "a"],
    },
    Case {
        id: C::PrpAsyp,
        name: "prp-asyp",
        input: &[
            ["p", "rdf:type", "owl:AsymmetricProperty"],
            ["a", "p", "b"],
            ["b", "p", "a"],
        ],
        expected: &["p", "a", "b"],
    },
    Case {
        id: C::PrpPdw,
        name: "prp-pdw",
        input: &[
            ["p", "owl:propertyDisjointWith", "q"],
            ["a", "p", "b"],
            ["a", "q", "b"],
        ],
        expected: &["p", "q", "a", "b"],
    },
    Case {
        id: C::CaxDw,
        name: "cax-dw",
        input: &[
            ["A", "owl:disjointWith", "B"],
            ["a", "rdf:type", "A"],
            ["a", "rdf:type", "B"],
        ],
        expected: &["A", "B", "a"],
    },
    Case {
        id: C::ClsCom,
        name: "cls-com",
        input: &[
            ["A", "owl:complementOf", "B"],
            ["a", "rdf:type", "A"],
            ["a", "rdf:type", "B"],
        ],
        expected: &["A", "B", "a"],
    },
    Case {
        id: C::ClsNothing2,
        name: "cls-nothing2",
        input: &[["a", "rdf:type", "owl:Nothing"]],
        expected: &["a"],
    },
    Case {
        id: C::PrpNpa1,
        name: "prp-npa1",
        input: &[
            ["n", "owl:sourceIndividual", "a"],
            ["n", "owl:assertionProperty", "p"],
            ["n", "owl:targetIndividual", "b"],
            ["a", "p", "b"],
        ],
        expected: &["n", "a", "p", "b"],
    },
    Case {
        id: C::PrpNpa2,
        name: "prp-npa2",
        input: &[
            ["n", "owl:sourceIndividual", "a"],
            ["n", "owl:assertionProperty", "p"],
            ["n", "owl:targetValue", "5"],
            ["a", "p", "5"],
        ],
        expected: &["n", "a", "p", "5"],
    },
    Case {
        id: C::ClsMaxc1,
        name: "cls-maxc1",
        input: &[
            ["C", "owl:maxCardinality", "0"],
            ["C", "owl:onProperty", "p"],
            ["a", "rdf:type", "C"],
            ["a", "p", "b"],
        ],
        expected: &["C", "p", "a", "b"],
    },
    Case {
        id: C::ClsMaxqc1,
        name: "cls-maxqc1",
        input: &[
            ["C", "owl:maxQualifiedCardinality", "0"],
            ["C", "owl:onProperty", "p"],
            ["a", "rdf:type", "C"],
            ["a", "p", "b"],
            ["C", "owl:onClass", "D"],
            ["b", "rdf:type", "D"],
        ],
        expected: &["C", "p", "D", "a", "b"],
    },
    Case {
        id: C::ClsMaxqc2,
        name: "cls-maxqc2",
        input: &[
            ["C", "owl:maxQualifiedCardinality", "0"],
            ["C", "owl:onProperty", "p"],
            ["a", "rdf:type", "C"],
            ["a", "p", "b"],
            ["C", "owl:onClass", "owl:Thing"],
        ],
        expected: &["C", "p", "a", "b"],
    },
];

fn expand(value: &str) -> String {
    for (prefix, namespace) in [
        ("rdf:", "http://www.w3.org/1999/02/22-rdf-syntax-ns#"),
        ("owl:", "http://www.w3.org/2002/07/owl#"),
    ] {
        if let Some(local) = value.strip_prefix(prefix) {
            return format!("{namespace}{local}");
        }
    }
    value.to_owned()
}

/// What the adapter says about literals: `0` is the only one with the value 0.
fn zero() -> Fact {
    Fact::new(OWL_ZERO_CARDINALITY_RELATION, &["0"])
}

fn fact(row: &[&str; 3]) -> Fact {
    Fact(
        TRIPLE_RELATION.to_owned(),
        row.iter().map(|term| expand(term)).collect(),
    )
}

#[test]
fn every_contradiction_emits_only_its_identified_non_rdf_witness() {
    assert_eq!(C::ALL.len(), CASES.len());
    for case in CASES {
        assert!(C::ALL.contains(&case.id));
        assert_eq!(case.id.name(), case.name);
        assert_eq!(
            case.id.witness_relation(),
            format!("urn:rdf-reasoning:owl-violation:{}", case.name)
        );
        let rule = case.id.definition();
        Program {
            rules: vec![rule.clone()],
        }
        .validate_for(&DatalogProfile::positive())
        .unwrap();
        assert!(
            rule.body
                .iter()
                .all(|body| matches!(body, Literal::Positive(_)))
        );
        // bounded: at most six independently authored fixture triples.
        let mut input: Vec<_> = case.input.iter().map(fact).collect();
        if case.name.contains("max") {
            input.push(zero());
        }
        let result = closure(&[rule], &input);
        let witness = Fact::new(case.id.witness_relation(), case.expected);
        assert!(result.contains(&witness), "{}", case.name);
        assert!(
            result
                .iter()
                .all(|row| input.contains(row) || row.0 == case.id.witness_relation())
        );
        assert!(!closure(&[case.id.definition()], &[]).contains(&witness));
        for removed in 0..input.len() {
            // bounded: one of at most seven essential premises removed.
            let mut partial = input.clone();
            partial.remove(removed);
            assert!(
                !closure(&[case.id.definition()], &partial).contains(&witness),
                "{} premise {removed}",
                case.name
            );
        }
    }
}

#[test]
fn joins_do_not_confuse_different_subjects_predicates_or_classes() {
    for (id, rows) in [
        (
            C::EqDiff1,
            vec![["a", "owl:sameAs", "b"], ["a", "owl:differentFrom", "c"]],
        ),
        (
            C::PrpIrp,
            vec![
                ["p", "rdf:type", "owl:IrreflexiveProperty"],
                ["a", "p", "b"],
            ],
        ),
        (
            C::PrpAsyp,
            vec![
                ["p", "rdf:type", "owl:AsymmetricProperty"],
                ["a", "p", "b"],
                ["b", "q", "a"],
            ],
        ),
        (
            C::PrpPdw,
            vec![
                ["p", "owl:propertyDisjointWith", "q"],
                ["a", "p", "b"],
                ["c", "q", "b"],
            ],
        ),
        (
            C::CaxDw,
            vec![
                ["A", "owl:disjointWith", "B"],
                ["a", "rdf:type", "A"],
                ["b", "rdf:type", "B"],
            ],
        ),
        (
            C::ClsCom,
            vec![
                ["A", "owl:complementOf", "B"],
                ["a", "rdf:type", "A"],
                ["a", "rdf:type", "C"],
            ],
        ),
        (C::ClsNothing2, vec![["a", "rdf:type", "owl:Class"]]),
        (
            C::PrpNpa1,
            vec![
                ["n", "owl:sourceIndividual", "a"],
                ["n", "owl:assertionProperty", "p"],
                ["m", "owl:targetIndividual", "b"],
                ["a", "p", "b"],
            ],
        ),
        (
            C::PrpNpa2,
            vec![
                ["n", "owl:sourceIndividual", "a"],
                ["n", "owl:assertionProperty", "p"],
                ["n", "owl:targetValue", "5"],
                ["a", "p", "6"],
            ],
        ),
        (
            C::ClsMaxc1,
            vec![
                ["C", "owl:maxCardinality", "1"],
                ["C", "owl:onProperty", "p"],
                ["a", "rdf:type", "C"],
                ["a", "p", "b"],
            ],
        ),
        (
            C::ClsMaxqc1,
            vec![
                ["C", "owl:maxQualifiedCardinality", "0"],
                ["C", "owl:onProperty", "p"],
                ["C", "owl:onClass", "D"],
                ["a", "rdf:type", "C"],
                ["a", "p", "b"],
                ["b", "rdf:type", "E"],
            ],
        ),
        (
            C::ClsMaxqc2,
            vec![
                ["C", "owl:maxQualifiedCardinality", "0"],
                ["C", "owl:onProperty", "p"],
                ["C", "owl:onClass", "D"],
                ["a", "rdf:type", "C"],
                ["a", "p", "b"],
            ],
        ),
    ] {
        // bounded: at most six negative fixture premises and what 0 is.
        let input: Vec<_> = rows.iter().map(fact).chain([zero()]).collect();
        assert!(
            closure(&[id.definition()], &input)
                .iter()
                .all(|row| row.0 != id.witness_relation())
        );
    }
}

#[test]
fn aliases_and_self_pairs_are_not_suppressed_by_extra_inequality_guards() {
    // bounded: four two-premise self-pair cases with at most four witness terms.
    for (id, rows, operands) in [
        (
            C::EqDiff1,
            [["a", "owl:sameAs", "a"], ["a", "owl:differentFrom", "a"]],
            vec!["a", "a"],
        ),
        (
            C::PrpAsyp,
            [["p", "rdf:type", "owl:AsymmetricProperty"], ["a", "p", "a"]],
            vec!["p", "a", "a"],
        ),
        (
            C::PrpPdw,
            [["p", "owl:propertyDisjointWith", "p"], ["a", "p", "b"]],
            vec!["p", "p", "a", "b"],
        ),
        (
            C::CaxDw,
            [["A", "owl:disjointWith", "A"], ["a", "rdf:type", "A"]],
            vec!["A", "A", "a"],
        ),
    ] {
        // bounded: exactly two independent fixture facts.
        let input: Vec<_> = rows.iter().map(fact).collect();
        assert!(
            closure(&[id.definition()], &input)
                .contains(&Fact::new(id.witness_relation(), &operands))
        );
    }
}

#[test]
fn equality_requires_evidence_and_witnesses_preserve_opaque_literal_keys() {
    let first = "scoped-literal-key:01^^integer";
    let second = "scoped-literal-key:1^^integer";
    let difference = fact(&[first, "owl:differentFrom", second]);
    let rule = C::EqDiff1.definition();
    let without_equality = closure(
        std::slice::from_ref(&rule),
        std::slice::from_ref(&difference),
    );
    assert!(
        !without_equality
            .iter()
            .any(|row| row.0 == C::EqDiff1.witness_relation())
    );
    let result = closure(&[rule], &[difference, fact(&[first, "owl:sameAs", second])]);
    assert!(result.contains(&Fact::new(C::EqDiff1.witness_relation(), &[first, second])));
    assert!(!result.contains(&Fact::new(C::EqDiff1.witness_relation(), &[second, first])));
}

#[derive(Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Nested {
    id: C,
    program: Program,
}

#[test]
fn identities_and_checked_clauses_survive_nested_transport() {
    for id in C::ALL {
        let value = Nested {
            id: *id,
            program: Program {
                rules: vec![id.definition()],
            },
        };
        assert_eq!(
            serde_json::to_string(id).unwrap(),
            format!("\"{}\"", id.name())
        );
        assert_eq!(
            serde_json::from_str::<Nested>(&serde_json::to_string(&value).unwrap()).unwrap(),
            value
        );
        assert_eq!(
            postcard::from_bytes::<Nested>(&postcard::to_allocvec(&value).unwrap()).unwrap(),
            value
        );
        let mut malformed = value;
        malformed.program.rules[0]
            .head
            .as_atom_mut()
            .expect("single-atom head")
            .terms[0] = Term::Variable(VariableSymbol::new("unbound"));
        assert!(
            serde_json::from_str::<Nested>(&serde_json::to_string(&malformed).unwrap()).is_err()
        );
        assert!(
            postcard::from_bytes::<Nested>(&postcard::to_allocvec(&malformed).unwrap()).is_err()
        );
    }
    assert!(serde_json::from_str::<C>("\"unknown\"").is_err());
    assert!(serde_json::from_str::<C>("{\"eq-diff1\":{\"extra\":true}}").is_err());
    // Only `owl2-rl` finds contradictions, and concludes them in relations of their own.
    for preset in Preset::ALL {
        let program = preset.program();
        let heads = program.rules.iter().map(|rule| {
            let head = rule.head.as_atom().expect("single-atom head");
            head.predicate.as_str()
        });
        let others: Vec<_> = heads.filter(|head| *head != TRIPLE_RELATION).collect();
        let witnesses = C::ALL.iter().map(|rule| rule.witness_relation());
        if *preset == Preset::Owl2Rl {
            assert!(others.into_iter().eq(witnesses));
        } else {
            assert!(others.is_empty());
        }
    }
}
