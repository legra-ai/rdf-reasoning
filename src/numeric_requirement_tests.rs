//! RDF datatype requirements use raw XSD lexical forms, without schema preprocessing.
use crate::{NumericLexicalError as E, OwlNumericDatatype as D, OwlNumericValue as V};

fn reject_padding(datatype: D, lexical: &str) {
    for text in [
        format!(" {lexical} "),
        format!("\t{lexical}\n"),
        format!("\r{lexical}"),
        format!("{lexical}\r"),
        format!("\u{a0}{lexical}"),
    ] {
        assert_eq!(
            datatype.parse_lexical(&text),
            Err(E::InvalidLexicalForm),
            "{datatype:?} {text:?}"
        );
    }
    for text in ["", "+", "--1", "1 0", "1\t0", "١", "１", "1_0"] {
        assert_eq!(datatype.parse_lexical(text), Err(E::InvalidLexicalForm));
    }
}

fn integer_grammar(datatype: D, valid: &str) {
    reject_padding(datatype, valid);
    for text in ["1.0", ".5", "1e0", "INF", "NaN"] {
        assert_eq!(datatype.parse_lexical(text), Err(E::InvalidLexicalForm));
    }
}

fn integer_value(datatype: D, lexical: &str, coefficient: &str) {
    let value = datatype.parse_lexical(lexical).unwrap();
    assert_eq!(value, V::try_from_decimal(coefficient, 0).unwrap());
    assert!(value.is_member_of(datatype));
}

fn fixed_integer(datatype: D, min: i128, max: i128) {
    integer_grammar(datatype, &min.to_string());
    for value in [min, 0, max] {
        let signed = format!("{value:+}");
        let (sign, digits) = signed.split_at(1);
        integer_value(datatype, &value.to_string(), &value.to_string());
        integer_value(datatype, &format!("{sign}000{digits}"), &value.to_string());
    }
    for overflow in [min - 1, max + 1] {
        assert_eq!(
            datatype.parse_lexical(&overflow.to_string()),
            Err(E::OutOfRange)
        );
    }
}

/// Requirement RDF11-XSD-decimal: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-decimal: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD 1.1 §§3.3.3, 4.1.4: exact ASCII decimal grammar and raw lexical mapping.
#[test]
fn decimal_lexical_grammar_and_exact_values() {
    reject_padding(D::Decimal, "1");
    for (lexical, coefficient, exponent) in [
        ("+001.2500", "125", -2),
        (".5", "5", -1),
        ("1.", "1", 0),
        ("-0.00", "0", 0),
        ("+000", "0", 0),
        (
            "123456789012345678901234567890.123456789",
            "123456789012345678901234567890123456789",
            -9,
        ),
    ] {
        assert_eq!(
            D::Decimal.parse_lexical(lexical).unwrap(),
            V::try_from_decimal(coefficient, exponent).unwrap()
        );
    }
    for text in ["1e2", "NaN", "INF", ".", "+.", "1.2.3"] {
        assert_eq!(D::Decimal.parse_lexical(text), Err(E::InvalidLexicalForm));
    }
}

/// Requirement RDF11-XSD-integer: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-integer: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD 1.1 §3.4.13: optional ASCII sign and arbitrarily many integer digits.
#[test]
fn integer_lexical_grammar_and_unbounded_values() {
    integer_grammar(D::Integer, "1");
    for (lexical, coefficient) in [("+0001", "1"), ("-0001", "-1"), ("-0", "0")] {
        integer_value(D::Integer, lexical, coefficient);
    }
    // bounded: one 1,000-digit literal tests the unbounded integer value domain.
    let huge = "9".repeat(1000);
    integer_value(D::Integer, &huge, &huge);
    integer_value(D::Integer, &format!("-{huge}"), &format!("-{huge}"));
}

/// Requirement RDF11-XSD-nonPositiveInteger: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-nonPositiveInteger: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD 1.1 §3.4.14: the inclusive upper bound is zero; negative values are unbounded.
#[test]
fn non_positive_integer_lexical_grammar_and_sign_range() {
    integer_grammar(D::NonPositiveInteger, "0");
    integer_value(D::NonPositiveInteger, "+000", "0");
    integer_value(D::NonPositiveInteger, "-0001", "-1");
    integer_value(
        D::NonPositiveInteger,
        "-99999999999999999999999999999999999",
        "-99999999999999999999999999999999999",
    );
    assert_eq!(D::NonPositiveInteger.parse_lexical("1"), Err(E::OutOfRange));
}

/// Requirement RDF11-XSD-negativeInteger: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-negativeInteger: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD 1.1 §3.4.15: the inclusive upper bound is -1; negative zero is excluded.
#[test]
fn negative_integer_lexical_grammar_and_sign_range() {
    integer_grammar(D::NegativeInteger, "-1");
    integer_value(D::NegativeInteger, "-0001", "-1");
    integer_value(
        D::NegativeInteger,
        "-99999999999999999999999999999999999",
        "-99999999999999999999999999999999999",
    );
    for text in ["-0", "0", "+0", "1"] {
        assert_eq!(D::NegativeInteger.parse_lexical(text), Err(E::OutOfRange));
    }
}

/// Requirement RDF11-XSD-long: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-long: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD 1.1 §3.4.16: both signed 64-bit endpoints and their adjacent overflows.
#[test]
fn long_lexical_grammar_and_fixed_range() {
    fixed_integer(D::Long, -9223372036854775808, 9223372036854775807);
}

/// Requirement RDF11-XSD-int: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-int: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD 1.1 §3.4.17: both signed 32-bit endpoints and their adjacent overflows.
#[test]
fn int_lexical_grammar_and_fixed_range() {
    fixed_integer(D::Int, -2147483648, 2147483647);
}

/// Requirement RDF11-XSD-short: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-short: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD 1.1 §3.4.18: both signed 16-bit endpoints and their adjacent overflows.
#[test]
fn short_lexical_grammar_and_fixed_range() {
    fixed_integer(D::Short, -32768, 32767);
}

/// Requirement RDF11-XSD-byte: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-byte: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD 1.1 §3.4.19: both signed 8-bit endpoints and their adjacent overflows.
#[test]
fn byte_lexical_grammar_and_fixed_range() {
    fixed_integer(D::Byte, -128, 127);
}

/// Requirement RDF11-XSD-nonNegativeInteger: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-nonNegativeInteger: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD 1.1 §3.4.20: zero is included, positive values are unbounded, -1 is excluded.
#[test]
fn non_negative_integer_lexical_grammar_and_sign_range() {
    integer_grammar(D::NonNegativeInteger, "0");
    integer_value(D::NonNegativeInteger, "-000", "0");
    integer_value(D::NonNegativeInteger, "+0001", "1");
    integer_value(
        D::NonNegativeInteger,
        "99999999999999999999999999999999999",
        "99999999999999999999999999999999999",
    );
    assert_eq!(
        D::NonNegativeInteger.parse_lexical("-1"),
        Err(E::OutOfRange)
    );
}

/// Requirement RDF11-XSD-unsignedLong: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-unsignedLong: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD 1.1 §3.4.21: zero and 2^64-1 are included, both adjacent overflows excluded.
#[test]
fn unsigned_long_lexical_grammar_and_fixed_range() {
    fixed_integer(D::UnsignedLong, 0, 18446744073709551615);
    integer_value(D::UnsignedLong, "-0", "0");
}

/// Requirement RDF11-XSD-unsignedInt: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-unsignedInt: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD 1.1 §3.4.22: zero and 2^32-1 are included, both adjacent overflows excluded.
#[test]
fn unsigned_int_lexical_grammar_and_fixed_range() {
    fixed_integer(D::UnsignedInt, 0, 4294967295);
    integer_value(D::UnsignedInt, "-000", "0");
}

/// Requirement RDF11-XSD-unsignedShort: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-unsignedShort: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD 1.1 §3.4.23: zero and 2^16-1 are included, both adjacent overflows excluded.
#[test]
fn unsigned_short_lexical_grammar_and_fixed_range() {
    fixed_integer(D::UnsignedShort, 0, 65535);
    integer_value(D::UnsignedShort, "-0", "0");
}

/// Requirement RDF11-XSD-unsignedByte: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-unsignedByte: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD 1.1 §3.4.24: zero and 255 are included, both adjacent overflows excluded.
#[test]
fn unsigned_byte_lexical_grammar_and_fixed_range() {
    fixed_integer(D::UnsignedByte, 0, 255);
    integer_value(D::UnsignedByte, "-000", "0");
}

/// Requirement RDF11-XSD-positiveInteger: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-positiveInteger: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD 1.1 §3.4.25: one is included, positive values are unbounded, zero excluded.
#[test]
fn positive_integer_lexical_grammar_and_sign_range() {
    integer_grammar(D::PositiveInteger, "1");
    integer_value(D::PositiveInteger, "+0001", "1");
    integer_value(
        D::PositiveInteger,
        "99999999999999999999999999999999999",
        "99999999999999999999999999999999999",
    );
    for text in ["-1", "-0", "0", "+0"] {
        assert_eq!(D::PositiveInteger.parse_lexical(text), Err(E::OutOfRange));
    }
}

/// Requirement RDF11-XSD-float: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-float: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD 1.1 §3.3.4: binary32 nearest-even precision, specials and signed zeros.
#[test]
fn float_lexical_grammar_precision_and_specials() {
    reject_padding(D::Float, "1");
    for text in ["1", "+01.0e+0", ".1e1", "1.E0"] {
        assert_eq!(D::Float.parse_lexical(text).unwrap(), V::from_float(1.0));
    }
    for (text, bits) in [
        ("16777217", 0x4b800000),
        ("1.401298464324817e-45", 1),
        ("1.0000000596046447753906250000000000000000001", 0x3f800001),
    ] {
        assert_eq!(
            D::Float.parse_lexical(text).unwrap(),
            V::from_float(f32::from_bits(bits))
        );
    }
    for text in ["INF", "+INF", "1e99999"] {
        assert_eq!(
            D::Float.parse_lexical(text).unwrap(),
            V::from_float(f32::INFINITY)
        );
    }
    assert_eq!(
        D::Float.parse_lexical("-1e99999").unwrap(),
        V::from_float(f32::NEG_INFINITY)
    );
    assert_eq!(
        D::Float.parse_lexical("-1e-99999").unwrap(),
        V::from_float(-0.0)
    );
    assert_ne!(
        D::Float.parse_lexical("-0").unwrap(),
        D::Float.parse_lexical("0").unwrap()
    );
    assert_eq!(
        D::Float.parse_lexical("NaN").unwrap(),
        V::from_float(f32::NAN)
    );
    assert_ne!(
        D::Float.parse_lexical("NaN").unwrap(),
        V::from_double(f64::NAN)
    );
    for text in ["inf", "+NaN", "-NaN", "1e", "0x1p0"] {
        assert_eq!(D::Float.parse_lexical(text), Err(E::InvalidLexicalForm));
    }
}

/// Requirement RDF11-XSD-double: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-double: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD 1.1 §3.3.5: binary64 nearest-even precision, specials and signed zeros.
#[test]
fn double_lexical_grammar_precision_and_specials() {
    reject_padding(D::Double, "1");
    for text in ["1", "+01.0e+0", ".1e1", "1.E0"] {
        assert_eq!(D::Double.parse_lexical(text).unwrap(), V::from_double(1.0));
    }
    for (text, bits) in [
        ("9007199254740993", 0x4340000000000000),
        ("4.9406564584124654e-324", 1),
        ("1.7976931348623157e308", 0x7fefffffffffffff),
    ] {
        assert_eq!(
            D::Double.parse_lexical(text).unwrap(),
            V::from_double(f64::from_bits(bits))
        );
    }
    for text in ["INF", "+INF", "1e99999"] {
        assert_eq!(
            D::Double.parse_lexical(text).unwrap(),
            V::from_double(f64::INFINITY)
        );
    }
    assert_eq!(
        D::Double.parse_lexical("-1e99999").unwrap(),
        V::from_double(f64::NEG_INFINITY)
    );
    assert_eq!(
        D::Double.parse_lexical("-1e-99999").unwrap(),
        V::from_double(-0.0)
    );
    assert_ne!(
        D::Double.parse_lexical("-0").unwrap(),
        D::Double.parse_lexical("0").unwrap()
    );
    assert_eq!(
        D::Double.parse_lexical("NaN").unwrap(),
        V::from_double(f64::NAN)
    );
    assert_ne!(
        D::Double.parse_lexical("NaN").unwrap(),
        V::from_float(f32::NAN)
    );
    for text in ["inf", "+NaN", "-NaN", "1e", "0x1p0"] {
        assert_eq!(D::Double.parse_lexical(text), Err(E::InvalidLexicalForm));
    }
}
