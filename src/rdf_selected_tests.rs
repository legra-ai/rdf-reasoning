//! Value identity, membership and disjointness of the selectable datatypes.
use crate::{
    Rdf12Datatype, RdfMappedDatatype, RdfSelectedDatatype as D, RdfSelectedDatatypeConflictId,
    RdfValueSpace, XsdDatatype as X,
};

fn d(x: X) -> D {
    D::from_xsd(x).unwrap()
}
fn value(x: X, lexical: &str) -> crate::RdfSelectedValue {
    d(x).interpret(lexical).unwrap()
}

#[test]
fn catalogue_covers_every_rdf_compatible_xsd_datatype_except_mandatory_string() {
    assert_eq!(D::ALL.len(), X::ALL.len() + 2);
    assert_eq!(D::from_xsd(X::String), None);
    for x in X::ALL.into_iter().filter(|x| *x != X::String) {
        assert_eq!(D::from_iri(x.iri()), Some(D::Xsd(x)));
    }
    assert_eq!(D::from_iri(D::JSON_IRI), Some(D::Json));
    assert_eq!(D::from_iri(D::XML_LITERAL_IRI), Some(D::XmlLiteral));
    assert_eq!(D::from_iri(D::PLAIN_LITERAL_IRI), Some(D::PlainLiteral));
    assert_eq!(D::from_iri("http://www.w3.org/2001/XMLSchema#string"), None);
    for datatype in D::ALL {
        let text = serde_json::to_string(&datatype).unwrap();
        assert_eq!(text, format!("\"{}\"", datatype.iri()));
        assert_eq!(serde_json::from_str::<D>(&text).unwrap(), datatype);
        let bytes = postcard::to_allocvec(&datatype).unwrap();
        assert_eq!(postcard::from_bytes::<D>(&bytes).unwrap(), datatype);
    }
}

#[test]
fn derived_datatypes_share_their_primitive_values() {
    assert_eq!(value(X::Byte, "01"), value(X::Integer, "1"));
    assert_eq!(value(X::UnsignedLong, "1"), value(X::Decimal, "1.0"));
    assert_eq!(
        value(X::Token, "a"),
        crate::RdfSelectedValue::interpret_string("a").unwrap()
    );
    assert_eq!(value(X::NcName, "a"), value(X::Language, "a"));
    assert_eq!(
        value(X::YearMonthDuration, "P1Y"),
        value(X::Duration, "P12M")
    );
    assert_eq!(
        value(X::DayTimeDuration, "PT0S"),
        value(X::YearMonthDuration, "P0M")
    );
    assert_eq!(
        value(X::DateTimeStamp, "2000-01-01T00:00:00Z"),
        value(X::DateTime, "2000-01-01T00:00:00+00:00")
    );
    assert_eq!(value(X::Boolean, "1"), value(X::Boolean, "true"));
    assert_eq!(value(X::HexBinary, "0a"), value(X::HexBinary, "0A"));
    assert_eq!(
        D::Json.interpret("{\"a\":0,\"b\":1}").unwrap(),
        D::Json.interpret("{\"b\":1,\"a\":0}").unwrap()
    );
}

#[test]
fn primitive_value_spaces_are_disjoint() {
    assert_ne!(value(X::Integer, "1"), value(X::Float, "1"));
    assert_ne!(value(X::Float, "1"), value(X::Double, "1"));
    assert_ne!(value(X::Boolean, "1"), value(X::Integer, "1"));
    assert_ne!(value(X::HexBinary, "00"), value(X::Base64Binary, "AA=="));
    assert_ne!(value(X::AnyUri, "a"), value(X::Token, "a"));
    assert_ne!(value(X::GYear, "2000"), value(X::Date, "2000-01-01"));
    assert_ne!(value(X::GMonth, "--01"), value(X::GDay, "---01"));
    assert_ne!(D::Json.interpret("1").unwrap(), value(X::Double, "1"));
    assert_ne!(
        D::Json.interpret("0").unwrap(),
        D::Json.interpret("-0").unwrap()
    );
}

#[test]
fn calendar_identity_keeps_timezone_offsets() {
    // Equal instants with different offsets are equal, not identical, values.
    assert_ne!(
        value(X::DateTime, "2000-01-01T12:00:00Z"),
        value(X::DateTime, "2000-01-01T13:00:00+01:00")
    );
    assert_ne!(value(X::Time, "12:00:00"), value(X::Time, "12:00:00Z"));
    assert_eq!(value(X::Time, "12:00:00.0"), value(X::Time, "12:00:00"));
    assert_eq!(
        value(X::DateTime, "2000-01-01T24:00:00"),
        value(X::DateTime, "2000-01-02T00:00:00")
    );
}

#[test]
fn membership_is_value_based_across_derived_datatypes() {
    let one = value(X::Integer, "1");
    for x in [
        X::Byte,
        X::UnsignedByte,
        X::PositiveInteger,
        X::Decimal,
        X::Long,
    ] {
        assert!(one.is_member_of(d(x)), "{x:?}");
    }
    assert!(!one.is_member_of(d(X::NegativeInteger)));
    assert!(!one.is_member_of(d(X::Float)));
    assert!(!value(X::Decimal, "1.5").is_member_of(d(X::Integer)));
    assert!(value(X::Decimal, "300").is_member_of(d(X::Short)));
    assert!(!value(X::Decimal, "300").is_member_of(d(X::Byte)));
    let zero = value(X::Duration, "PT0S");
    assert!(zero.is_member_of(d(X::YearMonthDuration)) && zero.is_member_of(d(X::DayTimeDuration)));
    assert!(!value(X::Duration, "P1M").is_member_of(d(X::DayTimeDuration)));
    assert!(!value(X::Duration, "PT1S").is_member_of(d(X::YearMonthDuration)));
    assert!(value(X::DateTime, "2000-01-01T00:00:00Z").is_member_of(d(X::DateTimeStamp)));
    assert!(!value(X::DateTime, "2000-01-01T00:00:00").is_member_of(d(X::DateTimeStamp)));
    let token = value(X::Token, "en");
    for x in [
        X::Language,
        X::NcName,
        X::Name,
        X::NmToken,
        X::NormalizedString,
    ] {
        assert!(token.is_member_of(d(x)), "{x:?}");
    }
    assert!(!value(X::NormalizedString, "a b").is_member_of(d(X::NmToken)));
}

#[test]
fn ill_typed_forms_are_separate_from_resource_refusals() {
    for (x, lexical) in [
        (X::Integer, "c"),
        (X::Byte, "128"),
        (X::Boolean, "yes"),
        (X::Date, "2000-02-30"),
        (X::DayTimeDuration, "P1Y"),
        (X::HexBinary, "0"),
        (X::Language, "a b"),
        (X::DateTimeStamp, "2000-01-01T00:00:00"),
    ] {
        assert!(
            d(x).interpret(lexical).unwrap_err().is_ill_typed(),
            "{x:?} {lexical}"
        );
    }
    assert!(D::Json.interpret("[").unwrap_err().is_ill_typed());
    let large = "1".repeat(crate::RDF_JSON_MAX_BYTES + 1);
    assert!(!D::Json.interpret(&large).unwrap_err().is_ill_typed());
}

#[test]
fn disjointness_and_inclusion_follow_value_spaces_and_integer_bounds() {
    assert!(d(X::NegativeInteger).is_disjoint_from(d(X::NonNegativeInteger)));
    assert!(d(X::NegativeInteger).is_disjoint_from(d(X::UnsignedByte)));
    assert!(d(X::PositiveInteger).is_disjoint_from(d(X::NonPositiveInteger)));
    assert!(!d(X::NonPositiveInteger).is_disjoint_from(d(X::NonNegativeInteger)));
    assert!(!d(X::Byte).is_disjoint_from(d(X::UnsignedLong)));
    assert!(!d(X::YearMonthDuration).is_disjoint_from(d(X::DayTimeDuration)));
    assert!(d(X::Float).is_disjoint_from(d(X::Decimal)));
    assert!(d(X::HexBinary).is_disjoint_from(d(X::Base64Binary)));
    assert!(d(X::AnyUri).is_disjoint_from(d(X::Token)));
    assert!(!d(X::Token).is_disjoint_from_default(Rdf12Datatype::String));
    assert!(d(X::AnyUri).is_disjoint_from_default(Rdf12Datatype::String));
    assert!(d(X::Token).is_disjoint_from_default(Rdf12Datatype::LangString));
    assert!(D::Json.is_disjoint_from(D::XmlLiteral));
    assert!(d(X::Byte).is_subset_of(d(X::Short)) && d(X::Byte).is_subset_of(d(X::Decimal)));
    assert!(d(X::UnsignedByte).is_subset_of(d(X::NonNegativeInteger)));
    assert!(!d(X::UnsignedByte).is_subset_of(d(X::PositiveInteger)));
    assert!(!d(X::Integer).is_subset_of(d(X::Byte)));
    assert!(d(X::Language).is_subset_of(d(X::NcName)));
    assert!(d(X::Name).is_subset_of(d(X::NmToken)));
    assert!(!d(X::NmToken).is_subset_of(d(X::Name)));
    assert!(d(X::DateTimeStamp).is_subset_of(d(X::DateTime)));
    assert!(!d(X::Duration).is_subset_of(d(X::DayTimeDuration)));
    assert!(d(X::Boolean).has_finite_value_space() && d(X::UnsignedLong).has_finite_value_space());
    assert!(!d(X::NonNegativeInteger).has_finite_value_space());
    assert_eq!(d(X::GMonthDay).value_space(), RdfValueSpace::GMonthDay);
}

#[test]
fn conflict_pairs_are_canonical_and_exactly_the_disjoint_ones() {
    let a = d(X::Integer);
    let b = d(X::Boolean);
    let pair = RdfSelectedDatatypeConflictId::try_new(b, RdfMappedDatatype::Selected(a)).unwrap();
    assert_eq!(
        pair,
        RdfSelectedDatatypeConflictId::try_new(a, RdfMappedDatatype::Selected(b)).unwrap()
    );
    assert_eq!(
        pair.witness_relation(),
        "urn:rdf-reasoning:datatype-violation:integer:boolean"
    );
    assert_eq!(
        RdfSelectedDatatypeConflictId::try_new(a, RdfMappedDatatype::Selected(d(X::Byte))),
        None
    );
    let pairs: Vec<_> = RdfSelectedDatatypeConflictId::selected(&[d(X::Token), a]).collect();
    // token/langString, token/dirLangString, token/integer, then integer's three defaults.
    assert_eq!(pairs.len(), 6);
    let text = serde_json::to_string(&pair).unwrap();
    assert_eq!(
        serde_json::from_str::<RdfSelectedDatatypeConflictId>(&text).unwrap(),
        pair
    );
    let _ = pair.definition();
    for datatype in D::ALL {
        let _ = datatype.definition();
        let _ = datatype.class_definitions();
    }
}

#[test]
fn values_are_members_of_mapped_datatypes_by_value_space() {
    let token = D::Xsd(X::Token).interpret("a").unwrap();
    assert!(token.is_member_of_default(Rdf12Datatype::String));
    assert!(!token.is_member_of_default(Rdf12Datatype::LangString));
    assert!(token.is_member_of_mapped(RdfMappedDatatype::Default(Rdf12Datatype::String)));
    assert!(token.is_member_of_mapped(RdfMappedDatatype::Selected(D::Xsd(X::NcName))));
    let string = crate::RdfSelectedValue::interpret_string(" a").unwrap();
    assert!(!string.is_member_of_mapped(RdfMappedDatatype::Selected(D::Xsd(X::Token))));
    let integer = D::Xsd(X::Integer).interpret("1").unwrap();
    assert!(!integer.is_member_of_default(Rdf12Datatype::String));
    assert!(integer.is_member_of_mapped(RdfMappedDatatype::Selected(D::Xsd(X::Byte))));
    assert!(!integer.is_member_of_mapped(RdfMappedDatatype::Selected(D::Xsd(X::NegativeInteger))));
}
