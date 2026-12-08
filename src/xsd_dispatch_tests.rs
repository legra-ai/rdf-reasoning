//! Exhaustive qualification of the optional checked39-XSD interpretation entry point.
use crate::{
    ExactNumber, OwlNumericValue as N, Rdf12Datatype, XsdCalendarDatatype as C, XsdDatatype as D,
    XsdInterpretation, XsdInterpretationError as E, XsdValue,
};
use serde::Serialize;

enum Expected {
    Numeric(N),
    String(&'static str),
    Boolean(bool),
    Hex,
    Base64,
    Uri(&'static str),
    Calendar(C),
    Duration(&'static str, &'static str, i64),
}
fn cases() -> [(D, &'static str, &'static str, &'static str, Expected); 39] {
    // bounded: exactly39 normative selector qualification fixtures, independent of graph size.
    [
        (
            D::Decimal,
            "decimal",
            "1.5",
            "invalid",
            Expected::Numeric(N::try_from_decimal("15", -1).unwrap()),
        ),
        (
            D::Integer,
            "integer",
            "1",
            "invalid",
            Expected::Numeric(N::try_from_decimal("1", 0).unwrap()),
        ),
        (
            D::Float,
            "float",
            "1.5",
            "invalid",
            Expected::Numeric(N::from_float(f32::from_bits(0x3fc00000))),
        ),
        (
            D::Double,
            "double",
            "1.5",
            "invalid",
            Expected::Numeric(N::from_double(f64::from_bits(0x3ff8000000000000))),
        ),
        (
            D::NonPositiveInteger,
            "nonPositiveInteger",
            "-1",
            "invalid",
            Expected::Numeric(N::try_from_decimal("-1", 0).unwrap()),
        ),
        (
            D::NegativeInteger,
            "negativeInteger",
            "-1",
            "invalid",
            Expected::Numeric(N::try_from_decimal("-1", 0).unwrap()),
        ),
        (
            D::Long,
            "long",
            "1",
            "invalid",
            Expected::Numeric(N::try_from_decimal("1", 0).unwrap()),
        ),
        (
            D::Int,
            "int",
            "1",
            "invalid",
            Expected::Numeric(N::try_from_decimal("1", 0).unwrap()),
        ),
        (
            D::Short,
            "short",
            "1",
            "invalid",
            Expected::Numeric(N::try_from_decimal("1", 0).unwrap()),
        ),
        (
            D::Byte,
            "byte",
            "1",
            "invalid",
            Expected::Numeric(N::try_from_decimal("1", 0).unwrap()),
        ),
        (
            D::NonNegativeInteger,
            "nonNegativeInteger",
            "1",
            "invalid",
            Expected::Numeric(N::try_from_decimal("1", 0).unwrap()),
        ),
        (
            D::UnsignedLong,
            "unsignedLong",
            "1",
            "invalid",
            Expected::Numeric(N::try_from_decimal("1", 0).unwrap()),
        ),
        (
            D::UnsignedInt,
            "unsignedInt",
            "1",
            "invalid",
            Expected::Numeric(N::try_from_decimal("1", 0).unwrap()),
        ),
        (
            D::UnsignedShort,
            "unsignedShort",
            "1",
            "invalid",
            Expected::Numeric(N::try_from_decimal("1", 0).unwrap()),
        ),
        (
            D::UnsignedByte,
            "unsignedByte",
            "1",
            "invalid",
            Expected::Numeric(N::try_from_decimal("1", 0).unwrap()),
        ),
        (
            D::PositiveInteger,
            "positiveInteger",
            "1",
            "invalid",
            Expected::Numeric(N::try_from_decimal("1", 0).unwrap()),
        ),
        (D::String, "string", "text", "\0", Expected::String("text")),
        (
            D::NormalizedString,
            "normalizedString",
            "a b",
            "\t",
            Expected::String("a b"),
        ),
        (D::Token, "token", "a b", " a", Expected::String("a b")),
        (
            D::Language,
            "language",
            "EN-us",
            "en_US",
            Expected::String("EN-us"),
        ),
        (D::Name, "Name", "a:b", "1a", Expected::String("a:b")),
        (
            D::NcName,
            "NCName",
            "alpha",
            "a:b",
            Expected::String("alpha"),
        ),
        (D::NmToken, "NMTOKEN", "a:b", "", Expected::String("a:b")),
        (
            D::DateTime,
            "dateTime",
            "2000-02-29T00:00:00Z",
            "2001-02-29T00:00:00Z",
            Expected::Calendar(C::DateTime),
        ),
        (
            D::DateTimeStamp,
            "dateTimeStamp",
            "2000-01-01T00:00:00Z",
            "2000-01-01T00:00:00",
            Expected::Calendar(C::DateTimeStamp),
        ),
        (
            D::Date,
            "date",
            "2000-02-29",
            "2001-02-29",
            Expected::Calendar(C::Date),
        ),
        (
            D::Time,
            "time",
            "12:00:00",
            "25:00:00",
            Expected::Calendar(C::Time),
        ),
        (
            D::GYear,
            "gYear",
            "2000",
            "2000-01",
            Expected::Calendar(C::GYear),
        ),
        (
            D::GYearMonth,
            "gYearMonth",
            "2000-02",
            "2000-13",
            Expected::Calendar(C::GYearMonth),
        ),
        (
            D::GMonth,
            "gMonth",
            "--02",
            "--13",
            Expected::Calendar(C::GMonth),
        ),
        (
            D::GDay,
            "gDay",
            "---29",
            "---32",
            Expected::Calendar(C::GDay),
        ),
        (
            D::GMonthDay,
            "gMonthDay",
            "--02-29",
            "--02-30",
            Expected::Calendar(C::GMonthDay),
        ),
        (
            D::Duration,
            "duration",
            "P1Y2DT3S",
            "P",
            Expected::Duration("12", "172803", 0),
        ),
        (
            D::YearMonthDuration,
            "yearMonthDuration",
            "P1Y",
            "P1D",
            Expected::Duration("12", "0", 0),
        ),
        (
            D::DayTimeDuration,
            "dayTimeDuration",
            "PT.5S",
            "P1Y",
            Expected::Duration("0", "5", -1),
        ),
        (D::Boolean, "boolean", "1", "TRUE", Expected::Boolean(true)),
        (D::HexBinary, "hexBinary", "0aFF", "0", Expected::Hex),
        (
            D::Base64Binary,
            "base64Binary",
            "Cv8=",
            "AA=",
            Expected::Base64,
        ),
        (
            D::AnyUri,
            "anyURI",
            "../ x%2f",
            "\0",
            Expected::Uri("../ x%2f"),
        ),
    ]
}
fn expected(value: &XsdValue, wanted: Expected) {
    match (value, wanted) {
        (XsdValue::Numeric(v), Expected::Numeric(w)) => assert_eq!(v.value(), &w),
        (XsdValue::String(v), Expected::String(w)) => assert_eq!(v.value(), w),
        (XsdValue::Boolean(v), Expected::Boolean(w)) => assert_eq!(v.value(), w),
        (XsdValue::HexBinary(v), Expected::Hex) => assert_eq!(v.value(), &[10, 255]),
        (XsdValue::Base64Binary(v), Expected::Base64) => assert_eq!(v.value(), &[10, 255]),
        (XsdValue::AnyUri(v), Expected::Uri(w)) => assert_eq!(v.value(), w),
        (XsdValue::Calendar(v), Expected::Calendar(w)) => assert_eq!(v.datatype(), w),
        (XsdValue::Duration(v), Expected::Duration(months, seconds, exponent)) => {
            assert_eq!(v.months().to_string(), months);
            assert_eq!(
                v.seconds(),
                &ExactNumber::try_from_decimal(seconds, exponent).unwrap()
            );
        }
        _ => panic!("wrong typed interpretation family"),
    }
}
/// Requirement RDF11-DATATYPE-DEFINITION: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Datatypes>
/// Requirement RDF12-DATATYPE-DEFINITION: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-Datatypes>
/// Requirement RDF11-XSD-IRI-MEANING: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#datatype-iris>
/// Requirement RDF12-XSD-IRI-MEANING: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#datatype-iris>
/// Explicit optional selection and mapping only; no union semantic-comparison or D-entailment claim.
#[test]
fn all39_full_iris_dispatch_to_actual_typed_values_and_lexical_refusals() {
    assert_eq!(D::ALL.len(), 39);
    for (i, (datatype, name, lexical, invalid, value)) in cases().into_iter().enumerate() {
        let iri = format!("http://www.w3.org/2001/XMLSchema#{name}");
        assert_eq!(D::ALL[i], datatype);
        assert_eq!(D::try_from_iri(&iri).unwrap(), datatype);
        assert_eq!(datatype.iri(), iri);
        let interpreted = D::try_from_iri(&iri).unwrap().interpret(lexical).unwrap();
        assert_eq!(interpreted.datatype(), datatype);
        assert_eq!(interpreted.lexical(), lexical);
        expected(interpreted.value(), value);
        assert!(datatype.interpret(invalid).is_err(), "{name} {invalid:?}");
    }
}
#[test]
fn unsupported_selection_resources_and_range_are_distinct() {
    for iri in [
        "integer",
        "date-time",
        "urn:unknown",
        "http://www.w3.org/2001/XMLSchema#Integer",
        "http://www.w3.org/2002/07/owl#real",
        "http://www.w3.org/2001/XMLSchema#%69nteger",
    ] {
        assert!(D::try_from_iri(iri).is_err());
    }
    // bounded: one byte beyond the fixed1MiB per-literal budget.
    let oversized = "1".repeat(crate::XSD_INTERPRETATION_MAX_BYTES + 1);
    for datatype in D::ALL {
        assert!(matches!(
            datatype.interpret(&oversized),
            Err(E::InputTooLarge)
        ));
    }
    assert!(matches!(
        D::Byte.interpret("128"),
        Err(E::Numeric(crate::NumericLexicalError::OutOfRange))
    ));
    assert!(matches!(
        D::Integer.interpret("a"),
        Err(E::Numeric(crate::NumericLexicalError::InvalidLexicalForm))
    ));
    let digits = format!("P{}Y", "1".repeat(crate::XSD_DURATION_MAX_DIGITS + 1));
    assert!(matches!(
        D::Duration.interpret(&digits),
        Err(E::Duration(crate::XsdDurationError::NumericLimit))
    ));
    assert_eq!(Rdf12Datatype::ALL.len(), 3);
    assert!(Rdf12Datatype::recognize_iri(D::Integer.iri()).is_none());
}
#[derive(Serialize)]
struct Wire<'a> {
    datatype: &'a str,
    lexical: &'a str,
}
#[derive(Serialize)]
struct CachedWire<'a> {
    datatype: &'a str,
    lexical: &'a str,
    cached: u8,
}
#[test]
fn checked_json_and_postcard_recompute_from_full_iri_and_original_lexical_only() {
    for (datatype, _, lexical, _, _) in cases() {
        let parsed = datatype.interpret(lexical).unwrap();
        let wire = Wire {
            datatype: datatype.iri(),
            lexical,
        };
        let json = serde_json::to_string(&parsed).unwrap();
        let binary = postcard::to_allocvec(&parsed).unwrap();
        assert_eq!(json, serde_json::to_string(&wire).unwrap());
        assert_eq!(binary, postcard::to_allocvec(&wire).unwrap());
        for value in [
            serde_json::from_str::<XsdInterpretation>(&json).unwrap(),
            postcard::from_bytes::<XsdInterpretation>(&binary).unwrap(),
        ] {
            assert_eq!(value.datatype(), datatype);
            assert_eq!(value.lexical(), lexical);
        }
        let cached = CachedWire {
            datatype: datatype.iri(),
            lexical,
            cached: 1,
        };
        assert!(
            serde_json::from_str::<XsdInterpretation>(&serde_json::to_string(&cached).unwrap())
                .is_err()
        );
    }
    for wire in [
        Wire {
            datatype: "date-time",
            lexical: "2000-01-01T00:00:00Z",
        },
        Wire {
            datatype: D::Boolean.iri(),
            lexical: "TRUE",
        },
    ] {
        assert!(
            serde_json::from_str::<XsdInterpretation>(&serde_json::to_string(&wire).unwrap())
                .is_err()
        );
        assert!(
            postcard::from_bytes::<XsdInterpretation>(&postcard::to_allocvec(&wire).unwrap())
                .is_err()
        );
    }
}
#[test]
fn provenance_and_existing_identity_do_not_become_union_semantic_equality() {
    let a = D::Integer.interpret("01").unwrap();
    let b = D::Decimal.interpret("1.0").unwrap();
    assert_ne!(a.datatype(), b.datatype());
    assert_ne!(a.lexical(), b.lexical());
    let (XsdValue::Numeric(a), XsdValue::Numeric(b)) = (a.value(), b.value()) else {
        panic!("numeric family")
    };
    assert_eq!(a.value(), b.value());
    let a = D::DateTime.interpret("2000-01-01T00:00:00Z").unwrap();
    let b = D::DateTimeStamp
        .interpret("2000-01-01T00:00:00.0+00:00")
        .unwrap();
    assert_ne!(a.datatype(), b.datatype());
    assert_ne!(a.lexical(), b.lexical());
    let (XsdValue::Calendar(a), XsdValue::Calendar(b)) = (a.value(), b.value()) else {
        panic!("calendar family")
    };
    assert_eq!(a, b); // Seven-property identity, not a new normalized timeline comparison.
}
