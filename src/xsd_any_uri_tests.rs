//! XSD anyURI uses XML character identity, not URI syntax or URL normalization.
use crate::{Rdf12Datatype, XSD_ANY_URI_MAX_BYTES, XsdAnyUriError as E, XsdAnyUriValue as V};
use serde::{Deserialize, Serialize};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

fn value(text: &str) -> V {
    V::parse_lexical(text).unwrap()
}

fn hash(value: &V) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

/// Requirement RDF11-XSD-anyURI: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-anyURI: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#anyURI>.
#[test]
fn any_uri_lexical_mapping_preserves_relative_absolute_and_non_iri_strings() {
    for text in [
        "",
        "relative/path",
        "../segment?x=1#part",
        "#fragment",
        "https://例え.テスト/路径?q=è#片",
        "mailto:person@example.org",
        "urn:example:item",
        "not an IRI",
        "http://[",
        "%",
        "<>{}|\\^`\"",
    ] {
        let interpreted = value(text);
        assert_eq!(interpreted.lexical(), text);
        assert_eq!(interpreted.value(), text);
    }
    for text in ["not an IRI", "http://[", "%"] {
        assert!(iri_rfc3987::IriRef::parse(text).is_err());
        assert!(V::parse_lexical(text).is_ok());
    }
    assert!(Rdf12Datatype::recognize_iri("http://www.w3.org/2001/XMLSchema#anyURI").is_none());
}

/// Requirement RDF11-XSD-anyURI: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-anyURI: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#anyURI>.
#[test]
fn any_uri_raw_whitespace_and_xml_characters_are_not_preprocessed() {
    for text in [
        " a  b ",
        "\tline\r\nnext\t",
        "\u{85}\u{2028}",
        "\u{1}",
        "\u{e000}",
    ] {
        assert_eq!(value(text).value(), text);
        assert_eq!(value(text).lexical(), text);
    }
    assert_ne!(value(" a "), value("a"));
    assert_ne!(value("a\tb"), value("a b"));
    assert_ne!(value("a\r\nb"), value("a\nb"));
}

/// Requirement RDF11-XSD-anyURI: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-anyURI: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#anyURI>.
#[test]
fn any_uri_xml11_character_endpoints_and_forbidden_values_are_checked() {
    for character in [
        '\u{1}',
        '\u{8}',
        '\t',
        '\u{b}',
        '\u{1f}',
        ' ',
        '\u{7f}',
        '\u{85}',
        '\u{d7ff}',
        '\u{e000}',
        '\u{fdd0}',
        '\u{fffd}',
        '\u{10000}',
        '\u{1fffe}',
        '\u{10ffff}',
    ] {
        let text = format!("before{character}after");
        assert_eq!(value(&text).value(), text);
    }
    for character in ['\0', '\u{fffe}', '\u{ffff}'] {
        assert_eq!(
            V::parse_lexical(&format!("before{character}after")),
            Err(E::InvalidLexical)
        );
    }
    // Surrogates cannot inhabit a Rust str; the JSON decoder rejects their escapes.
    for text in [r#""\ud800""#, r#""\udfff""#] {
        assert!(serde_json::from_str::<V>(text).is_err());
    }
    assert_eq!(
        serde_json::from_str::<V>(r#""\ud800\udc00""#).unwrap(),
        value("\u{10000}")
    );
}

/// Requirement RDF11-XSD-anyURI: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-anyURI: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#anyURI>.
#[test]
fn any_uri_equality_and_hash_use_exact_characters_without_uri_equivalence() {
    for (left, right) in [
        ("https://EXAMPLE.org/a", "https://example.org/a"),
        ("https://example.org/%7e", "https://example.org/~"),
        ("https://example.org/%7e", "https://example.org/%7E"),
        ("a/../b", "b"),
        ("é", "e\u{301}"),
        (" a ", "a"),
    ] {
        assert_ne!(value(left), value(right));
    }
    let original = value("https://例え.テスト/%7e?q=é");
    assert_eq!(original, original.clone());
    assert_eq!(hash(&original), hash(&value(original.lexical())));
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Envelope {
    values: [V; 2],
}
#[derive(Serialize)]
struct RawEnvelope<'a> {
    values: [&'a str; 2],
}

/// Requirement RDF11-XSD-anyURI: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-anyURI: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#anyURI>.
#[test]
fn any_uri_nested_text_and_binary_transport_rechecks_lexical_forms() {
    let envelope = Envelope {
        values: [value(" not an IRI \t"), value("\u{1}e\u{301}%7e")],
    };
    let json = serde_json::to_string(&envelope).unwrap();
    assert_eq!(serde_json::from_str::<Envelope>(&json).unwrap(), envelope);
    assert_eq!(
        postcard::from_bytes::<Envelope>(&postcard::to_allocvec(&envelope).unwrap()).unwrap(),
        envelope
    );
    assert_eq!(serde_json::to_string(&value("x")).unwrap(), "\"x\"");
    assert_eq!(
        postcard::to_allocvec(&value("x")).unwrap(),
        postcard::to_allocvec("x").unwrap()
    );
    for bad in ["\0", "\u{fffe}", "\u{ffff}"] {
        let raw = RawEnvelope {
            values: ["valid", bad],
        };
        assert!(serde_json::from_str::<Envelope>(&serde_json::to_string(&raw).unwrap()).is_err());
        assert!(postcard::from_bytes::<Envelope>(&postcard::to_allocvec(&raw).unwrap()).is_err());
    }
    for bad in [r#"{"lexical":"x","value":"x"}"#, "null", "true", "[]"] {
        assert!(serde_json::from_str::<V>(bad).is_err());
    }
}

/// Requirement RDF11-XSD-anyURI: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-anyURI: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#anyURI>.
#[test]
fn any_uri_utf8_byte_budget_is_distinct_from_invalid_lexical_forms() {
    // bounded: public one-literal cap and exactly one excess byte for refusal.
    let exact = "é".repeat(XSD_ANY_URI_MAX_BYTES / 2);
    assert_eq!(exact.len(), XSD_ANY_URI_MAX_BYTES);
    assert_eq!(value(&exact).value(), exact);
    let oversized = format!("{exact}a");
    assert_eq!(V::parse_lexical(&oversized), Err(E::InputTooLarge));
    let oversized_invalid = format!("\0{exact}");
    assert_eq!(V::parse_lexical(&oversized_invalid), Err(E::InputTooLarge));
    assert_eq!(V::parse_lexical("\0"), Err(E::InvalidLexical));
}

/// Requirement RDF11-XSD-anyURI: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-anyURI: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#anyURI>.
#[test]
fn any_uri_transport_reapplies_byte_budget_and_errors_are_typed() {
    // bounded: exactly the public one-literal cap, plus one byte for refusal.
    let exact = "a".repeat(XSD_ANY_URI_MAX_BYTES);
    let valid = RawEnvelope {
        values: ["first", &exact],
    };
    assert!(serde_json::from_str::<Envelope>(&serde_json::to_string(&valid).unwrap()).is_ok());
    assert!(postcard::from_bytes::<Envelope>(&postcard::to_allocvec(&valid).unwrap()).is_ok());
    let oversized = format!("{exact}a");
    let invalid = RawEnvelope {
        values: ["first", &oversized],
    };
    assert!(serde_json::from_str::<Envelope>(&serde_json::to_string(&invalid).unwrap()).is_err());
    assert!(postcard::from_bytes::<Envelope>(&postcard::to_allocvec(&invalid).unwrap()).is_err());
    for error in [E::InvalidLexical, E::InputTooLarge] {
        assert_eq!(
            serde_json::from_str::<E>(&serde_json::to_string(&error).unwrap()).unwrap(),
            error
        );
        assert_eq!(
            postcard::from_bytes::<E>(&postcard::to_allocvec(&error).unwrap()).unwrap(),
            error
        );
    }
}
