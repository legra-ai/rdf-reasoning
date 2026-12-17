//! Opt-in `rdf:XMLLiteral` GrdfD1, class and disjointness clause regressions.

#[path = "support/relations.rs"]
mod relations;

use rdf_reasoning::{
    RDF12_LITERAL_DATATYPE_RELATION as META, Rdf12Datatype, RdfNumericLiteralRuleId,
    RdfXmlLiteralError, RdfXmlLiteralRuleId, TRIPLE_RELATION,
};
use relations::{Fact, closure};

const XML: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#XMLLiteral";
const TYPE: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";

#[test]
fn selected_xml_literal_clause_types_only_its_own_metadata() {
    let rule = RdfXmlLiteralRuleId::GrdfD1;
    assert_eq!(rule.datatype_iri(), XML);
    assert_eq!(RdfXmlLiteralRuleId::from_datatype_iri(XML), Some(rule));
    assert_eq!(
        RdfXmlLiteralRuleId::from_datatype_iri(
            "http://www.w3.org/1999/02/22-rdf-syntax-ns#xmlliteral"
        ),
        None
    );
    let rules = [rule.definition()];
    let typed = closure(&rules, &[Fact::new(META, &["literal:exact", XML])]);
    assert!(typed.contains(&Fact::new(TRIPLE_RELATION, &["literal:exact", TYPE, XML])));
    assert_eq!(
        closure(&rules, &[Fact::new(META, &["literal:exact", "urn:opaque"])]).len(),
        1
    );
}

#[test]
fn selected_xml_literal_declarations_are_ground_axioms() {
    let result = closure(&RdfXmlLiteralRuleId::GrdfD1.class_definitions(), &[]);
    assert_eq!(result.len(), 2);
    assert!(result.contains(&Fact::new(
        TRIPLE_RELATION,
        &[XML, TYPE, "http://www.w3.org/2000/01/rdf-schema#Datatype"]
    )));
    assert!(result.contains(&Fact::new(
        TRIPLE_RELATION,
        &[
            XML,
            "http://www.w3.org/2000/01/rdf-schema#subClassOf",
            "http://www.w3.org/2000/01/rdf-schema#Literal"
        ]
    )));
}

#[test]
fn xml_literal_value_space_is_disjoint_from_default_and_numeric_spaces() {
    let rule = RdfXmlLiteralRuleId::GrdfD1;
    let relation = "urn:test:xml-conflict";
    let others = Rdf12Datatype::ALL
        .iter()
        .map(|d| (rule.conflict_definition(*d, relation), d.iri()))
        .chain(RdfNumericLiteralRuleId::ALL.into_iter().map(|n| {
            (
                rule.numeric_conflict_definition(n, relation),
                n.datatype_iri(),
            )
        }));
    for (definition, other) in others {
        let rules = [definition];
        let xml = Fact::new(TRIPLE_RELATION, &["member", TYPE, XML]);
        let same = Fact::new(TRIPLE_RELATION, &["member", TYPE, other]);
        let distinct = Fact::new(TRIPLE_RELATION, &["other", TYPE, other]);
        let witness = Fact::new(relation, &["member"]);
        assert!(!closure(&rules, &[xml.clone(), distinct]).contains(&witness));
        assert!(closure(&rules, &[xml, same]).contains(&witness), "{other}");
    }
}

#[test]
fn xml_literal_lexical_mapping_separates_ill_typed_forms_from_refusals() {
    let rule = RdfXmlLiteralRuleId::GrdfD1;
    // W3C rdfs-entailment-test001: "<" is not self-contained XML content.
    assert_eq!(
        rule.interpret("<").unwrap_err(),
        RdfXmlLiteralError::InvalidLexical
    );
    assert_eq!(
        rule.interpret("<a b='1' c=\"2\"/>").unwrap(),
        rule.interpret("<a c='2' b=\"1\"></a>").unwrap()
    );
    assert_eq!(
        rule.interpret("<a><b>").unwrap_err(),
        RdfXmlLiteralError::InvalidLexical
    );
    let deep = format!("{}{}", "<a>".repeat(100), "</a>".repeat(100));
    assert_eq!(
        rule.interpret(&deep).unwrap_err(),
        RdfXmlLiteralError::TooDeep
    );
}

#[test]
fn xml_literal_id_round_trips_through_checked_serde_name() {
    let text = serde_json::to_string(&RdfXmlLiteralRuleId::GrdfD1).unwrap();
    assert_eq!(text, "\"grdf-d1\"");
    assert_eq!(
        serde_json::from_str::<RdfXmlLiteralRuleId>(&text).unwrap(),
        RdfXmlLiteralRuleId::GrdfD1
    );
}
