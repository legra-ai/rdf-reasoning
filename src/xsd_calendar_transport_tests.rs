//! Checked wire boundaries and value identity are independent of source spelling.
use crate::{
    XSD_CALENDAR_MAX_BYTES, XsdCalendarDatatype as D, XsdCalendarError as E, XsdCalendarValue,
};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

#[derive(serde::Serialize)]
struct Wire<'a> {
    datatype: D,
    lexical: &'a str,
}
fn hash(value: &XsdCalendarValue) -> u64 {
    let mut state = DefaultHasher::new();
    value.hash(&mut state);
    state.finish()
}

/// Requirement RDF11-XSD-dateTime: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-dateTime: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Requirement RDF11-XSD-dateTimeStamp: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-dateTimeStamp: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Requirement RDF11-XSD-date: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-date: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Requirement RDF11-XSD-time: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-time: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
#[test]
fn calendar_postcard_and_json_revalidate_all_selectors() {
    for (datatype, good, bad) in [
        (D::DateTime, "0000-02-29T00:00:00Z", "0001-02-29T00:00:00Z"),
        (
            D::DateTimeStamp,
            "2000-01-01T00:00:00Z",
            "2000-01-01T00:00:00",
        ),
        (D::Date, "2000-02-29", "1900-02-29"),
        (D::Time, "24:00:00.000-14:00", "24:00:00.001-14:00"),
    ] {
        let value = datatype.parse_lexical(good).unwrap();
        let json = serde_json::to_string(&value).unwrap();
        let decoded: XsdCalendarValue = serde_json::from_str(&json).unwrap();
        assert_eq!(value, decoded);
        assert_eq!(decoded.lexical(), good);
        assert_eq!(decoded.datatype(), datatype);
        let wire = Wire {
            datatype,
            lexical: bad,
        };
        assert!(
            postcard::from_bytes::<XsdCalendarValue>(&postcard::to_allocvec(&wire).unwrap())
                .is_err()
        );
        assert!(
            serde_json::from_str::<XsdCalendarValue>(&serde_json::to_string(&wire).unwrap())
                .is_err()
        );
        for padding in [" ", "\t", "\r", "\n", "\u{a0}"] {
            for wrapped in [format!("{padding}{good}"), format!("{good}{padding}")] {
                assert_eq!(datatype.parse_lexical(&wrapped), Err(E::InvalidLexical));
            }
        }
    }
    assert!(serde_json::from_str::<XsdCalendarValue>(r#"{"datatype":"date-time","lexical":"2000-01-01T00:00:00","lexical":"2000-01-02T00:00:00"}"#).is_err());
    assert!(
        serde_json::from_str::<XsdCalendarValue>(r#"{"datatype":"duration","lexical":"P1D"}"#)
            .is_err()
    );
}

/// Requirement RDF11-XSD-dateTime: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-dateTime: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Requirement RDF11-XSD-dateTimeStamp: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-dateTimeStamp: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Requirement RDF11-XSD-date: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-date: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Requirement RDF11-XSD-time: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-time: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
#[test]
fn calendar_cap_boundary_checked_on_both_wire_formats() {
    // bounded: exactly one public-cap-sized scalar lexical input per wire format.
    let exact = format!("00:00:00.{}", "0".repeat(XSD_CALENDAR_MAX_BYTES - 9));
    assert_eq!(exact.len(), XSD_CALENDAR_MAX_BYTES);
    assert_eq!(
        D::Time.parse_lexical(&exact).unwrap(),
        D::Time.parse_lexical("00:00:00").unwrap()
    );
    let oversized = format!("{exact}0");
    assert_eq!(D::Time.parse_lexical(&oversized), Err(E::InputTooLarge));
    let wire = Wire {
        datatype: D::Time,
        lexical: &oversized,
    };
    assert!(
        postcard::from_bytes::<XsdCalendarValue>(&postcard::to_allocvec(&wire).unwrap()).is_err()
    );
    assert!(
        serde_json::from_str::<XsdCalendarValue>(&serde_json::to_string(&wire).unwrap()).is_err()
    );
    let error = E::InputTooLarge;
    assert_eq!(
        postcard::from_bytes::<E>(&postcard::to_allocvec(&error).unwrap()).unwrap(),
        error
    );
}

/// Requirement RDF11-XSD-dateTime: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-dateTime: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Requirement RDF11-XSD-dateTimeStamp: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-dateTimeStamp: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Requirement RDF11-XSD-date: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-date: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Requirement RDF11-XSD-time: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-time: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
#[test]
fn calendar_unicode_and_malformed_suffixes_are_errors_without_panics() {
    for input in [
        "🦀",
        "2000-01-01🦀",
        "00:00:00🦀",
        "2000-01-01+1:00",
        "2000-01-01+01:0",
        "2000-01-01-01-01",
        "2000-01-01+00:00Z",
        "00:00:00-00:00Z",
        "２０００-01-01",
        "2000-01-01T００:00:00",
        "2000-01-01\0",
        "2000-01-01+00:٠٠",
    ] {
        for datatype in [D::DateTime, D::DateTimeStamp, D::Date, D::Time] {
            assert_eq!(
                datatype.parse_lexical(input),
                Err(E::InvalidLexical),
                "{input:?}/{datatype:?}"
            );
        }
    }
}

/// Requirement RDF11-XSD-dateTime: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-dateTime: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Requirement RDF11-XSD-dateTimeStamp: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-dateTimeStamp: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Requirement RDF11-XSD-date: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-date: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Requirement RDF11-XSD-time: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-time: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
#[test]
fn calendar_hash_matches_normalized_identity_across_subset_and_spellings() {
    let left = D::DateTime
        .parse_lexical("2000-02-29T24:00:00.000Z")
        .unwrap();
    let right = D::DateTimeStamp
        .parse_lexical("2000-03-01T00:00:00-00:00")
        .unwrap();
    assert_eq!(left, right);
    assert_eq!(hash(&left), hash(&right));
    assert_ne!(left.lexical(), right.lexical());
    assert_ne!(
        left,
        D::DateTime
            .parse_lexical("2000-02-29T19:00:00-05:00")
            .unwrap()
    );
    assert_ne!(
        left,
        D::DateTime.parse_lexical("2000-03-01T00:00:00").unwrap()
    );
}
