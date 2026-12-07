//! Executable lexical-to-value requirements for the four calendar selectors.
use crate::{
    XSD_CALENDAR_MAX_BYTES, XsdCalendarDatatype as D, XsdCalendarError as E, XsdCalendarValue,
};

fn parse(datatype: D, lexical: &str) -> XsdCalendarValue {
    datatype.parse_lexical(lexical).unwrap()
}

/// Requirement RDF11-XSD-dateTime: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-dateTime: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD: https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#dateTime
#[test]
fn xsd_datetime_raw_mapping() {
    for (left, right) in [
        ("2000-02-29T24:00:00.000Z", "2000-03-01T00:00:00+00:00"),
        ("-0001-12-31T24:00:00", "0000-01-01T00:00:00"),
        ("9999-12-31T24:00:00Z", "10000-01-01T00:00:00-00:00"),
        ("-0000-02-29T00:00:00", "0000-02-29T00:00:00.0"),
        (
            "2000-01-01T00:00:01.0000000000000000001Z",
            "2000-01-01T00:00:01.00000000000000000010Z",
        ),
    ] {
        assert_eq!(parse(D::DateTime, left), parse(D::DateTime, right));
    }
    for bad in [
        " 2000-01-01T00:00:00Z",
        "2000-01-01T00:00:00Z\n",
        "+2000-01-01T00:00:00",
        "02000-01-01T00:00:00",
        "2000-01-01t00:00:00",
        "1900-02-29T00:00:00",
        "-0100-02-29T00:00:00",
        "2000-02-30T00:00:00",
        "2000-01-01T24:00:00.1",
        "2000-01-01T23:59:60",
        "2000-01-01T00:00:00.",
        "2000-01-01T00:00:.5",
        "2000-01-01T00:00:00+14:01",
        "2000-01-01T00:00:00z",
        "2000-01-01T00:00:00+00:60",
    ] {
        assert_eq!(
            D::DateTime.parse_lexical(bad),
            Err(E::InvalidLexical),
            "{bad}"
        );
    }
    for good in [
        "1582-10-10T00:00:00",
        "-0400-02-29T00:00:00-14:00",
        "0000-02-29T23:59:59.999999999999999999999+14:00",
    ] {
        parse(D::DateTime, good);
    }
}

/// Requirement RDF11-XSD-dateTimeStamp: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-dateTimeStamp: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD: https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#dateTimeStamp
#[test]
fn xsd_datetime_stamp_subset_identity() {
    let stamp = parse(D::DateTimeStamp, "2000-02-29T24:00:00-14:00");
    assert_eq!(stamp, parse(D::DateTime, "2000-03-01T00:00:00-14:00"));
    assert_eq!(stamp.datatype(), D::DateTimeStamp);
    assert_eq!(
        D::DateTimeStamp.parse_lexical("2000-01-01T00:00:00"),
        Err(E::InvalidLexical)
    );
    assert_eq!(
        D::DateTimeStamp.parse_lexical("2000-01-01T00:00:00+15:00"),
        Err(E::InvalidLexical)
    );
}

/// Requirement RDF11-XSD-date: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-date: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD: https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#date
#[test]
fn xsd_date_mapping() {
    assert_eq!(
        parse(D::Date, "-0000-02-29Z"),
        parse(D::Date, "0000-02-29-00:00")
    );
    // Equal instants retain different local date/offset identities.
    assert_ne!(
        parse(D::Date, "2000-01-01+13:00"),
        parse(D::Date, "1999-12-31-11:00")
    );
    for good in [
        "1582-10-10",
        "-0400-02-29",
        "123456789012345678901234567890-12-31+14:00",
    ] {
        parse(D::Date, good);
    }
    for bad in [
        "2001-02-29",
        "1900-02-29",
        "2000-04-31",
        "2000-00-01",
        "2000-01-00",
        "2000-01-01T00:00:00",
        "2000-1-01",
        "2000-01-01+14:01",
        "2000-01-01 ",
    ] {
        assert_eq!(D::Date.parse_lexical(bad), Err(E::InvalidLexical));
    }
    assert_ne!(
        parse(D::Date, "2000-01-01Z"),
        parse(D::DateTime, "2000-01-01T00:00:00Z")
    );
}

/// Requirement RDF11-XSD-time: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-time: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD: https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#time
#[test]
fn xsd_time_mapping() {
    assert_eq!(
        parse(D::Time, "24:00:00.000Z"),
        parse(D::Time, "00:00:00+00:00")
    );
    let left = parse(D::Time, "05:00:00-03:00");
    let right = parse(D::Time, "10:00:00+02:00");
    // Same instant does not identify different local properties.
    assert_ne!(left, right);
    assert_ne!(
        parse(D::Time, "23:00:00-03:00"),
        parse(D::Time, "02:00:00Z")
    );
    for bad in [
        "24:01:00",
        "24:00:00.01",
        "23:59:60",
        "00:00:00.",
        "0:00:00",
        "00:00:00+14:01",
        "00:00:00 UTC",
        "00:00:00\t",
    ] {
        assert_eq!(D::Time.parse_lexical(bad), Err(E::InvalidLexical));
    }
}

#[test]
fn calendar_identity_and_exact_fraction() {
    let left = parse(D::DateTime, "2000-01-01T00:00:01.0000000000000000001Z");
    let right = parse(
        D::DateTime,
        "1999-12-31T19:00:01.00000000000000000010-05:00",
    );
    // Same instant does not identify different local properties.
    assert_ne!(left, right);
    assert_ne!(left, parse(D::DateTime, "2000-01-01T00:00:01Z"));
    let unknown = parse(D::DateTime, "2000-01-01T00:00:01.0000000000000000001");
    assert_ne!(left, unknown);
    assert_ne!(
        parse(D::Date, "0000-01-01+14:00"),
        parse(D::Date, "-0001-12-31-10:00")
    );
}

#[test]
fn calendar_checked_transport_and_resources() {
    #[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize)]
    struct Nested {
        value: XsdCalendarValue,
    }
    let lexical = "2000-01-01T24:00:00.000-00:00";
    let nested = Nested {
        value: parse(D::DateTimeStamp, lexical),
    };
    let json = serde_json::to_string(&nested).unwrap();
    let decoded: Nested = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, nested);
    assert_eq!(decoded.value.lexical(), lexical);
    assert_eq!(decoded.value.datatype(), D::DateTimeStamp);
    let bytes = postcard::to_allocvec(&nested).unwrap();
    assert_eq!(postcard::from_bytes::<Nested>(&bytes).unwrap(), nested);
    for bad in [
        r#"{"datatype":"date-time-stamp","lexical":"2000-01-01T00:00:00"}"#,
        r#"{"datatype":"date","lexical":"2001-02-29"}"#,
        r#"{"datatype":"time","lexical":"00:00:00","cached":0}"#,
    ] {
        assert!(serde_json::from_str::<XsdCalendarValue>(bad).is_err());
    }
    let huge = format!("{}-01-01", "1".repeat(XSD_CALENDAR_MAX_BYTES));
    assert_eq!(D::Date.parse_lexical(&huge), Err(E::InputTooLarge));
}

/// Requirement RDF11-XSD-dateTime: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-dateTime: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Requirement RDF11-XSD-dateTimeStamp: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-dateTimeStamp: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD: https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#dateTime
#[test]
fn calendar_rollover_astronomical_year_and_timezone_boundaries() {
    for (left, right) in [
        ("0000-12-31T24:00:00+14:00", "0001-01-01T00:00:00+14:00"),
        ("-0100-02-28T24:00:00-14:00", "-0100-03-01T00:00:00-14:00"),
        ("-0400-02-28T24:00:00Z", "-0400-02-29T00:00:00Z"),
        ("-0400-02-29T24:00:00Z", "-0400-03-01T00:00:00Z"),
        ("0000-02-28T24:00:00Z", "0000-02-29T00:00:00Z"),
        (
            "999999999999999999999999999999-12-31T24:00:00Z",
            "1000000000000000000000000000000-01-01T00:00:00Z",
        ),
    ] {
        assert_eq!(parse(D::DateTime, left), parse(D::DateTimeStamp, right));
    }
    for offset in [
        "+14:00", "-14:00", "+13:59", "-13:59", "Z", "+00:00", "-00:00",
    ] {
        parse(D::DateTimeStamp, &format!("2000-01-01T00:00:00{offset}"));
    }
    for offset in [
        "+14:01",
        "-14:01",
        "+15:00",
        "-15:00",
        "+00:60",
        "-00:60",
        "+1:00",
        "+01:0",
        "+00:00:00",
    ] {
        assert_eq!(
            D::DateTimeStamp.parse_lexical(&format!("2000-01-01T00:00:00{offset}")),
            Err(E::InvalidLexical)
        );
    }
}
