//! Opt-in GrdfD1, class and disjointness clauses for every selectable datatype.

#[path = "support/relations.rs"]
mod relations;

use rdf_reasoning::{
    RDF12_LITERAL_DATATYPE_RELATION as META, Rdf12Datatype, Rdf12LiteralRuleId,
    RdfMappedDatatype as M, RdfSelectedDatatype as D, RdfSelectedDatatypeConflictId as C,
    TRIPLE_RELATION,
};
use relations::{Fact, closure};

const TYPE: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";

#[test]
fn selected_clauses_fix_the_same_datatype_in_premise_and_head() {
    // RDF 1.2 Semantics, RDF/datatype entailment, GrdfD1.
    for datatype in D::ALL {
        let iri = datatype.iri();
        let rules = [datatype.definition()];
        let input = [Fact::new(META, &["literal:exact", iri])];
        assert!(
            closure(&rules, &input)
                .contains(&Fact::new(TRIPLE_RELATION, &["literal:exact", TYPE, iri]))
        );
        let wrong = [Fact::new(META, &["literal:exact", "urn:opaque"])];
        assert_eq!(closure(&rules, &wrong).len(), 1);
        assert!(closure(&rules, &[]).is_empty());
    }
    assert_eq!(Rdf12LiteralRuleId::ALL.len(), 3);
}

#[test]
fn selected_declarations_are_ground_axioms() {
    for datatype in D::ALL {
        let result = closure(&datatype.class_definitions(), &[]);
        assert_eq!(result.len(), 2);
        for (predicate, object) in [
            (TYPE, "http://www.w3.org/2000/01/rdf-schema#Datatype"),
            (
                "http://www.w3.org/2000/01/rdf-schema#subClassOf",
                "http://www.w3.org/2000/01/rdf-schema#Literal",
            ),
        ] {
            assert!(result.contains(&Fact::new(
                TRIPLE_RELATION,
                &[datatype.iri(), predicate, object]
            )));
        }
    }
}

#[test]
fn conflict_pairs_are_exactly_the_disjoint_value_spaces() {
    let mut pairs = 0;
    for a in D::ALL {
        assert_eq!(C::try_new(a, M::Selected(a)), None);
        for b in D::ALL {
            let id = C::try_new(a, M::Selected(b));
            assert_eq!(id.is_some(), a.is_disjoint_from(b), "{a:?}/{b:?}");
            assert_eq!(id, C::try_new(b, M::Selected(a)));
            pairs += usize::from(id.is_some());
        }
        for default in Rdf12Datatype::ALL {
            let id = C::try_new(a, M::Default(*default));
            assert_eq!(id.is_some(), a.is_disjoint_from_default(*default));
        }
    }
    assert_eq!(
        pairs,
        2 * C::selected(&D::ALL)
            .filter(|id| matches!(id.datatypes()[1], M::Selected(_)))
            .count()
    );
}

#[test]
fn disjointness_witnesses_one_shared_member() {
    for id in C::selected(&D::ALL) {
        let [first, second] = id.datatypes();
        let rules = [id.definition()];
        let a = Fact::new(TRIPLE_RELATION, &["member", TYPE, first.iri()]);
        let b = Fact::new(TRIPLE_RELATION, &["member", TYPE, second.iri()]);
        let other = Fact::new(TRIPLE_RELATION, &["other", TYPE, second.iri()]);
        let relation = id.witness_relation();
        let witness = Fact::new(&relation, &["member"]);
        assert!(!closure(&rules, &[a.clone(), other]).contains(&witness));
        assert!(!closure(&rules, std::slice::from_ref(&a)).contains(&witness));
        assert!(closure(&rules, &[a, b]).contains(&witness));
    }
}

#[test]
fn witness_relations_are_distinct_per_pair() {
    let mut relations: Vec<_> = C::selected(&D::ALL).map(C::witness_relation).collect();
    let total = relations.len();
    relations.sort();
    relations.dedup();
    assert_eq!(relations.len(), total);
}
