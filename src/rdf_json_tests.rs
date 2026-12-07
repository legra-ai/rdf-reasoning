//! Requirement-specific RDF JSON lexical/value mapping tests.
use crate::{RdfJsonError, RdfJsonValue};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
fn value(text: &str) -> RdfJsonValue {
    RdfJsonValue::parse_lexical(text).unwrap()
}
fn hash(value: &RdfJsonValue) -> u64 {
    let mut state = DefaultHasher::new();
    value.hash(&mut state);
    state.finish()
}

/// RDF 1.2 Concepts A.3: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-json> — Objects map to unordered maps; arrays map to ordered lists; escapes decode before identity.
/// Requirement RDF12-JSON-VALUES: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-json>.
#[test]
fn json_value_identity_is_recursive_and_distinct_from_lexical_identity() {
    let a = value(r#"{"a":[1,"\u0062",null,true],"c":{}}"#);
    let b = value(r#" { "c": {}, "a": [1.0,"b",null,true] } "#);
    assert_eq!(a, b);
    assert_eq!(hash(&a), hash(&b));
    assert_ne!(a.lexical(), b.lexical());
    assert_ne!(value("[1,2]"), value("[2,1]"));
    assert_ne!(value("true"), value("1"));
    assert_ne!(value("null"), value("false"));
    assert_ne!(value(r#""é""#), value(r#""e\u0301""#));
}

/// RDF 1.2 Concepts A.3 and RFC7493 §§2.1,2.3: decoded duplicate names, noncharacters and lone surrogates are excluded.
/// Requirement RDF12-JSON-VALUES: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-json>.
#[test]
fn json_lexical_admission_checks_ijson_without_repairing_input() {
    for invalid in [
        r#"{"a":1,"\u0061":2}"#,
        r#"{"outer":{"x":0,"x":1}}"#,
        r#""\ud800""#,
        r#""\udfff""#,
        r#""\ufffe""#,
        r#""\udbff\udfff""#,
        r#"{"\ufdd0":0}"#,
        "[1,]",
        "NaN",
        "Infinity",
        "01",
        "+1",
        "1 2",
        "/*c*/0",
    ] {
        assert_eq!(
            RdfJsonValue::parse_lexical(invalid),
            Err(RdfJsonError::InvalidLexical),
            "{invalid}"
        );
    }
    assert_eq!(value(r#""\ud83d\ude00""#), value(r#""😀""#));
    assert!(RdfJsonValue::parse_lexical(r#""\u0000""#).is_ok());
    assert!(RdfJsonValue::parse_lexical(r#"{"A":1,"a":2}"#).is_ok());
}

/// RDF 1.2 Concepts A.3: JSON numbers map directly to xsd:double using nearest ties-to-even, including signed zero and overflow.
/// Requirement RDF12-JSON-NUMBER-ROUNDING: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-json>.
#[test]
fn json_numbers_use_binary64_identity_without_integer_or_decimal_intermediates() {
    assert_eq!(value("9007199254740992"), value("9007199254740993"));
    assert_eq!(
        value("1.00000000000000011102230246251565404236316680908203125"),
        value("1")
    );
    assert_ne!(
        value("1.00000000000000011102230246251565404236316680908203126"),
        value("1")
    );
    assert_eq!(
        value("-0").as_double().unwrap().to_bits(),
        0x8000_0000_0000_0000
    );
    assert_eq!(value("5e-324").as_double().unwrap().to_bits(), 1);
    assert!(value("true").as_double().is_none());
    assert_ne!(value("-0"), value("0"));
    assert_eq!(value("-1e-99999"), value("-0.0"));
    assert_eq!(value("1e99999"), value("2e99999"));
    assert_ne!(value("1e99999"), value("-1e99999"));
}

/// Checked semantic transport must reapply A.3 admission in JSON and non-self-describing binary formats.
#[test]
fn json_values_round_trip_with_checked_lexical_transport() {
    let original = value(r#" {"a":-0,"b":[1e99999,"payload"]} "#);
    let json = serde_json::to_string(&original).unwrap();
    let bytes = postcard::to_allocvec(&original).unwrap();
    let decoded: RdfJsonValue = postcard::from_bytes(&bytes).unwrap();
    assert_eq!(decoded, original);
    assert_eq!(decoded.lexical(), original.lexical());
    assert_eq!(
        serde_json::from_str::<RdfJsonValue>(&json).unwrap(),
        original
    );
    for lexical in [r#"{"a":1,"a":2}"#, r#""\uffff""#, "NaN"] {
        assert!(
            serde_json::from_str::<RdfJsonValue>(&serde_json::to_string(lexical).unwrap()).is_err()
        );
        assert!(
            postcard::from_bytes::<RdfJsonValue>(&postcard::to_allocvec(lexical).unwrap()).is_err()
        );
    }
}

/// Resource policy is distinct from lexical invalidity and must survive the semantic transport boundary.
#[test]
fn json_resource_limits_are_explicit_and_do_not_return_partial_values() {
    let at_limit = format!("{}0", " ".repeat(crate::RDF_JSON_MAX_BYTES - 1));
    assert!(RdfJsonValue::parse_lexical(&at_limit).is_ok());
    let at_nodes = format!("[{}0]", "0,".repeat(crate::RDF_JSON_MAX_NODES - 2));
    assert!(RdfJsonValue::parse_lexical(&at_nodes).is_ok());
    let too_large = " ".repeat(crate::RDF_JSON_MAX_BYTES + 1);
    assert_eq!(
        RdfJsonValue::parse_lexical(&too_large),
        Err(RdfJsonError::InputTooLarge)
    );
    let limit = crate::RDF_JSON_MAX_DEPTH;
    assert!(
        RdfJsonValue::parse_lexical(&format!("{}0{}", "[".repeat(limit), "]".repeat(limit)))
            .is_ok()
    );
    let deep = format!("{}0{}", "[".repeat(limit + 1), "]".repeat(limit + 1));
    assert_eq!(
        RdfJsonValue::parse_lexical(&deep),
        Err(RdfJsonError::TooDeep)
    );
    assert!(postcard::from_bytes::<RdfJsonValue>(&postcard::to_allocvec(&deep).unwrap()).is_err());
    let many = format!("[{}0]", "0,".repeat(crate::RDF_JSON_MAX_NODES));
    assert_eq!(
        RdfJsonValue::parse_lexical(&many),
        Err(RdfJsonError::TooManyNodes)
    );
}
