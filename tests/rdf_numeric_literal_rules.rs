//! Opt-in exact numeric GrdfD1 catalogue regressions.

#[path = "support/relations.rs"]
mod relations;

use rdf_reasoning::{
    RDF12_LITERAL_DATATYPE_RELATION as META, Rdf12LiteralRuleId, RdfNumericLiteralRuleId,
    TRIPLE_RELATION,
};
use relations::{Fact, closure};

#[test]
fn selected_numeric_clauses_fix_the_same_datatype_in_premise_and_head() {
    // RDF 1.2 Semantics, RDF/datatype entailment, GrdfD1.
    for (rule, datatype) in [
        (RdfNumericLiteralRuleId::Integer, "integer"),
        (RdfNumericLiteralRuleId::Decimal, "decimal"),
    ] {
        let iri = format!("http://www.w3.org/2001/XMLSchema#{datatype}");
        assert_eq!(rule.datatype_iri(), iri);
        let rules = [rule.definition()];
        let input = [Fact::new(META, &["literal:exact", &iri])];
        assert!(closure(&rules, &input).contains(&Fact::new(
            TRIPLE_RELATION,
            &[
                "literal:exact",
                "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
                &iri
            ],
        )));
        let wrong = [Fact::new(META, &["literal:exact", "urn:opaque"])];
        assert_eq!(closure(&rules, &wrong).len(), 1);
        assert!(closure(&rules, &[]).is_empty());
    }
    assert_eq!(Rdf12LiteralRuleId::ALL.len(), 3);
}

#[test]
fn numeric_conflicts_require_both_types_on_the_same_member() {
    use rdf_reasoning::Rdf12Datatype;
    let rule = RdfNumericLiteralRuleId::Integer;
    let relation = "urn:test:numeric-conflict";
    let rules = [rule.conflict_definition(Rdf12Datatype::String, relation)];
    let ty = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";
    let member = Fact::new(TRIPLE_RELATION, &["member", ty, rule.datatype_iri()]);
    let string = Rdf12Datatype::String.iri();
    let same = Fact::new(TRIPLE_RELATION, &["member", ty, string]);
    let distinct = Fact::new(TRIPLE_RELATION, &["other", ty, string]);
    let witness = Fact::new(relation, &["member"]);
    assert!(!closure(&rules, &[member.clone(), distinct]).contains(&witness));
    assert!(closure(&rules, &[member, same]).contains(&witness));
    assert_eq!(rule.class_declarations()[0][2], "rdfs:Datatype");
    assert_eq!(rule.class_declarations()[1][2], "rdfs:Literal");
}

#[test]
fn selected_numeric_declarations_are_ground_axioms() {
    for kind in [
        RdfNumericLiteralRuleId::Integer,
        RdfNumericLiteralRuleId::Decimal,
    ] {
        let rules = kind.class_definitions();
        let result = closure(&rules, &[]);
        assert_eq!(result.len(), 2);
        for (predicate, object) in [
            (
                "http://www.w3.org/1999/02/22-rdf-syntax-ns#type",
                "http://www.w3.org/2000/01/rdf-schema#Datatype",
            ),
            (
                "http://www.w3.org/2000/01/rdf-schema#subClassOf",
                "http://www.w3.org/2000/01/rdf-schema#Literal",
            ),
        ] {
            assert!(result.contains(&Fact::new(
                TRIPLE_RELATION,
                &[kind.datatype_iri(), predicate, object]
            )));
        }
    }
}
