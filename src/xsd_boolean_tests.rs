use crate::{XSD_BOOLEAN_MAX_BYTES, XsdBooleanError, XsdBooleanValue};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};

fn hash(value: &XsdBooleanValue) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

/// Requirement RDF11-XSD-boolean: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-boolean: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD boolean lexical/value mapping: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#boolean>.
#[test]
fn boolean_lexical_alternatives_have_two_values_and_preserve_spelling() {
    let truth = XsdBooleanValue::parse_lexical("true").unwrap();
    let falsity = XsdBooleanValue::parse_lexical("false").unwrap();
    assert!(truth.value());
    assert!(!falsity.value());
    assert_ne!(truth, falsity);
    // bounded: the two boolean values and four lexical alternatives.
    let mut values = HashSet::new();
    for (lexical, expected) in [("true", true), ("1", true), ("false", false), ("0", false)] {
        let value = XsdBooleanValue::parse_lexical(lexical).unwrap();
        assert_eq!(value.value(), expected);
        assert_eq!(value.lexical(), lexical);
        let representative = if expected { &truth } else { &falsity };
        assert_eq!(&value, representative);
        assert_eq!(hash(&value), hash(representative));
        assert_eq!(value.clone().lexical(), lexical);
        values.insert(value);
    }
    assert_eq!(values.len(), 2);
}

/// Requirement RDF11-XSD-boolean: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-boolean: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Schema preprocessing is not the raw RDF lexical mapping: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#rf-whiteSpace>.
#[test]
fn boolean_rejects_xml_whitespace_around_complete_tokens() {
    for before in ["", " ", "\t", "\r", "\n", " \t\r\n "] {
        for after in ["", " ", "\t", "\r", "\n", " \t\r\n "] {
            for token in ["true", "false", "1", "0"] {
                let lexical = format!("{before}{token}{after}");
                if before.is_empty() && after.is_empty() {
                    continue;
                }
                assert_eq!(
                    XsdBooleanValue::parse_lexical(&lexical),
                    Err(XsdBooleanError::InvalidLexical),
                    "{lexical:?}"
                );
                let json = serde_json::to_string(&lexical).unwrap();
                assert!(serde_json::from_str::<XsdBooleanValue>(&json).is_err());
                let bytes = postcard::to_allocvec(&lexical).unwrap();
                assert!(postcard::from_bytes::<XsdBooleanValue>(&bytes).is_err());
            }
        }
    }
}

/// Requirement RDF11-XSD-boolean: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-boolean: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Exact case-sensitive grammar: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#boolean>.
#[test]
fn boolean_rejects_case_numeric_aliases_and_interior_whitespace() {
    for lexical in [
        "",
        " \t\r\n",
        "TRUE",
        "False",
        "True",
        "+1",
        "-0",
        "01",
        "00",
        "1.0",
        "0.0",
        "2",
        "yes",
        "null",
        "truefalse",
        "1 0",
        "tr ue",
        "true\0",
    ] {
        assert_eq!(
            XsdBooleanValue::parse_lexical(lexical),
            Err(XsdBooleanError::InvalidLexical),
            "{lexical:?}"
        );
    }
    for space in [' ', '\t', '\n', '\r'] {
        for lexical in [format!("tr{space}ue"), format!("fal{space}se")] {
            assert_eq!(
                XsdBooleanValue::parse_lexical(&lexical),
                Err(XsdBooleanError::InvalidLexical)
            );
        }
    }
}

/// Requirement RDF11-XSD-boolean: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-boolean: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Whitespace is XML's four code points: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#rf-whiteSpace>.
#[test]
fn boolean_does_not_trim_unicode_whitespace_or_format_characters() {
    for codepoint in [
        '\u{b}', '\u{c}', '\u{85}', '\u{a0}', '\u{1680}', '\u{2000}', '\u{2001}', '\u{2002}',
        '\u{2003}', '\u{2004}', '\u{2005}', '\u{2006}', '\u{2007}', '\u{2008}', '\u{2009}',
        '\u{200a}', '\u{2028}', '\u{2029}', '\u{202f}', '\u{205f}', '\u{3000}', '\u{200b}',
        '\u{feff}',
    ] {
        for lexical in [format!("{codepoint}true"), format!("0{codepoint}")] {
            assert_eq!(
                XsdBooleanValue::parse_lexical(&lexical),
                Err(XsdBooleanError::InvalidLexical),
                "{lexical:?}"
            );
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct Envelope {
    value: XsdBooleanValue,
}

/// Requirement RDF11-XSD-boolean: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-boolean: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Transport retains lexical input independently of <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#boolean> value identity.
#[test]
fn boolean_checked_text_and_binary_roundtrips_retain_original_lexical() {
    for lexical in ["true", "false", "1", "0"] {
        let envelope = Envelope {
            value: XsdBooleanValue::parse_lexical(lexical).unwrap(),
        };
        let json = serde_json::to_string(&envelope).unwrap();
        let text: Envelope = serde_json::from_str(&json).unwrap();
        let bytes = postcard::to_allocvec(&envelope).unwrap();
        let binary: Envelope = postcard::from_bytes(&bytes).unwrap();
        for result in [text, binary] {
            assert_eq!(result.value, envelope.value);
            assert_eq!(result.value.lexical(), lexical);
        }
        assert_eq!(
            serde_json::to_string(&envelope.value).unwrap(),
            serde_json::to_string(lexical).unwrap()
        );
    }
}

/// Requirement RDF11-XSD-boolean: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-boolean: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Decoding reapplies the <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#boolean> lexical grammar.
#[test]
fn boolean_deserialization_cannot_supply_invalid_or_unchecked_values() {
    for lexical in ["TRUE", "yes", "1.0", "tr ue", "\u{a0}1", ""] {
        let json = serde_json::to_string(lexical).unwrap();
        assert!(serde_json::from_str::<XsdBooleanValue>(&json).is_err());
        let bytes = postcard::to_allocvec(lexical).unwrap();
        assert!(postcard::from_bytes::<XsdBooleanValue>(&bytes).is_err());
    }
    for json in [
        "true",
        "false",
        "1",
        "0",
        "null",
        r#"{"lexical":"true","value":false}"#,
    ] {
        assert!(serde_json::from_str::<XsdBooleanValue>(json).is_err());
    }
    assert_eq!(
        serde_json::from_str::<XsdBooleanValue>(r#""\u0031""#)
            .unwrap()
            .lexical(),
        "1"
    );
}

/// Requirement RDF11-XSD-boolean: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-boolean: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Resource refusal is separate from <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#boolean> lexical invalidity.
#[test]
fn boolean_byte_budget_precedes_grammar_and_applies_to_checked_transport() {
    let at_limit = format!("{}1", " ".repeat(XSD_BOOLEAN_MAX_BYTES - 1));
    assert_eq!(
        XsdBooleanValue::parse_lexical(&at_limit),
        Err(XsdBooleanError::InvalidLexical)
    );
    let invalid_at_limit = "x".repeat(XSD_BOOLEAN_MAX_BYTES);
    assert_eq!(
        XsdBooleanValue::parse_lexical(&invalid_at_limit),
        Err(XsdBooleanError::InvalidLexical)
    );
    let too_large = format!(" {at_limit}");
    assert_eq!(
        XsdBooleanValue::parse_lexical(&too_large),
        Err(XsdBooleanError::InputTooLarge)
    );
    let json = serde_json::to_string(&too_large).unwrap();
    assert!(
        serde_json::from_str::<XsdBooleanValue>(&json)
            .unwrap_err()
            .to_string()
            .contains("byte limit")
    );
    let bytes = postcard::to_allocvec(&too_large).unwrap();
    assert!(postcard::from_bytes::<XsdBooleanValue>(&bytes).is_err());
    let multibyte = format!("{}é", " ".repeat(XSD_BOOLEAN_MAX_BYTES - 1));
    assert_eq!(
        XsdBooleanValue::parse_lexical(&multibyte),
        Err(XsdBooleanError::InputTooLarge)
    );
}
