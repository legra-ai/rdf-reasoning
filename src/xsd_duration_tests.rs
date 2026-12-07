use crate::{
    ExactNumber, XSD_DURATION_MAX_BYTES, XSD_DURATION_MAX_DIGITS, XsdDurationDatatype as D,
    XsdDurationError as E, XsdDurationValue,
};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// Requirement RDF11-XSD-duration: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-duration: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#duration
#[test]
fn duration_maps_months_and_exact_seconds() {
    let value = D::Duration.parse_lexical("P1Y2M3DT4H5M6.007S").unwrap();
    assert_eq!(value.months().to_string(), "14");
    assert_eq!(
        value.seconds(),
        &ExactNumber::try_from_decimal("273906007", -3).unwrap()
    );
    assert_eq!(value.lexical(), "P1Y2M3DT4H5M6.007S");
}

/// Requirement RDF11-XSD-yearMonthDuration: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-yearMonthDuration: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#yearMonthDuration
#[test]
fn year_month_duration_uses_common_duration_identity() {
    assert_eq!(
        D::YearMonthDuration.parse_lexical("P1Y").unwrap(),
        D::Duration.parse_lexical("P12M").unwrap()
    );
    assert!(D::YearMonthDuration.parse_lexical("P0DT0S").is_err());
}

/// Requirement RDF11-XSD-dayTimeDuration: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-dayTimeDuration: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#dayTimeDuration
#[test]
fn day_time_duration_follows_defining_fractional_productions() {
    assert_eq!(
        D::DayTimeDuration.parse_lexical("PT.5S").unwrap(),
        D::Duration.parse_lexical("PT0.50S").unwrap()
    );
    assert_eq!(
        D::DayTimeDuration.parse_lexical("PT1.S").unwrap(),
        D::Duration.parse_lexical("PT1S").unwrap()
    );
    assert!(D::DayTimeDuration.parse_lexical("P0Y").is_err());
}

/// Requirement RDF11-XSD-duration: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-duration: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
#[test]
fn checked_transport_retains_selector_and_lexical() {
    let value = D::Duration.parse_lexical("-P000Y01MT.50S").unwrap();
    let text = serde_json::to_string(&value).unwrap();
    assert_eq!(
        serde_json::from_str::<XsdDurationValue>(&text).unwrap(),
        value
    );
    let bytes = postcard::to_allocvec(&value).unwrap();
    let decoded: XsdDurationValue = postcard::from_bytes(&bytes).unwrap();
    assert_eq!(decoded.datatype(), D::Duration);
    assert_eq!(decoded.lexical(), value.lexical());
}

#[test]
fn raw_grammar_rejects_malformed_order_signs_and_whitespace() {
    for raw in [
        "",
        "P",
        "PT",
        "P1YT",
        "+P1Y",
        "p1Y",
        "P-1Y",
        "P1M1Y",
        "PT1S1M",
        "P1Y1Y",
        "PT.S",
        "PT1..0S",
        "P.5D",
        "P1W",
        "P1DT1DT1S",
        "PT1ST1S",
        " PT1S",
        "PT1S\n",
        "PT١S",
        "PT1e2S",
    ] {
        assert!(D::Duration.parse_lexical(raw).is_err(), "{raw:?}");
    }
}

#[test]
fn values_preserve_sign_fraction_and_cross_selector_hash_identity() {
    let left = D::Duration.parse_lexical("P1DT60S").unwrap();
    let right = D::DayTimeDuration.parse_lexical("PT1441M").unwrap();
    let hash = |v: &XsdDurationValue| {
        let mut h = DefaultHasher::new();
        v.hash(&mut h);
        h.finish()
    };
    assert_eq!(left, right);
    assert_eq!(hash(&left), hash(&right));
    assert_eq!(
        D::Duration.parse_lexical("-P0Y").unwrap(),
        D::DayTimeDuration.parse_lexical("PT0S").unwrap()
    );
    assert_ne!(
        D::Duration.parse_lexical("P1M").unwrap(),
        D::Duration.parse_lexical("P30D").unwrap()
    );
    assert_eq!(
        D::Duration.parse_lexical("-P1Y1DT.01S").unwrap().seconds(),
        &ExactNumber::try_from_decimal("-8640001", -2).unwrap()
    );
}

/// Requirement RDF11-XSD-duration: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-duration: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
#[test]
fn resource_refusals_are_distinct_from_invalid_syntax() {
    assert_eq!(
        D::Duration.parse_lexical(&"x".repeat(XSD_DURATION_MAX_BYTES + 1)),
        Err(E::InputTooLarge)
    );
    let allowed = format!("P{}Y", "9".repeat(XSD_DURATION_MAX_DIGITS));
    assert!(D::Duration.parse_lexical(&allowed).is_ok());
    assert_eq!(
        D::Duration.parse_lexical(&format!("P{}Y", "9".repeat(XSD_DURATION_MAX_DIGITS + 1))),
        Err(E::NumericLimit)
    );
    assert_eq!(D::Duration.parse_lexical("PT.S"), Err(E::InvalidLexical));
}

/// Requirement RDF11-XSD-duration: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-duration: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
#[test]
fn checked_nested_transport_rejects_unknown_selectors_and_invalid_lexical_forms() {
    #[derive(serde::Serialize, serde::Deserialize)]
    struct Envelope {
        value: XsdDurationValue,
    }
    #[derive(serde::Serialize)]
    struct Raw<'a> {
        datatype: &'a str,
        lexical: &'a str,
    }
    for (datatype, lexical) in [
        (D::YearMonthDuration.iri(), "P0D"),
        ("duration", "P1Y"),
        (D::Duration.iri(), " P1Y"),
    ] {
        let raw = Raw { datatype, lexical };
        assert!(
            serde_json::from_str::<XsdDurationValue>(&serde_json::to_string(&raw).unwrap())
                .is_err()
        );
        assert!(
            postcard::from_bytes::<XsdDurationValue>(&postcard::to_allocvec(&raw).unwrap())
                .is_err()
        );
    }
    for kind in D::ALL {
        let parsed = kind
            .parse_lexical(match kind {
                D::YearMonthDuration => "P1Y",
                _ => "PT.5S",
            })
            .unwrap();
        let envelope = Envelope { value: parsed };
        let json: Envelope =
            serde_json::from_str(&serde_json::to_string(&envelope).unwrap()).unwrap();
        let binary: Envelope =
            postcard::from_bytes(&postcard::to_allocvec(&envelope).unwrap()).unwrap();
        assert_eq!(json.value.datatype(), kind);
        assert_eq!(binary.value.lexical(), envelope.value.lexical());
        assert_eq!(
            serde_json::from_str::<D>(&serde_json::to_string(&kind).unwrap()).unwrap(),
            kind
        );
        assert_eq!(
            postcard::from_bytes::<D>(&postcard::to_allocvec(&kind).unwrap()).unwrap(),
            kind
        );
    }
}

/// Requirement RDF11-XSD-duration: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-duration: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
#[test]
fn checked_transport_refuses_cached_values_and_unknown_fields() {
    for field in ["months", "seconds", "unknown"] {
        let raw = format!(
            r#"{{"datatype":"{}","lexical":"P1Y","{field}":"injected"}}"#,
            D::Duration.iri()
        );
        assert!(
            serde_json::from_str::<XsdDurationValue>(&raw).is_err(),
            "{field}"
        );
    }
}
