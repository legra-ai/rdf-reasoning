//! `rdf:PlainLiteral`: the values of `xsd:string` and `rdf:langString`.
use rdf_reasoning::{
    Rdf12Datatype, RdfMappedDatatype as M, RdfMappedDatatypeSet as Set, RdfSelectedDatatype as D,
    RdfSelectedValue as Value, RdfValueCapacity, RdfValueSpace, XsdDatatype as X,
};

const PLAIN: D = D::PlainLiteral;
const STRING: M = M::Default(Rdf12Datatype::String);
const LANG: M = M::Default(Rdf12Datatype::LangString);
const DIRECTED: M = M::Default(Rdf12Datatype::DirLangString);

fn xsd(datatype: X) -> D {
    D::from_xsd(datatype).unwrap()
}

#[test]
fn the_part_after_the_last_at_sign_is_the_language_tag() {
    let plain = |lexical: &str| PLAIN.interpret(lexical).unwrap();
    assert_eq!(plain("a@"), Value::interpret_string("a").unwrap());
    assert_eq!(plain("a@"), xsd(X::Token).interpret("a").unwrap());
    let english = Value::interpret_language_string("a", "en").unwrap();
    assert_eq!(plain("a@en"), english);
    assert_eq!(plain("a@EN"), english);
    assert_ne!(plain("a@en-GB"), english);
    assert_ne!(plain("a@"), english);
    let mail = Value::interpret_string("me@example.org").unwrap();
    assert_eq!(plain("me@example.org@"), mail);
    assert_eq!(plain("@"), Value::interpret_string("").unwrap());
    for invalid in [
        "",
        "a",
        "a@e n",
        "a@en-",
        "a@-en",
        "a@1",
        "a@en--ltr",
        "a@abcdefghi",
    ] {
        let error = PLAIN.interpret(invalid).unwrap_err();
        assert!(error.is_ill_typed(), "{invalid}: {error}");
    }
    assert!(Value::interpret_language_string("a", "").is_err());
}

#[test]
fn it_contains_text_with_and_without_a_language_tag_but_no_directed_text() {
    let tagged = Value::interpret_language_string("a", "en").unwrap();
    let string = Value::interpret_string("a").unwrap();
    assert!(tagged.is_member_of(PLAIN) && string.is_member_of(PLAIN));
    assert!(tagged.is_member_of_mapped(LANG) && !tagged.is_member_of_mapped(STRING));
    assert!(string.is_member_of_mapped(STRING) && !string.is_member_of_mapped(LANG));
    assert!(!tagged.is_member_of_mapped(DIRECTED) && !tagged.is_member_of(xsd(X::Token)));
    assert_eq!(tagged.value_space(), RdfValueSpace::PlainLiteral);
    for (datatype, lexical) in [(X::Integer, "1"), (X::AnyUri, "a"), (X::Boolean, "true")] {
        let value = xsd(datatype).interpret(lexical).unwrap();
        assert!(!value.is_member_of(PLAIN), "{datatype:?}");
    }
}

#[test]
fn relations_with_other_datatypes_follow_the_values() {
    for other in D::ALL.into_iter().filter(|other| *other != PLAIN) {
        let is_text = other.value_space() == RdfValueSpace::String;
        assert_eq!(other.is_subset_of(PLAIN), is_text, "{other:?}");
        assert_eq!(other.is_disjoint_from(PLAIN), !is_text, "{other:?}");
        assert_eq!(PLAIN.is_disjoint_from(other), !is_text, "{other:?}");
        assert!(!PLAIN.is_subset_of(other), "{other:?}");
    }
    for datatype in Rdf12Datatype::ALL {
        assert!(!PLAIN.is_subset_of_default(*datatype));
        let is_disjoint = PLAIN.is_disjoint_from_default(*datatype);
        assert_eq!(is_disjoint, *datatype == Rdf12Datatype::DirLangString);
    }
    assert!(PLAIN.is_subset_of(PLAIN) && !PLAIN.has_finite_value_space());
}

#[test]
fn regions_put_both_kinds_of_text_in_it() {
    let map = Set::with_defaults([PLAIN, xsd(X::Token)]);
    let set = |members: &[M]| members.iter().copied().collect::<Set>();
    let mut profiles: Vec<_> = map
        .regions()
        .iter()
        .map(|region| region.profile())
        .collect();
    let plain = M::Selected(PLAIN);
    let mut expected = vec![
        set(&[STRING, plain]),
        set(&[STRING, plain, M::Selected(xsd(X::Token))]),
        set(&[LANG, plain]),
        set(&[DIRECTED]),
    ];
    profiles.sort();
    expected.sort();
    assert_eq!(profiles, expected);
    let mut capacities = map.regions().into_iter().map(|region| region.capacity());
    assert!(capacities.all(|capacity| capacity == RdfValueCapacity::Infinite));
    assert!(set(&[LANG, plain]).has_common_value());
    assert!(!set(&[LANG, STRING, plain]).has_common_value());
    assert!(!set(&[DIRECTED, plain]).has_common_value());
}
