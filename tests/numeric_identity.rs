//! The policies for equal numbers, and the cases that every product can run.
use rdf_reasoning::{
    NumericIdentityCase as Case, NumericIdentityPolicy as Policy, RdfSelectedDatatype as D,
    RdfValueIdentity, XsdNumericDatatype,
};
use std::hash::{DefaultHasher, Hash, Hasher};

fn identity(datatype: D, lexical: &str, policy: Policy) -> RdfValueIdentity {
    let value = datatype.interpret(lexical).unwrap();
    value.into_identity(datatype, policy)
}
fn number((datatype, lexical): (XsdNumericDatatype, &str), policy: Policy) -> RdfValueIdentity {
    identity(D::from_iri(datatype.iri()).unwrap(), lexical, policy)
}
fn hash(identity: &RdfValueIdentity) -> u64 {
    let mut hasher = DefaultHasher::new();
    identity.hash(&mut hasher);
    hasher.finish()
}

#[test]
fn every_case_has_the_answer_of_each_policy() {
    for case in Case::ALL {
        for policy in Policy::ALL {
            let [left, right] = [case.left, case.right].map(|side| number(side, policy));
            assert_eq!(left == right, case.is_same(policy), "{policy}: {case:?}");
            if left == right {
                assert_eq!(hash(&left), hash(&right), "{policy}: {case:?}");
            }
        }
    }
    for policy in Policy::ALL {
        let mut first = Case::ALL.iter().map(|case| case.same_from);
        assert!(first.any(|first| first == Some(policy)), "{policy}");
    }
}

/// A policy with more equal numbers never separates two that are equal under another.
#[test]
fn each_policy_keeps_the_equal_numbers_of_the_one_before() {
    let sides = Case::ALL.iter().flat_map(|case| [case.left, case.right]);
    let sides: Vec<_> = sides.collect();
    for left in &sides {
        for right in &sides {
            let same = Policy::ALL.map(|policy| number(*left, policy) == number(*right, policy));
            assert!(same.is_sorted(), "{left:?} {right:?}: {same:?}");
        }
    }
}

#[test]
fn other_values_do_not_depend_on_the_policy() {
    let xsd = |name: &str| {
        let iri = format!("http://www.w3.org/2001/XMLSchema#{name}");
        D::from_iri(&iri).unwrap()
    };
    for policy in Policy::ALL {
        for (left, right, same) in [
            (("boolean", "1"), ("boolean", "true"), true),
            (("time", "12:00:00Z"), ("time", "13:00:00+01:00"), false),
            (("duration", "P12M"), ("yearMonthDuration", "P1Y"), true),
            (("token", "a"), ("NCName", "a"), true),
            (("hexBinary", "0a"), ("hexBinary", "0A"), true),
            (("boolean", "1"), ("integer", "1"), false),
            (("token", "1"), ("integer", "1"), false),
        ] {
            let [a, b] = [left, right].map(|(name, text)| identity(xsd(name), text, policy));
            assert_eq!(a == b, same, "{policy}: {left:?} {right:?}");
        }
    }
}

#[test]
fn names_are_the_same_in_text_options_and_transport() {
    let names = Policy::ALL.map(Policy::name);
    assert_eq!(names, ["xsd-strict", "xsd-value-spaces", "exact-number"]);
    for policy in Policy::ALL {
        assert_eq!(policy.to_string(), policy.name());
        assert_eq!(policy.name().parse(), Ok(policy));
        let text = serde_json::to_string(&policy).unwrap();
        assert_eq!(text, format!("\"{}\"", policy.name()));
        assert_eq!(serde_json::from_str::<Policy>(&text).unwrap(), policy);
        let bytes = postcard::to_allocvec(&policy).unwrap();
        assert_eq!(postcard::from_bytes::<Policy>(&bytes).unwrap(), policy);
    }
    let unknown = "XsdStrict".parse::<Policy>().unwrap_err();
    assert_eq!(
        unknown.to_string(),
        "expected the numeric identity policy xsd-strict, xsd-value-spaces or exact-number"
    );
}
