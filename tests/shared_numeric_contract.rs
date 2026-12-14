//! OWL policy consumes the same checked standard numeric implementation.
use rdf_reasoning::{OwlNumericDatatype as D, OwlNumericValue as V};
use xsd_datatypes::{XsdNumericDatatype as X, XsdNumericValue as N};
#[test]
fn standard_numeric_values_cross_the_owl_policy_boundary_without_reparsing() {
    let value = D::UnsignedByte.parse_lexical("+0255").unwrap();
    let standard: &N = value.standard_value();
    assert_eq!(standard, &X::UnsignedByte.parse_lexical("+0255").unwrap());
    let _: xsd_datatypes::NumericLexicalError = rdf_reasoning::NumericLexicalError::OutOfRange;
    assert!(value.is_member_of(D::Rational));
    assert!(value.is_member_of(D::Real));
    assert!(!V::from_float(1.0).is_member_of(D::Real));
    assert_eq!(
        D::Rational.parse_lexical("1"),
        Err(rdf_reasoning::NumericLexicalError::UnsupportedDatatype)
    );
}
#[test]
fn standard_and_owl_transports_keep_the_same_primitive_identity() {
    for standard in [
        N::from_float(-0.0),
        N::from_double(f64::NAN),
        N::try_from_decimal("125", -2).unwrap(),
    ] {
        let owl = V::from_standard(standard.clone());
        assert_eq!(
            serde_json::to_string(&owl).unwrap(),
            serde_json::to_string(&standard).unwrap()
        );
        assert_eq!(
            postcard::to_allocvec(&owl).unwrap(),
            postcard::to_allocvec(&standard).unwrap()
        );
        assert_eq!(owl.standard_value(), &standard);
    }
}
