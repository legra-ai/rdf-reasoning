//! The public consumer must expose the very same checked implementation.
use rdf_reasoning::{
    ExactNumber, Rdf12Datatype, XsdBooleanValue, XsdDurationDatatype, XsdStringDatatype,
};

#[test]
fn public_types_are_shared_across_the_dependency_boundary() {
    let value = XsdBooleanValue::parse_lexical("1").unwrap();
    let shared: &xsd_datatypes::XsdBooleanValue = &value;
    assert!(shared.value());
    let text = XsdStringDatatype::Token.parse_lexical("alpha").unwrap();
    let shared: &xsd_datatypes::XsdStringValue = &text;
    assert_eq!(shared.value(), "alpha");
    let _: xsd_datatypes::XsdAnyUriValue =
        rdf_reasoning::XsdAnyUriValue::parse_lexical("not an IRI").unwrap();
    let _: xsd_datatypes::XsdHexBinaryValue =
        rdf_reasoning::XsdHexBinaryValue::parse_lexical("0a").unwrap();
    let _: xsd_datatypes::XsdBase64BinaryValue =
        rdf_reasoning::XsdBase64BinaryValue::parse_lexical("Cg==").unwrap();
    let _: xsd_datatypes::XsdCalendarValue = rdf_reasoning::XsdCalendarDatatype::Date
        .parse_lexical("2000-02-29")
        .unwrap();
    let _: xsd_datatypes::XsdDurationValue =
        XsdDurationDatatype::Duration.parse_lexical("PT1S").unwrap();
    let input = String::from("item");
    let borrowed = XsdStringDatatype::NcName.borrow_lexical(&input).unwrap();
    assert_eq!(borrowed.lexical().as_ptr(), input.as_ptr());
    let seconds: &xsd_datatypes::ExactNumber = &ExactNumber::try_from_integer("1").unwrap();
    assert_eq!(
        XsdDurationDatatype::DayTimeDuration
            .parse_lexical("PT1S")
            .unwrap()
            .seconds(),
        seconds
    );
}

#[test]
fn shared_mapping_does_not_expand_rdf_recognition_or_change_xml_error_offsets() {
    assert_eq!(Rdf12Datatype::ALL.len(), 3);
    assert!(Rdf12Datatype::recognize_iri("http://www.w3.org/2001/XMLSchema#boolean").is_none());
    assert_eq!(rdf_reasoning::XsdDatatype::ALL.len(), 39);
    let error = Rdf12Datatype::String.validate_lexical("é\0").unwrap_err();
    assert_eq!(error.byte_offset(), 2);
    assert_eq!(error.character(), '\0');
}
