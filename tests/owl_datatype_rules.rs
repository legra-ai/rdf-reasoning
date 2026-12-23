//! `dt-eq` and `dt-diff` for literals of every datatype, by the identity of a policy.
#[path = "support/relations.rs"]
mod relations;
use datalog_structural_model::Rule;
use rdf_reasoning::{
    NumericIdentityPolicy as Policy, OWL_LITERAL_VALUE_RELATION, OwlDatatypeRuleId as Id,
    RdfSelectedDatatype as D, RdfValueIdentity, TRIPLE_RELATION,
};
use relations::{Fact, closure};

const SAME: &str = "http://www.w3.org/2002/07/owl#sameAs";
const DIFFERENT: &str = "http://www.w3.org/2002/07/owl#differentFrom";

/// Seven literals, of which the last has no known value.
const LITERALS: [(&str, &str); 7] = [
    ("integer", "1"),
    ("decimal", "1.0"),
    ("double", "1"),
    ("date", "2026-01-01Z"),
    ("date", "2026-01-01+00:00"),
    ("boolean", "true"),
    ("integer", "one"),
];

fn facts(policy: Policy) -> Vec<Fact> {
    let mut values: Vec<RdfValueIdentity> = Vec::new();
    let mut facts = Vec::new();
    for (name, lexical) in LITERALS {
        let iri = format!("http://www.w3.org/2001/XMLSchema#{name}");
        let datatype = D::from_iri(&iri).unwrap();
        let Ok(value) = datatype.interpret(lexical) else {
            continue;
        };
        let value = value.into_identity(datatype, policy);
        let known = values.iter().position(|known| *known == value);
        let place = known.unwrap_or_else(|| {
            values.push(value);
            values.len() - 1
        });
        let literal = format!("{name} {lexical}");
        let key = format!("value {place}");
        facts.push(Fact::new(OWL_LITERAL_VALUE_RELATION, &[&literal, &key]));
    }
    facts
}

#[test]
fn literals_are_the_same_or_different_by_the_policy() {
    let rules: Vec<_> = Id::ALL.iter().map(|id| id.definition()).collect();
    let numbers = ["integer 1", "decimal 1.0", "double 1"];
    for (policy, same_numbers) in Policy::ALL.into_iter().zip([0, 1, 3]) {
        let input = facts(policy);
        let all = closure(&rules, &input);
        let has = |a, p, b| all.contains(&Fact::new(TRIPLE_RELATION, &[a, p, b]));
        let mut same = 0;
        for (place, left) in numbers.iter().enumerate() {
            assert!(has(left, SAME, left) && !has(left, DIFFERENT, left));
            for right in &numbers[place + 1..] {
                same += usize::from(has(left, SAME, right));
                // Exactly one of the two, and for both orders.
                assert_ne!(has(left, SAME, right), has(left, DIFFERENT, right));
                assert_eq!(has(left, SAME, right), has(right, SAME, left));
                assert_eq!(has(left, DIFFERENT, right), has(right, DIFFERENT, left));
            }
        }
        assert_eq!(same, same_numbers, "{policy}");
        assert!(has("date 2026-01-01Z", SAME, "date 2026-01-01+00:00"));
        assert!(has("boolean true", DIFFERENT, "integer 1"));
        // Six known values, and a conclusion for each ordered pair of them.
        assert_eq!(all.len(), input.len() + 6 * 6, "{policy}");
        assert!(
            !all.iter()
                .any(|fact| fact.1.contains(&"integer one".into()))
        );
    }
}

#[test]
fn clauses_and_names_round_trip() {
    assert_eq!(
        Id::ALL.iter().map(|id| id.name()).collect::<Vec<_>>(),
        ["dt-eq", "dt-diff"]
    );
    for id in Id::ALL {
        let text = serde_json::to_string(id).unwrap();
        assert_eq!(text, format!("\"{}\"", id.name()));
        assert_eq!(serde_json::from_str::<Id>(&text).unwrap(), *id);
        let bytes = postcard::to_allocvec(id).unwrap();
        assert_eq!(postcard::from_bytes::<Id>(&bytes).unwrap(), *id);
        let rule = id.definition();
        assert!(rule.is_safe());
        let text = serde_json::to_string(&rule).unwrap();
        assert_eq!(serde_json::from_str::<Rule>(&text).unwrap(), rule);
    }
    assert!(serde_json::from_str::<Id>("\"numeric/dt-eq\"").is_err());
}
