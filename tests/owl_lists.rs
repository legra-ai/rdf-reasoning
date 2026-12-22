//! Finite fixtures for the OWL clauses that read a list or a maximum of 1.
#[path = "support/relations.rs"]
mod relations;
use datalog_structural_model::{Literal, Program, Rule};
use rdf_reasoning::{
    OWL_ONE_CARDINALITY_RELATION, OwlCardinalityRuleId as M, OwlListRuleId as L, TRIPLE_RELATION,
};
use relations::{Fact, closure};
use std::{collections::BTreeSet, num::NonZeroUsize};

type Row = [&'static str; 3];

fn expand(term: &str) -> String {
    match term.split_once(':') {
        Some(("rdf", local)) => format!("http://www.w3.org/1999/02/22-rdf-syntax-ns#{local}"),
        Some(("rdfs", local)) => format!("http://www.w3.org/2000/01/rdf-schema#{local}"),
        Some(("owl", local)) => format!("http://www.w3.org/2002/07/owl#{local}"),
        _ => term.to_owned(),
    }
}
fn fact(row: Row) -> Fact {
    let terms = row.map(expand);
    Fact::new(TRIPLE_RELATION, &terms.each_ref().map(String::as_str))
}
fn rules(clause: L, length: usize) -> Vec<Rule> {
    clause
        .rules(NonZeroUsize::new(length).unwrap())
        .unwrap()
        .collect()
}
/// What the rules add to the input.
fn derived(rules: &[Rule], input: &[Fact]) -> BTreeSet<Fact> {
    let all = closure(rules, input);
    let known: BTreeSet<_> = input.iter().cloned().collect();
    all.difference(&known).cloned().collect()
}
/// The list `(A B)` at `l`.
const LIST: [Row; 4] = [
    ["l", "rdf:first", "A"],
    ["l", "rdf:rest", "k"],
    ["k", "rdf:first", "B"],
    ["k", "rdf:rest", "rdf:nil"],
];

#[test]
fn each_clause_needs_all_of_its_premises() {
    let cases: [(L, &[Row], &[Row]); 8] = [
        (
            L::PrpSpo2,
            &[
                ["p", "owl:propertyChainAxiom", "l"],
                ["a", "A", "b"],
                ["b", "B", "c"],
            ],
            &[["a", "p", "c"]],
        ),
        (
            L::PrpKey,
            &[
                ["C", "owl:hasKey", "l"],
                ["x", "rdf:type", "C"],
                ["x", "A", "1"],
                ["x", "B", "2"],
            ],
            &[["x", "owl:sameAs", "x"]],
        ),
        (
            L::ClsInt1,
            &[
                ["C", "owl:intersectionOf", "l"],
                ["x", "rdf:type", "A"],
                ["x", "rdf:type", "B"],
            ],
            &[["x", "rdf:type", "C"]],
        ),
        (
            L::ClsInt2,
            &[["C", "owl:intersectionOf", "l"], ["x", "rdf:type", "C"]],
            &[["x", "rdf:type", "A"], ["x", "rdf:type", "B"]],
        ),
        (
            L::ClsUni,
            &[["C", "owl:unionOf", "l"], ["x", "rdf:type", "B"]],
            &[["x", "rdf:type", "C"]],
        ),
        (
            L::ClsOo,
            &[["C", "owl:oneOf", "l"]],
            &[["A", "rdf:type", "C"], ["B", "rdf:type", "C"]],
        ),
        (
            L::ScmInt,
            &[["C", "owl:intersectionOf", "l"]],
            &[["C", "rdfs:subClassOf", "A"], ["C", "rdfs:subClassOf", "B"]],
        ),
        (
            L::ScmUni,
            &[["C", "owl:unionOf", "l"]],
            &[["A", "rdfs:subClassOf", "C"], ["B", "rdfs:subClassOf", "C"]],
        ),
    ];
    for (clause, input, expected) in cases {
        let rules = rules(clause, 2);
        let all: Vec<_> = LIST.iter().chain(input).copied().map(fact).collect();
        let expected: BTreeSet<_> = expected.iter().copied().map(fact).collect();
        assert_eq!(derived(&rules, &all), expected, "{clause:?}");
        for missing in 0..all.len() {
            let mut some = all.clone();
            some.remove(missing);
            let found = derived(&rules, &some);
            assert!(found.len() < expected.len(), "{clause:?} without {missing}");
        }
    }
}

#[test]
fn a_key_makes_things_equal_only_if_every_value_is() {
    let input = [
        ["C", "owl:hasKey", "l"],
        ["l", "rdf:first", "A"],
        ["l", "rdf:rest", "rdf:nil"],
        ["x", "rdf:type", "C"],
        ["y", "rdf:type", "C"],
        ["x", "A", "1"],
        ["y", "A", "1"],
        ["z", "A", "1"],
    ]
    .map(fact);
    let found = derived(&rules(L::PrpKey, 1), &input);
    let expected = [["x", "x"], ["x", "y"], ["y", "x"], ["y", "y"]];
    let expected = expected.map(|[a, b]| fact([a, "owl:sameAs", b]));
    assert_eq!(found, expected.into());
}

#[test]
fn contradictions_name_the_axiom_the_pair_and_the_facts() {
    let cases: [(L, &[Row], &[&str]); 4] = [
        (
            L::PrpAdp,
            &[
                ["d", "rdf:type", "owl:AllDisjointProperties"],
                ["d", "owl:members", "l"],
                ["u", "A", "v"],
                ["u", "B", "v"],
            ],
            &["d", "A", "B", "u", "v"],
        ),
        (
            L::CaxAdc,
            &[
                ["d", "rdf:type", "owl:AllDisjointClasses"],
                ["d", "owl:members", "l"],
                ["z", "rdf:type", "A"],
                ["z", "rdf:type", "B"],
            ],
            &["d", "A", "B", "z"],
        ),
        (
            L::EqDiff2,
            &[
                ["d", "rdf:type", "owl:AllDifferent"],
                ["d", "owl:members", "l"],
                ["A", "owl:sameAs", "B"],
            ],
            &["d", "A", "B"],
        ),
        (
            L::EqDiff3,
            &[
                ["d", "rdf:type", "owl:AllDifferent"],
                ["d", "owl:distinctMembers", "l"],
                ["A", "owl:sameAs", "B"],
            ],
            &["d", "A", "B"],
        ),
    ];
    for (clause, input, witness) in cases {
        let rules = rules(clause, 2);
        let all: Vec<_> = LIST.iter().chain(input).copied().map(fact).collect();
        let witness = Fact::new(clause.witness_relation().unwrap(), witness);
        assert_eq!(derived(&rules, &all), [witness].into(), "{clause:?}");
        for missing in 0..all.len() {
            let mut some = all.clone();
            some.remove(missing);
            assert!(
                derived(&rules, &some).is_empty(),
                "{clause:?} without {missing}"
            );
        }
    }
}

#[test]
fn a_maximum_of_one_makes_two_values_equal() {
    let restriction = [["c", "owl:onProperty", "p"], ["u", "rdf:type", "c"]];
    let values = [["u", "p", "y"], ["u", "p", "z"]];
    let cases: [(M, &[Row]); 3] = [
        (M::ClsMaxc2, &[["c", "owl:maxCardinality", "1"]]),
        (
            M::ClsMaxqc3,
            &[
                ["c", "owl:maxQualifiedCardinality", "1"],
                ["c", "owl:onClass", "D"],
                ["y", "rdf:type", "D"],
                ["z", "rdf:type", "D"],
            ],
        ),
        (
            M::ClsMaxqc4,
            &[
                ["c", "owl:maxQualifiedCardinality", "1"],
                ["c", "owl:onClass", "owl:Thing"],
            ],
        ),
    ];
    for (clause, input) in cases {
        let rule = clause.definition();
        let triples = restriction.iter().chain(&values).chain(input);
        let mut all: Vec<_> = triples.copied().map(fact).collect();
        all.push(Fact::new(OWL_ONE_CARDINALITY_RELATION, &["1"]));
        let equal = fact(["y", "owl:sameAs", "z"]);
        assert!(derived(std::slice::from_ref(&rule), &all).contains(&equal));
        for missing in 0..all.len() {
            let mut some = all.clone();
            some.remove(missing);
            let found = derived(std::slice::from_ref(&rule), &some);
            assert!(!found.contains(&equal), "{clause:?} without {missing}");
        }
    }
}

#[test]
fn the_number_of_rules_and_premises_follows_the_length() {
    for clause in L::ALL.iter().copied() {
        assert_eq!(
            serde_json::to_string(&clause).unwrap(),
            format!("\"{}\"", clause.name())
        );
        for length in 1..=5 {
            let rules = rules(clause, length);
            let expected = match clause {
                L::PrpSpo2 | L::PrpKey | L::ClsInt1 => 1,
                _ if clause.witness_relation().is_some() => length * (length - 1) / 2,
                _ => length,
            };
            assert_eq!(rules.len(), expected, "{clause:?} {length}");
            for rule in &rules {
                let list = rule.body.iter().filter(|literal| match literal {
                    Literal::Positive(atom) => {
                        format!("{atom:?}").contains("22-rdf-syntax-ns#rest")
                    }
                    _ => false,
                });
                assert_eq!(list.count(), length);
            }
            let program = Program { rules };
            program.validate().unwrap();
        }
    }
}

#[test]
fn a_list_that_is_too_long_for_a_rule_is_an_error() {
    for clause in L::ALL.iter().copied() {
        let longest = NonZeroUsize::new(clause.longest()).unwrap();
        let first = clause.rules(longest).unwrap().next().unwrap();
        Program { rules: vec![first] }.validate().unwrap();
        for length in [longest.checked_add(1).unwrap(), NonZeroUsize::MAX] {
            let error = clause.rules(length).err().unwrap();
            assert_eq!((error.clause, error.length), (clause, length.get()));
            assert!(error.to_string().contains(clause.name()));
        }
    }
}
