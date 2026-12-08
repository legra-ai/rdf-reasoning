//! Exhaustive qualification of the optional checked 39-XSD interpretation entry point.
use crate::{
    Rdf12Datatype, XsdDatatype as D, XsdInterpretation, XsdInterpretationError as E, XsdValue,
};
use serde::Serialize;
mod fixtures;
use fixtures::{cases, expected};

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
    // bounded: one byte beyond the fixed 1 MiB per-literal budget.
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

// Strict outer framing is separate from generic Serde struct admission.
fn strict_postcard(bytes: &[u8]) -> Result<XsdInterpretation, &'static str> {
    let (value, remaining) =
        postcard::take_from_bytes(bytes).map_err(|_| "invalid interpretation frame")?;
    if !remaining.is_empty() {
        return Err("trailing frame bytes");
    }
    Ok(value)
}
#[test]
fn binary_frame_boundary_rejects_appended_cached_payload() {
    let raw = CachedWire {
        datatype: D::Integer.iri(),
        lexical: "01",
        cached: 7,
    };
    let bytes = postcard::to_allocvec(&raw).unwrap();
    assert!(strict_postcard(&bytes).is_err());
    let parsed = D::Integer.interpret("01").unwrap();
    assert_eq!(
        strict_postcard(&postcard::to_allocvec(&parsed).unwrap())
            .unwrap()
            .lexical(),
        "01"
    );
}
#[test]
fn original_utf8_byte_cap_accepts_boundary_and_refuses_before_delegation() {
    // bounded: fixed 1 MiB input limit; multi-byte scalars distinguish bytes from character count.
    let boundary = "é".repeat(crate::XSD_INTERPRETATION_MAX_BYTES / 2);
    assert_eq!(D::String.interpret(&boundary).unwrap().lexical(), boundary);
    let over = boundary + "a";
    assert!(matches!(D::String.interpret(&over), Err(E::InputTooLarge)));
}

#[test]
fn typed_value_view_is_explicitly_borrowed_from_checked_owner() {
    fn view<'a>(owner: &'a XsdInterpretation) -> XsdValue<'a> {
        owner.value()
    }
    let owner = D::Integer.interpret("+01").unwrap();
    let XsdValue::Numeric(number) = view(&owner) else {
        panic!("expected numeric view");
    };
    assert_eq!(number.lexical(), "+01");
}

/// Requirement RDF11-DATATYPE-DEFINITION: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-Datatypes>
/// Requirement RDF12-DATATYPE-DEFINITION: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-Datatypes>
/// Requirement RDF11-XSD-IRI-MEANING: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#datatype-iris>
/// Requirement RDF12-XSD-IRI-MEANING: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#datatype-iris>
/// XSD integer-derived value-space restrictions: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#built-in-derived>
#[test]
fn selected_numeric_iris_enforce_derived_value_spaces() {
    // bounded: eight fixed XSD bounded-integer types, normative endpoints and neighbors.
    for (name, low, high, below, above) in [
        (
            "long",
            "-9223372036854775808",
            "9223372036854775807",
            "-9223372036854775809",
            "9223372036854775808",
        ),
        (
            "int",
            "-2147483648",
            "2147483647",
            "-2147483649",
            "2147483648",
        ),
        ("short", "-32768", "32767", "-32769", "32768"),
        ("byte", "-128", "127", "-129", "128"),
        (
            "unsignedLong",
            "0",
            "18446744073709551615",
            "-1",
            "18446744073709551616",
        ),
        ("unsignedInt", "0", "4294967295", "-1", "4294967296"),
        ("unsignedShort", "0", "65535", "-1", "65536"),
        ("unsignedByte", "0", "255", "-1", "256"),
    ] {
        let iri = format!("http://www.w3.org/2001/XMLSchema#{name}");
        let selected = D::try_from_iri(&iri).unwrap();
        for lexical in [low, high] {
            let owner = selected.interpret(lexical).unwrap();
            assert_eq!(owner.datatype().iri(), iri);
            let XsdValue::Numeric(value) = owner.value() else {
                panic!("numeric family")
            };
            assert_eq!(
                value.value(),
                &crate::OwlNumericValue::try_from_decimal(lexical, 0).unwrap()
            );
        }
        for lexical in [below, above] {
            assert!(
                matches!(
                    selected.interpret(lexical),
                    Err(E::Numeric(crate::NumericLexicalError::OutOfRange))
                ),
                "{name} {lexical}"
            );
        }
    }
    // bounded: four sign-derived XSD integer contracts, zero boundary and opposite sign.
    for (name, admitted, refused) in [
        ("nonPositiveInteger", ["0", "-1"], ["1", "+2"]),
        ("negativeInteger", ["-1", "-2"], ["0", "1"]),
        ("nonNegativeInteger", ["0", "1"], ["-1", "-2"]),
        ("positiveInteger", ["1", "2"], ["0", "-1"]),
    ] {
        let selected =
            D::try_from_iri(&format!("http://www.w3.org/2001/XMLSchema#{name}")).unwrap();
        for lexical in admitted {
            assert!(selected.interpret(lexical).is_ok(), "{name} {lexical}");
        }
        for lexical in refused {
            assert!(
                matches!(
                    selected.interpret(lexical),
                    Err(E::Numeric(crate::NumericLexicalError::OutOfRange))
                ),
                "{name} {lexical}"
            );
        }
    }
    let integer = D::try_from_iri("http://www.w3.org/2001/XMLSchema#integer").unwrap();
    let decimal = D::try_from_iri("http://www.w3.org/2001/XMLSchema#decimal").unwrap();
    assert!(integer.interpret("1.5").is_err());
    let owner = decimal.interpret("1.5").unwrap();
    let XsdValue::Numeric(value) = owner.value() else {
        panic!("numeric family")
    };
    assert_eq!(
        value.value(),
        &crate::OwlNumericValue::try_from_decimal("15", -1).unwrap()
    );
}
