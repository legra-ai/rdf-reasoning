//! OWL-specific membership policy over the shared XSD numeric values.
use crate::{ExactNumberError, NumericLexicalError};
use xsd_datatypes::{XsdNumericDatatype as Xsd, XsdNumericValue};

/// A finite numeric value identity in the OWL decimal, float or double space.
///
/// Primitive spaces and signed zeros retain the shared XSD identity. This
/// policy rejects NaN and infinities; it does not select an RDF datatype map.
#[derive(Clone, Debug, Eq, PartialEq, Hash, serde::Deserialize)]
#[serde(try_from = "XsdNumericValue")]
pub struct OwlFiniteNumericValue(XsdNumericValue);
impl OwlFiniteNumericValue {
    /// Construct an exact decimal-space value.
    /// # Errors
    /// Rejects invalid coefficients or compact exponent overflow.
    pub fn try_from_decimal(coefficient: &str, exponent: i64) -> Result<Self, ExactNumberError> {
        XsdNumericValue::try_from_decimal(coefficient, exponent).map(Self)
    }
    /// Construct a finite float-space identity without changing signed zeros.
    /// # Errors
    /// Rejects NaN and infinities.
    pub fn try_from_float(value: f32) -> Result<Self, ExactNumberError> {
        if !value.is_finite() {
            return Err(ExactNumberError::NonFinite);
        }
        Ok(Self(XsdNumericValue::from_float(value)))
    }
    /// Construct a finite double-space identity without changing signed zeros.
    /// # Errors
    /// Rejects NaN and infinities.
    pub fn try_from_double(value: f64) -> Result<Self, ExactNumberError> {
        if !value.is_finite() {
            return Err(ExactNumberError::NonFinite);
        }
        Ok(Self(XsdNumericValue::from_double(value)))
    }
}
impl TryFrom<XsdNumericValue> for OwlFiniteNumericValue {
    type Error = &'static str;
    fn try_from(value: XsdNumericValue) -> Result<Self, Self::Error> {
        if !value.is_finite() {
            return Err("expected a finite value in the selected OWL numeric space");
        }
        Ok(Self(value))
    }
}
impl serde::Serialize for OwlFiniteNumericValue {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(serializer)
    }
}

/// A numeric datatype supported by [`OwlNumericValue::is_member_of`].
///
/// This is a restricted selector, not the complete OWL datatype map. Rational
/// and real membership can be queried, but this value model constructs only
/// decimal, float and double values; non-decimal rationals are not represented.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum OwlNumericDatatype {
    /// XML Schema decimal.
    Decimal,
    /// XML Schema integer, a subset of decimal.
    Integer,
    /// OWL rational, containing decimal.
    Rational,
    /// OWL real, containing rational but disjoint from float and double.
    Real,
    /// XML Schema binary32 float, including signed zeros, infinities and NaN.
    Float,
    /// XML Schema binary64 double, including signed zeros, infinities and NaN.
    Double,
    /// XML Schema nonPositiveInteger.
    NonPositiveInteger,
    /// XML Schema negativeInteger.
    NegativeInteger,
    /// XML Schema long.
    Long,
    /// XML Schema int.
    Int,
    /// XML Schema short.
    Short,
    /// XML Schema byte.
    Byte,
    /// XML Schema nonNegativeInteger.
    NonNegativeInteger,
    /// XML Schema unsignedLong.
    UnsignedLong,
    /// XML Schema unsignedInt.
    UnsignedInt,
    /// XML Schema unsignedShort.
    UnsignedShort,
    /// XML Schema unsignedByte.
    UnsignedByte,
    /// XML Schema positiveInteger.
    PositiveInteger,
}

/// An OWL numeric identity with OWL membership policy over a checked XSD value.
///
/// Equality/hash retain the XSD primitive space, signed zeros and canonical NaN.
/// Mathematical equality, RDF term identity and inference selection are separate.
#[derive(Clone, Debug, Eq, PartialEq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct OwlNumericValue(XsdNumericValue);
impl OwlNumericValue {
    /// Construct an exact decimal-space value.
    /// # Errors
    /// Rejects invalid coefficients or compact exponent overflow.
    pub fn try_from_decimal(coefficient: &str, exponent: i64) -> Result<Self, ExactNumberError> {
        XsdNumericValue::try_from_decimal(coefficient, exponent).map(Self)
    }
    /// Construct float identity using the shared canonical NaN representation.
    pub fn from_float(value: f32) -> Self {
        Self(XsdNumericValue::from_float(value))
    }
    /// Construct double identity using the shared canonical NaN representation.
    pub fn from_double(value: f64) -> Self {
        Self(XsdNumericValue::from_double(value))
    }
    /// Apply OWL membership policy to an already checked standard numeric value.
    pub const fn from_standard(value: XsdNumericValue) -> Self {
        Self(value)
    }
    /// Borrow the checked standard value without copying or reparsing.
    pub const fn standard_value(&self) -> &XsdNumericValue {
        &self.0
    }
    /// Test standard XSD membership or OWL real/rational membership, without coercion.
    pub fn is_member_of(&self, datatype: OwlNumericDatatype) -> bool {
        match datatype.standard() {
            Some(standard) => self.0.is_member_of(standard),
            None => self.0.is_member_of(Xsd::Decimal),
        }
    }
}
impl OwlNumericDatatype {
    const fn standard(self) -> Option<Xsd> {
        match self {
            Self::Decimal => Some(Xsd::Decimal),
            Self::Integer => Some(Xsd::Integer),
            Self::Float => Some(Xsd::Float),
            Self::Double => Some(Xsd::Double),
            Self::NonPositiveInteger => Some(Xsd::NonPositiveInteger),
            Self::NegativeInteger => Some(Xsd::NegativeInteger),
            Self::Long => Some(Xsd::Long),
            Self::Int => Some(Xsd::Int),
            Self::Short => Some(Xsd::Short),
            Self::Byte => Some(Xsd::Byte),
            Self::NonNegativeInteger => Some(Xsd::NonNegativeInteger),
            Self::UnsignedLong => Some(Xsd::UnsignedLong),
            Self::UnsignedInt => Some(Xsd::UnsignedInt),
            Self::UnsignedShort => Some(Xsd::UnsignedShort),
            Self::UnsignedByte => Some(Xsd::UnsignedByte),
            Self::PositiveInteger => Some(Xsd::PositiveInteger),
            Self::Real | Self::Rational => None,
        }
    }
    /// Interpret a selected standard XSD lexical form using the shared implementation.
    /// # Errors
    /// Returns the shared grammar/range/representation errors; real/rational lexical
    /// interpretation is explicitly unsupported. Raw parsing is caller-budgeted.
    pub fn parse_lexical(self, lexical: &str) -> Result<OwlNumericValue, NumericLexicalError> {
        let standard = self
            .standard()
            .ok_or(NumericLexicalError::UnsupportedDatatype)?;
        standard
            .parse_lexical(lexical)
            .map(OwlNumericValue::from_standard)
    }
    /// Exact datatype IRI; OWL real/rational are outside the XSD selector catalog.
    pub const fn iri(self) -> &'static str {
        match self {
            Self::Real => "http://www.w3.org/2002/07/owl#real",
            Self::Rational => "http://www.w3.org/2002/07/owl#rational",
            _ => self
                .standard()
                .expect("standard OWL numeric selector has an XSD mapping")
                .iri(),
        }
    }
}
