//! Opt-in exact numeric GrdfD1 catalogue regressions.

#[path = "support/relations.rs"]
mod relations;

use rdf_reasoning::{
    RDF12_LITERAL_DATATYPE_RELATION as META, Rdf12Datatype, Rdf12LiteralRuleId,
    RdfNumericDatatypeConflictId, RdfNumericLiteralRuleId, RdfNumericValueSpace, TRIPLE_RELATION,
    XsdNumericDatatype,
};
use relations::{Fact, closure};

#[test]
fn selected_numeric_clauses_fix_the_same_datatype_in_premise_and_head() {
    // RDF 1.2 Semantics, RDF/datatype entailment, GrdfD1.
    for (rule, datatype) in [
        (RdfNumericLiteralRuleId::Integer, "integer"),
        (RdfNumericLiteralRuleId::Decimal, "decimal"),
        (RdfNumericLiteralRuleId::Float, "float"),
        (RdfNumericLiteralRuleId::Double, "double"),
        (RdfNumericLiteralRuleId::Int, "int"),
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
    for rule in RdfNumericLiteralRuleId::ALL {
        numeric_default_conflict_requires_one_member(rule);
    }
}

fn numeric_default_conflict_requires_one_member(rule: RdfNumericLiteralRuleId) {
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
    for kind in RdfNumericLiteralRuleId::ALL {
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

const TYPE: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";

#[test]
fn selected_numeric_ids_reuse_the_shared_xsd_datatypes() {
    for (rule, datatype) in [
        (
            RdfNumericLiteralRuleId::Integer,
            XsdNumericDatatype::Integer,
        ),
        (
            RdfNumericLiteralRuleId::Decimal,
            XsdNumericDatatype::Decimal,
        ),
        (RdfNumericLiteralRuleId::Float, XsdNumericDatatype::Float),
        (RdfNumericLiteralRuleId::Double, XsdNumericDatatype::Double),
        (RdfNumericLiteralRuleId::Int, XsdNumericDatatype::Int),
    ] {
        assert_eq!(rule.xsd_datatype(), datatype);
        assert_eq!(rule.datatype_iri(), datatype.iri());
        assert_eq!(
            RdfNumericLiteralRuleId::from_xsd_datatype(datatype),
            Some(rule)
        );
        assert_eq!(
            RdfNumericLiteralRuleId::from_datatype_iri(datatype.iri()),
            Some(rule)
        );
    }
    assert_eq!(
        RdfNumericLiteralRuleId::from_xsd_datatype(XsdNumericDatatype::Long),
        None
    );
    assert_eq!(
        RdfNumericLiteralRuleId::from_datatype_iri("http://www.w3.org/2001/XMLSchema#FLOAT"),
        None
    );
}

#[test]
fn float_double_and_decimal_value_spaces_are_pairwise_disjoint() {
    use RdfNumericLiteralRuleId::{Decimal, Double, Float, Int, Integer};
    assert_eq!(Integer.value_space(), RdfNumericValueSpace::Decimal);
    assert_eq!(Int.value_space(), RdfNumericValueSpace::Decimal);
    assert!(!Int.is_disjoint_from(Integer));
    assert!(!Int.is_disjoint_from(Decimal));
    assert_eq!(RdfNumericDatatypeConflictId::try_new(Int, Integer), None);
    assert_eq!(RdfNumericDatatypeConflictId::try_new(Int, Decimal), None);
    assert_eq!(
        RdfNumericDatatypeConflictId::try_new(Double, Int),
        Some(RdfNumericDatatypeConflictId::IntDouble)
    );
    assert_eq!(Decimal.value_space(), RdfNumericValueSpace::Decimal);
    assert_eq!(Float.value_space(), RdfNumericValueSpace::Float);
    assert_eq!(Double.value_space(), RdfNumericValueSpace::Double);
    assert!(!Integer.is_disjoint_from(Decimal));
    assert_eq!(
        RdfNumericDatatypeConflictId::try_new(Integer, Decimal),
        None
    );
    let mut pairs = 0;
    for a in RdfNumericLiteralRuleId::ALL {
        assert_eq!(RdfNumericDatatypeConflictId::try_new(a, a), None);
        for b in RdfNumericLiteralRuleId::ALL {
            let id = RdfNumericDatatypeConflictId::try_new(a, b);
            assert_eq!(id.is_some(), a.is_disjoint_from(b), "{a:?}/{b:?}");
            assert_eq!(id, RdfNumericDatatypeConflictId::try_new(b, a));
            pairs += usize::from(id.is_some());
        }
    }
    assert_eq!(pairs, 2 * RdfNumericDatatypeConflictId::ALL.len());
}

#[test]
fn numeric_disjointness_witnesses_one_shared_member() {
    for id in RdfNumericDatatypeConflictId::ALL {
        let [first, second] = id.datatypes();
        assert_eq!(
            RdfNumericDatatypeConflictId::try_new(second, first),
            Some(id)
        );
        assert!(id.witness_relation().ends_with(id.name()));
        let rules = [id.definition()];
        let a = Fact::new(TRIPLE_RELATION, &["member", TYPE, first.datatype_iri()]);
        let b = Fact::new(TRIPLE_RELATION, &["member", TYPE, second.datatype_iri()]);
        let other = Fact::new(TRIPLE_RELATION, &["other", TYPE, second.datatype_iri()]);
        let witness = Fact::new(id.witness_relation(), &["member"]);
        assert!(!closure(&rules, &[a.clone(), other]).contains(&witness));
        assert!(!closure(&rules, std::slice::from_ref(&a)).contains(&witness));
        assert!(closure(&rules, &[a, b]).contains(&witness));
    }
}

#[test]
fn numeric_ids_round_trip_through_checked_serde_names() {
    for (rule, name) in [
        (RdfNumericLiteralRuleId::Float, "\"float\""),
        (RdfNumericLiteralRuleId::Double, "\"double\""),
        (RdfNumericLiteralRuleId::Int, "\"int\""),
    ] {
        assert_eq!(serde_json::to_string(&rule).unwrap(), name);
        assert_eq!(
            serde_json::from_str::<RdfNumericLiteralRuleId>(name).unwrap(),
            rule
        );
    }
    for id in RdfNumericDatatypeConflictId::ALL {
        let text = serde_json::to_string(&id).unwrap();
        assert_eq!(text, format!("\"{}\"", id.name()));
        assert_eq!(
            serde_json::from_str::<RdfNumericDatatypeConflictId>(&text).unwrap(),
            id
        );
    }
}

#[test]
fn int_values_are_the_integer_values_in_the_int_range() {
    // XSD 1.1 Part 2, 3.4.17: int is derived from long, ultimately from integer.
    let int = RdfNumericLiteralRuleId::Int.xsd_datatype();
    let integer = RdfNumericLiteralRuleId::Integer.xsd_datatype();
    assert_eq!(
        int.parse_lexical("+003").unwrap(),
        integer.parse_lexical("3").unwrap()
    );
    assert!(int.parse_lexical("2147483647").is_ok());
    assert!(int.parse_lexical("-2147483648").is_ok());
    for invalid in [" 3 ", "3 ", "3.0", "", "2147483648", "-2147483649"] {
        assert!(int.parse_lexical(invalid).is_err(), "{invalid:?}");
    }
}
