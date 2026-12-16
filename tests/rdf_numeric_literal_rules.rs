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
