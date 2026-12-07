use crate::{XSD_STRING_MAX_BYTES, XsdStringDatatype as D, XsdStringError as E, XsdStringValue};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Envelope {
    datatype: D,
    value: XsdStringValue,
}

/// Requirement RDF11-XSD-string: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-string: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#string>.
/// Requirement RDF11-XSD-normalizedString: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-normalizedString: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#normalizedString>.
/// Requirement RDF11-XSD-token: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-token: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#token>.
/// Requirement RDF11-XSD-language: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-language: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#language>.
/// Requirement RDF11-XSD-Name: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-Name: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#Name>.
/// Requirement RDF11-XSD-NCName: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-NCName: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#NCName>.
/// Requirement RDF11-XSD-NMTOKEN: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-NMTOKEN: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#NMTOKEN>.
#[test]
fn string_selectors_use_checked_full_iris_in_text_and_binary() {
    for datatype in D::ALL {
        let iri = datatype.iri();
        assert!(iri.starts_with("http://www.w3.org/2001/XMLSchema#"));
        assert_eq!(
            serde_json::to_string(&datatype).unwrap(),
            serde_json::to_string(iri).unwrap()
        );
        assert_eq!(
            postcard::to_allocvec(&datatype).unwrap(),
            postcard::to_allocvec(iri).unwrap()
        );
        assert_eq!(
            serde_json::from_str::<D>(&serde_json::to_string(iri).unwrap()).unwrap(),
            datatype
        );
        assert_eq!(
            postcard::from_bytes::<D>(&postcard::to_allocvec(iri).unwrap()).unwrap(),
            datatype
        );
    }
    for invalid in [
        "string",
        "token",
        "http://www.w3.org/2001/XMLSchema#STRING",
        "http://www.w3.org/2001/XMLSchema#QName",
        "http://example.org/string",
    ] {
        assert!(serde_json::from_str::<D>(&serde_json::to_string(invalid).unwrap()).is_err());
        assert!(postcard::from_bytes::<D>(&postcard::to_allocvec(invalid).unwrap()).is_err());
    }
}

/// Requirement RDF11-XSD-string: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-string: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#string>.
/// Requirement RDF11-XSD-normalizedString: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-normalizedString: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#normalizedString>.
/// Requirement RDF11-XSD-token: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-token: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#token>.
/// Requirement RDF11-XSD-language: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-language: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#language>.
/// Requirement RDF11-XSD-Name: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-Name: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#Name>.
/// Requirement RDF11-XSD-NCName: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-NCName: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#NCName>.
/// Requirement RDF11-XSD-NMTOKEN: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-NMTOKEN: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#NMTOKEN>.
#[test]
fn common_string_transport_checks_domain_without_claiming_a_narrow_selector() {
    for datatype in D::ALL {
        let input = Envelope {
            datatype,
            value: datatype.parse_lexical("abc").unwrap(),
        };
        let text = serde_json::to_string(&input).unwrap();
        let binary = postcard::to_allocvec(&input).unwrap();
        let decoded_text: Envelope = serde_json::from_str(&text).unwrap();
        let decoded_binary: Envelope = postcard::from_bytes(&binary).unwrap();
        for decoded in [decoded_text, decoded_binary] {
            assert_eq!(decoded.datatype, datatype);
            assert_eq!(decoded.value, input.value);
            assert!(decoded.value.is_member_of(decoded.datatype));
        }
    }
    // A common value carries no narrower selector; consumers check pairing.
    let broad: Envelope = serde_json::from_str(
        r#"{"datatype":"http://www.w3.org/2001/XMLSchema#NCName","value":"a:b"}"#,
    )
    .unwrap();
    assert_eq!(broad.value.value(), "a:b");
    assert!(!broad.value.is_member_of(broad.datatype));
    for lexical in ["", " \t\r\n", "é", "\u{1}", "a\u{85}b"] {
        let value = XsdStringValue::parse_lexical(lexical).unwrap();
        assert_eq!(
            serde_json::to_string(&value).unwrap(),
            serde_json::to_string(lexical).unwrap()
        );
        assert_eq!(
            postcard::to_allocvec(&value).unwrap(),
            postcard::to_allocvec(lexical).unwrap()
        );
        let round: XsdStringValue =
            postcard::from_bytes(&postcard::to_allocvec(&value).unwrap()).unwrap();
        assert_eq!(round.lexical(), lexical);
    }
    for lexical in ["\0", "\u{fffe}", "\u{ffff}"] {
        assert!(
            serde_json::from_str::<XsdStringValue>(&serde_json::to_string(lexical).unwrap())
                .is_err()
        );
        assert!(
            postcard::from_bytes::<XsdStringValue>(&postcard::to_allocvec(lexical).unwrap())
                .is_err()
        );
    }
    assert!(serde_json::from_str::<XsdStringValue>(r#""\ud800""#).is_err());
    for text in ["true", "1", "null", r#"{"lexical":"abc"}"#] {
        assert!(serde_json::from_str::<XsdStringValue>(text).is_err());
    }
}

/// Requirement RDF11-XSD-string: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-string: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#string>.
/// Requirement RDF11-XSD-normalizedString: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-normalizedString: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#normalizedString>.
/// Requirement RDF11-XSD-token: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-token: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#token>.
/// Requirement RDF11-XSD-language: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-language: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#language>.
/// Requirement RDF11-XSD-Name: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-Name: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#Name>.
/// Requirement RDF11-XSD-NCName: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-NCName: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#NCName>.
/// Requirement RDF11-XSD-NMTOKEN: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-NMTOKEN: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#NMTOKEN>.
#[test]
fn string_byte_budget_is_original_utf8_and_reapplied_on_decode() {
    let at_limit = "a".repeat(XSD_STRING_MAX_BYTES);
    for datatype in D::ALL {
        if datatype == D::Language {
            assert_eq!(datatype.parse_lexical(&at_limit), Err(E::InvalidLexical));
        } else {
            assert!(datatype.parse_lexical(&at_limit).is_ok());
        }
    }
    let too_large = format!("{at_limit}a");
    for datatype in D::ALL {
        assert_eq!(datatype.parse_lexical(&too_large), Err(E::InputTooLarge));
    }
    let invalid_and_large = format!("{at_limit}\0");
    assert_eq!(
        XsdStringValue::parse_lexical(&invalid_and_large),
        Err(E::InputTooLarge)
    );
    let multibyte = "é".repeat(XSD_STRING_MAX_BYTES / 2);
    assert!(XsdStringValue::parse_lexical(&multibyte).is_ok());
    assert_eq!(
        XsdStringValue::parse_lexical(&format!("{multibyte}é")),
        Err(E::InputTooLarge)
    );
    let text = serde_json::to_string(&too_large).unwrap();
    assert!(
        serde_json::from_str::<XsdStringValue>(&text)
            .unwrap_err()
            .to_string()
            .contains("byte limit")
    );
    let binary = postcard::to_allocvec(&too_large).unwrap();
    assert!(postcard::from_bytes::<XsdStringValue>(&binary).is_err());
}
