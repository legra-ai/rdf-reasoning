//! Partial-calendar lexical mapping preserves absent properties.
use crate::{XsdCalendarDatatype as D, XsdCalendarError as E, XsdCalendarValue};

fn parse(datatype: D, lexical: &str) -> XsdCalendarValue {
    datatype.parse_lexical(lexical).unwrap()
}

/// Requirement RDF11-XSD-gYear: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-gYear: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD: https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#gYear
#[test]
fn xsd_g_year_raw_mapping() {
    assert_eq!(parse(D::GYear, "-0000Z"), parse(D::GYear, "0000-00:00"));
    for good in [
        "0000",
        "-0001",
        "10000",
        "-123456789012345678901234567890+14:00",
        "2000-14:00",
    ] {
        parse(D::GYear, good);
    }
    for bad in [
        "200",
        "02000",
        "-02000",
        "+2000",
        "2000-01",
        "2000+14:01",
        "2000z",
        "２０００",
        " 2000",
        "2000\n",
    ] {
        assert_eq!(D::GYear.parse_lexical(bad), Err(E::InvalidLexical), "{bad}");
    }
    assert_ne!(parse(D::GYear, "2000"), parse(D::GYear, "2000Z"));
}

/// Requirement RDF11-XSD-gYearMonth: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-gYearMonth: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD: https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#gYearMonth
#[test]
fn xsd_g_year_month_raw_mapping() {
    assert_eq!(
        parse(D::GYearMonth, "-0000-02Z"),
        parse(D::GYearMonth, "0000-02+00:00")
    );
    for good in [
        "2000-01",
        "-0001-12",
        "10000-02-14:00",
        "123456789012345678901234567890-12+14:00",
    ] {
        parse(D::GYearMonth, good);
    }
    for bad in [
        "2000-00",
        "2000-13",
        "2000-1",
        "2000-01-01",
        "+2000-01",
        "02000-01",
        "2000-01+14:01",
        "2000-01 ",
    ] {
        assert_eq!(
            D::GYearMonth.parse_lexical(bad),
            Err(E::InvalidLexical),
            "{bad}"
        );
    }
    assert_ne!(parse(D::GYearMonth, "2000-01"), parse(D::GYear, "2000"));
}

/// Requirement RDF11-XSD-gMonth: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-gMonth: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD: https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#gMonth
#[test]
fn xsd_g_month_raw_mapping() {
    assert_eq!(parse(D::GMonth, "--02Z"), parse(D::GMonth, "--02-00:00"));
    for good in ["--01", "--12", "--02+14:00", "--02-14:00"] {
        parse(D::GMonth, good);
    }
    for bad in [
        "--00",
        "--13",
        "--1",
        "--01--",
        "--01--Z",
        "01",
        "--01+14:01",
        "--01\t",
    ] {
        assert_eq!(
            D::GMonth.parse_lexical(bad),
            Err(E::InvalidLexical),
            "{bad}"
        );
    }
}

/// Requirement RDF11-XSD-gDay: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-gDay: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD: https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#gDay
#[test]
fn xsd_g_day_raw_mapping() {
    assert_eq!(parse(D::GDay, "---31Z"), parse(D::GDay, "---31+00:00"));
    for good in ["---01", "---31", "---15+14:00", "---15-14:00"] {
        parse(D::GDay, good);
    }
    for bad in [
        "---00",
        "---32",
        "---1",
        "--01",
        "01",
        "---31+14:01",
        "---31\r",
    ] {
        assert_eq!(D::GDay.parse_lexical(bad), Err(E::InvalidLexical), "{bad}");
    }
    assert_ne!(parse(D::GDay, "---01"), parse(D::GMonth, "--01"));
}

/// Requirement RDF11-XSD-gMonthDay: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-gMonthDay: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD: https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#gMonthDay
#[test]
fn xsd_g_month_day_raw_mapping_without_invented_year() {
    assert_eq!(
        parse(D::GMonthDay, "--02-29Z"),
        parse(D::GMonthDay, "--02-29-00:00")
    );
    assert_ne!(
        parse(D::GMonthDay, "--02-29Z"),
        parse(D::GMonthDay, "--03-01Z")
    );
    assert_ne!(
        parse(D::GMonthDay, "--02-29Z"),
        parse(D::Date, "0000-02-29Z")
    );
    for good in [
        "--01-31",
        "--02-29",
        "--04-30",
        "--12-31+14:00",
        "--02-29-14:00",
    ] {
        parse(D::GMonthDay, good);
    }
    for bad in [
        "--02-30",
        "--04-31",
        "--00-01",
        "--13-01",
        "--01-00",
        "--01-32",
        "--1-01",
        "--01-1",
        "--02-29+14:01",
        "--02-29\n",
    ] {
        assert_eq!(
            D::GMonthDay.parse_lexical(bad),
            Err(E::InvalidLexical),
            "{bad}"
        );
    }
}
