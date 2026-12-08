//! Qualification of the existing public target-width floating lexical mapping.
use crate::{OwlNumericDatatype as D, OwlNumericValue as V};

/// Requirement RDF12-DOUBLE-ROUNDING: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD rounding contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#floatPtRound>.
#[test]
fn ties_choose_even_neighbors_at_both_binary_precisions() {
    // Exact decimal midpoints between bit patterns0/1 and1/2 near1.0.
    // Expected IEEE bit patterns are independent of the parser under test.
    for (lexical, bits) in [
        ("1.000000059604644775390625", 0x3f800000),
        ("1.000000178813934326171875", 0x3f800002),
        ("-1.000000059604644775390625", 0xbf800000),
        ("-1.000000178813934326171875", 0xbf800002),
    ] {
        assert_eq!(
            D::Float.parse_lexical(lexical).unwrap(),
            V::from_float(f32::from_bits(bits))
        );
    }
    for (lexical, bits) in [
        (
            "1.00000000000000011102230246251565404236316680908203125",
            0x3ff0000000000000,
        ),
        (
            "1.00000000000000033306690738754696212708950042724609375",
            0x3ff0000000000002,
        ),
        (
            "-1.00000000000000011102230246251565404236316680908203125",
            0xbff0000000000000,
        ),
        (
            "-1.00000000000000033306690738754696212708950042724609375",
            0xbff0000000000002,
        ),
    ] {
        assert_eq!(
            D::Double.parse_lexical(lexical).unwrap(),
            V::from_double(f64::from_bits(bits))
        );
    }
}

/// Requirement RDF12-DOUBLE-ROUNDING: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD rounding contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#floatPtRound>.
#[test]
fn binary32_mapping_does_not_round_through_binary64() {
    // Strictly above the binary32 midpoint, but closer than binary64 precision
    // can retain; binary64-then-binary32 would incorrectly produce0x3f800000.
    let lexical = "1.0000000596046447753906250000000000000000001";
    assert_eq!(
        D::Float.parse_lexical(lexical).unwrap(),
        V::from_float(f32::from_bits(0x3f800001))
    );
}

/// Requirement RDF12-DOUBLE-ROUNDING: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD rounding contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#floatPtRound>.
#[test]
fn target_width_rounding_preserves_subnormals_overflow_and_signed_zero() {
    for (lexical, bits) in [
        ("1.401298464324817e-45", 1),
        ("-1.401298464324817e-45", 0x80000001),
    ] {
        assert_eq!(
            D::Float.parse_lexical(lexical).unwrap(),
            V::from_float(f32::from_bits(bits))
        );
    }
    for (lexical, bits) in [
        ("4.9406564584124654e-324", 1),
        ("-4.9406564584124654e-324", 0x8000000000000001),
    ] {
        assert_eq!(
            D::Double.parse_lexical(lexical).unwrap(),
            V::from_double(f64::from_bits(bits))
        );
    }
    for lexical in ["0", "1e-99999"] {
        assert_eq!(D::Float.parse_lexical(lexical).unwrap(), V::from_float(0.0));
        assert_eq!(
            D::Double.parse_lexical(lexical).unwrap(),
            V::from_double(0.0)
        );
    }
    for lexical in ["-0", "-1e-99999"] {
        assert_eq!(
            D::Float.parse_lexical(lexical).unwrap(),
            V::from_float(-0.0)
        );
        assert_eq!(
            D::Double.parse_lexical(lexical).unwrap(),
            V::from_double(-0.0)
        );
    }
    assert_ne!(
        D::Float.parse_lexical("-0").unwrap(),
        D::Float.parse_lexical("0").unwrap()
    );
    assert_ne!(
        D::Double.parse_lexical("-0").unwrap(),
        D::Double.parse_lexical("0").unwrap()
    );
    for (lexical, negative) in [("1e99999", false), ("-1e99999", true)] {
        assert_eq!(
            D::Float.parse_lexical(lexical).unwrap(),
            V::from_float(if negative {
                f32::NEG_INFINITY
            } else {
                f32::INFINITY
            })
        );
        assert_eq!(
            D::Double.parse_lexical(lexical).unwrap(),
            V::from_double(if negative {
                f64::NEG_INFINITY
            } else {
                f64::INFINITY
            })
        );
    }
}
