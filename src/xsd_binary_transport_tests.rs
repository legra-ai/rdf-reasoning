use crate::{
    XSD_BINARY_MAX_BYTES, XsdBase64BinaryValue as Base64, XsdBinaryError as E,
    XsdHexBinaryValue as Hex,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Envelope {
    hex: Hex,
    base64: Base64,
}

/// Requirement RDF11-XSD-hexBinary: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-hexBinary: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Exact XSD mapping: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#hexBinary>.
/// Requirement RDF11-XSD-base64Binary: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-base64Binary: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Exact XSD mapping: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#base64Binary>.
#[test]
fn binary_values_keep_primitive_domains_separate_and_transport_exact_lexical_forms() {
    for (hex, base64) in [("", ""), ("66", "Z g = ="), ("0fb7", "D7c=")] {
        let input = Envelope {
            hex: Hex::parse_lexical(hex).unwrap(),
            base64: Base64::parse_lexical(base64).unwrap(),
        };
        let json = serde_json::to_string(&input).unwrap();
        let bytes = postcard::to_allocvec(&input).unwrap();
        let from_text: Envelope = serde_json::from_str(&json).unwrap();
        let from_binary: Envelope = postcard::from_bytes(&bytes).unwrap();
        for result in [from_text, from_binary] {
            assert_eq!(result.hex, input.hex);
            assert_eq!(result.base64, input.base64);
            assert_eq!(result.hex.lexical(), hex);
            assert_eq!(result.base64.lexical(), base64);
        }
        assert_eq!(
            serde_json::to_string(&input.hex).unwrap(),
            serde_json::to_string(hex).unwrap()
        );
        assert_eq!(
            serde_json::to_string(&input.base64).unwrap(),
            serde_json::to_string(base64).unwrap()
        );
    }
    // Shared octet access does not add a cross-primitive semantic equality API.
    assert_eq!(
        Hex::parse_lexical("66").unwrap().value(),
        Base64::parse_lexical("Zg==").unwrap().value()
    );
}

/// Requirement RDF11-XSD-hexBinary: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-hexBinary: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Exact XSD mapping: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#hexBinary>.
/// Requirement RDF11-XSD-base64Binary: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-base64Binary: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Exact XSD mapping: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#base64Binary>.
#[test]
fn binary_text_and_binary_decoders_reject_invalid_lexical_or_cached_value_payloads() {
    for lexical in ["0", "0x00", " 00", "00 ", "00\t", "GG"] {
        assert!(serde_json::from_str::<Hex>(&serde_json::to_string(lexical).unwrap()).is_err());
        assert!(postcard::from_bytes::<Hex>(&postcard::to_allocvec(lexical).unwrap()).is_err());
    }
    for lexical in [
        "Zg", "Zg== ", " Zg==", "Zg\n==", "Zg=  =", "Zh==", "Zm9=", "-w==",
    ] {
        assert!(serde_json::from_str::<Base64>(&serde_json::to_string(lexical).unwrap()).is_err());
        assert!(postcard::from_bytes::<Base64>(&postcard::to_allocvec(lexical).unwrap()).is_err());
    }
    for json in [
        "true",
        "1",
        "null",
        "[0]",
        r#"{"lexical":"AA==","value":[255]}"#,
    ] {
        assert!(serde_json::from_str::<Hex>(json).is_err());
        assert!(serde_json::from_str::<Base64>(json).is_err());
    }
}

/// Requirement RDF11-XSD-hexBinary: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-hexBinary: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Exact XSD mapping: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#hexBinary>.
/// Requirement RDF11-XSD-base64Binary: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-base64Binary: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Exact XSD mapping: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#base64Binary>.
#[test]
fn binary_budget_uses_original_utf8_bytes_before_grammar_and_during_decode() {
    let hex = "A".repeat(XSD_BINARY_MAX_BYTES);
    assert_eq!(
        Hex::parse_lexical(&hex).unwrap().value().len(),
        XSD_BINARY_MAX_BYTES / 2
    );
    let base64 = "A".repeat(XSD_BINARY_MAX_BYTES);
    assert_eq!(
        Base64::parse_lexical(&base64).unwrap().value().len(),
        XSD_BINARY_MAX_BYTES / 4 * 3
    );
    let oversized = format!("{hex}A");
    assert_eq!(Hex::parse_lexical(&oversized), Err(E::InputTooLarge));
    assert_eq!(Base64::parse_lexical(&oversized), Err(E::InputTooLarge));
    let invalid = "!".repeat(XSD_BINARY_MAX_BYTES);
    assert_eq!(Hex::parse_lexical(&invalid), Err(E::InvalidLexical));
    assert_eq!(Base64::parse_lexical(&invalid), Err(E::InvalidLexical));
    let invalid_oversized = format!("{invalid}!");
    assert_eq!(
        Hex::parse_lexical(&invalid_oversized),
        Err(E::InputTooLarge)
    );
    assert_eq!(
        Base64::parse_lexical(&invalid_oversized),
        Err(E::InputTooLarge)
    );
    let multibyte = "é".repeat(XSD_BINARY_MAX_BYTES / 2 + 1);
    assert_eq!(Hex::parse_lexical(&multibyte), Err(E::InputTooLarge));
    assert_eq!(Base64::parse_lexical(&multibyte), Err(E::InputTooLarge));
    let text = serde_json::to_string(&oversized).unwrap();
    assert!(
        serde_json::from_str::<Hex>(&text)
            .unwrap_err()
            .to_string()
            .contains("byte limit")
    );
    assert!(
        serde_json::from_str::<Base64>(&text)
            .unwrap_err()
            .to_string()
            .contains("byte limit")
    );
    let bytes = postcard::to_allocvec(&oversized).unwrap();
    assert!(postcard::from_bytes::<Hex>(&bytes).is_err());
    assert!(postcard::from_bytes::<Base64>(&bytes).is_err());
}
