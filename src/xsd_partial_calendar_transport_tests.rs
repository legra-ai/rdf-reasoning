//! Checked partial-calendar transport never fills missing properties.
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

/// Requirement RDF11-XSD-gYear: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-gYear: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Requirement RDF11-XSD-gYearMonth: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-gYearMonth: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Requirement RDF11-XSD-gMonth: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-gMonth: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Requirement RDF11-XSD-gDay: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-gDay: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Requirement RDF11-XSD-gMonthDay: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-gMonthDay: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
#[test]
fn partial_calendar_checked_wires_retain_all_five_selectors_and_spellings() {
    #[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize)]
    struct Nested {
        value: XsdCalendarValue,
    }
    for (datatype, lexical, invalid, name) in [
        (D::GYear, "-0000-00:00", "02000", "g-year"),
        (D::GYearMonth, "-0000-02Z", "2000-13", "g-year-month"),
        (D::GMonth, "--02-00:00", "--02--", "g-month"),
        (D::GDay, "---31Z", "---32", "g-day"),
        (D::GMonthDay, "--02-29Z", "--02-30", "g-month-day"),
    ] {
        assert_eq!(
            serde_json::to_string(&datatype).unwrap(),
            format!("\"{name}\"")
        );
        let nested = Nested {
            value: datatype.parse_lexical(lexical).unwrap(),
        };
        let json = serde_json::to_string(&nested).unwrap();
        let decoded: Nested = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, nested);
        assert_eq!(decoded.value.lexical(), lexical);
        assert_eq!(decoded.value.datatype(), datatype);
        let decoded: Nested =
            postcard::from_bytes(&postcard::to_allocvec(&nested).unwrap()).unwrap();
        assert_eq!(decoded, nested);
        assert_eq!(decoded.value.lexical(), lexical);
        assert_eq!(decoded.value.datatype(), datatype);
        let wire = Wire {
            datatype,
            lexical: invalid,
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
            for bad in [format!("{padding}{lexical}"), format!("{lexical}{padding}")] {
                assert_eq!(datatype.parse_lexical(&bad), Err(E::InvalidLexical));
            }
        }
    }
}

/// Requirement RDF11-XSD-gYear: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-gYear: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Requirement RDF11-XSD-gYearMonth: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-gYearMonth: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Requirement RDF11-XSD-gMonth: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-gMonth: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Requirement RDF11-XSD-gDay: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-gDay: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Requirement RDF11-XSD-gMonthDay: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-gMonthDay: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
#[test]
fn partial_calendar_hash_masks_do_not_invent_dates_or_timezones() {
    for (datatype, left, right) in [
        (D::GYear, "-0000Z", "0000-00:00"),
        (D::GYearMonth, "-0000-02Z", "0000-02+00:00"),
        (D::GMonth, "--02Z", "--02-00:00"),
        (D::GDay, "---31Z", "---31+00:00"),
        (D::GMonthDay, "--02-29Z", "--02-29-00:00"),
    ] {
        let left = datatype.parse_lexical(left).unwrap();
        let right = datatype.parse_lexical(right).unwrap();
        assert_eq!(left, right);
        assert_eq!(hash(&left), hash(&right));
        let absent = datatype
            .parse_lexical(left.lexical().strip_suffix('Z').unwrap())
            .unwrap();
        assert_ne!(left, absent);
    }
    // bounded: eight primitive calendar masks, independent of caller datasets.
    let values = [
        (D::DateTime, "0000-01-01T00:00:00Z"),
        (D::Date, "0000-01-01Z"),
        (D::Time, "00:00:00Z"),
        (D::GYear, "0000Z"),
        (D::GYearMonth, "0000-01Z"),
        (D::GMonth, "--01Z"),
        (D::GDay, "---01Z"),
        (D::GMonthDay, "--01-01Z"),
    ];
    for (index, (datatype, lexical)) in values.iter().enumerate() {
        for (other, other_lexical) in &values[index + 1..] {
            assert_ne!(
                datatype.parse_lexical(lexical).unwrap(),
                other.parse_lexical(other_lexical).unwrap()
            );
        }
    }
}

/// Requirement RDF11-XSD-gYear: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-gYear: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Requirement RDF11-XSD-gYearMonth: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-gYearMonth: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Requirement RDF11-XSD-gMonth: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-gMonth: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Requirement RDF11-XSD-gDay: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-gDay: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Requirement RDF11-XSD-gMonthDay: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-gMonthDay: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
#[test]
fn partial_calendar_resources_and_unicode_are_checked_on_every_selector() {
    // bounded: one over-cap refusal input, reused for all five selectors.
    let oversized = "0".repeat(XSD_CALENDAR_MAX_BYTES + 1);
    for datatype in [D::GYear, D::GYearMonth, D::GMonth, D::GDay, D::GMonthDay] {
        assert_eq!(datatype.parse_lexical(&oversized), Err(E::InputTooLarge));
        let wire = Wire {
            datatype,
            lexical: &oversized,
        };
        assert!(
            postcard::from_bytes::<XsdCalendarValue>(&postcard::to_allocvec(&wire).unwrap())
                .is_err()
        );
        assert!(
            serde_json::from_str::<XsdCalendarValue>(&serde_json::to_string(&wire).unwrap())
                .is_err()
        );
        for bad in [
            "🦀",
            "2000🦀",
            "--02🦀",
            "---01🦀",
            "--02-29🦀",
            "2000-01+00:٠٠",
            "--02-29\0",
            "--01-01+00:00Z",
        ] {
            assert_eq!(datatype.parse_lexical(bad), Err(E::InvalidLexical));
        }
    }
}
