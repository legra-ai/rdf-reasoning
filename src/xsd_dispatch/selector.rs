//! Exact finite optional XSD selection; no default-map recognition changes.
use super::UnsupportedXsdDatatype;
use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{self, Visitor},
};
use std::fmt;
/// Explicit optional selection of one of the 39 RDF-compatible XSD datatypes.
///
/// Selection is exact full-IRI identity. This does not extend a default
/// datatype map, preset, graph adapter or unknown encountered datatype.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum XsdDatatype {
    /// XML Schema `decimal`.
    Decimal,
    /// XML Schema `integer`.
    Integer,
    /// XML Schema `float`.
    Float,
    /// XML Schema `double`.
    Double,
    /// XML Schema `nonPositiveInteger`.
    NonPositiveInteger,
    /// XML Schema `negativeInteger`.
    NegativeInteger,
    /// XML Schema `long`.
    Long,
    /// XML Schema `int`.
    Int,
    /// XML Schema `short`.
    Short,
    /// XML Schema `byte`.
    Byte,
    /// XML Schema `nonNegativeInteger`.
    NonNegativeInteger,
    /// XML Schema `unsignedLong`.
    UnsignedLong,
    /// XML Schema `unsignedInt`.
    UnsignedInt,
    /// XML Schema `unsignedShort`.
    UnsignedShort,
    /// XML Schema `unsignedByte`.
    UnsignedByte,
    /// XML Schema `positiveInteger`.
    PositiveInteger,
    /// XML Schema `string`.
    String,
    /// XML Schema `normalizedString`.
    NormalizedString,
    /// XML Schema `token`.
    Token,
    /// XML Schema `language`.
    Language,
    /// XML Schema `Name`.
    Name,
    /// XML Schema `NCName`.
    NcName,
    /// XML Schema `NMTOKEN`.
    NmToken,
    /// XML Schema `dateTime`.
    DateTime,
    /// XML Schema `dateTimeStamp`.
    DateTimeStamp,
    /// XML Schema `date`.
    Date,
    /// XML Schema `time`.
    Time,
    /// XML Schema `gYear`.
    GYear,
    /// XML Schema `gYearMonth`.
    GYearMonth,
    /// XML Schema `gMonth`.
    GMonth,
    /// XML Schema `gDay`.
    GDay,
    /// XML Schema `gMonthDay`.
    GMonthDay,
    /// XML Schema `duration`.
    Duration,
    /// XML Schema `yearMonthDuration`.
    YearMonthDuration,
    /// XML Schema `dayTimeDuration`.
    DayTimeDuration,
    /// XML Schema `boolean`.
    Boolean,
    /// XML Schema `hexBinary`.
    HexBinary,
    /// XML Schema `base64Binary`.
    Base64Binary,
    /// XML Schema `anyURI`.
    AnyUri,
}
impl XsdDatatype {
    /// All 39 supported selectors in stable catalog order.
    pub const ALL: [Self; 39] = [
        Self::Decimal,
        Self::Integer,
        Self::Float,
        Self::Double,
        Self::NonPositiveInteger,
        Self::NegativeInteger,
        Self::Long,
        Self::Int,
        Self::Short,
        Self::Byte,
        Self::NonNegativeInteger,
        Self::UnsignedLong,
        Self::UnsignedInt,
        Self::UnsignedShort,
        Self::UnsignedByte,
        Self::PositiveInteger,
        Self::String,
        Self::NormalizedString,
        Self::Token,
        Self::Language,
        Self::Name,
        Self::NcName,
        Self::NmToken,
        Self::DateTime,
        Self::DateTimeStamp,
        Self::Date,
        Self::Time,
        Self::GYear,
        Self::GYearMonth,
        Self::GMonth,
        Self::GDay,
        Self::GMonthDay,
        Self::Duration,
        Self::YearMonthDuration,
        Self::DayTimeDuration,
        Self::Boolean,
        Self::HexBinary,
        Self::Base64Binary,
        Self::AnyUri,
    ];
    /// Exact canonical datatype IRI, without aliases or normalization.
    #[must_use]
    pub const fn iri(self) -> &'static str {
        match self {
            Self::Decimal => "http://www.w3.org/2001/XMLSchema#decimal",
            Self::Integer => "http://www.w3.org/2001/XMLSchema#integer",
            Self::Float => "http://www.w3.org/2001/XMLSchema#float",
            Self::Double => "http://www.w3.org/2001/XMLSchema#double",
            Self::NonPositiveInteger => "http://www.w3.org/2001/XMLSchema#nonPositiveInteger",
            Self::NegativeInteger => "http://www.w3.org/2001/XMLSchema#negativeInteger",
            Self::Long => "http://www.w3.org/2001/XMLSchema#long",
            Self::Int => "http://www.w3.org/2001/XMLSchema#int",
            Self::Short => "http://www.w3.org/2001/XMLSchema#short",
            Self::Byte => "http://www.w3.org/2001/XMLSchema#byte",
            Self::NonNegativeInteger => "http://www.w3.org/2001/XMLSchema#nonNegativeInteger",
            Self::UnsignedLong => "http://www.w3.org/2001/XMLSchema#unsignedLong",
            Self::UnsignedInt => "http://www.w3.org/2001/XMLSchema#unsignedInt",
            Self::UnsignedShort => "http://www.w3.org/2001/XMLSchema#unsignedShort",
            Self::UnsignedByte => "http://www.w3.org/2001/XMLSchema#unsignedByte",
            Self::PositiveInteger => "http://www.w3.org/2001/XMLSchema#positiveInteger",
            Self::String => "http://www.w3.org/2001/XMLSchema#string",
            Self::NormalizedString => "http://www.w3.org/2001/XMLSchema#normalizedString",
            Self::Token => "http://www.w3.org/2001/XMLSchema#token",
            Self::Language => "http://www.w3.org/2001/XMLSchema#language",
            Self::Name => "http://www.w3.org/2001/XMLSchema#Name",
            Self::NcName => "http://www.w3.org/2001/XMLSchema#NCName",
            Self::NmToken => "http://www.w3.org/2001/XMLSchema#NMTOKEN",
            Self::DateTime => "http://www.w3.org/2001/XMLSchema#dateTime",
            Self::DateTimeStamp => "http://www.w3.org/2001/XMLSchema#dateTimeStamp",
            Self::Date => "http://www.w3.org/2001/XMLSchema#date",
            Self::Time => "http://www.w3.org/2001/XMLSchema#time",
            Self::GYear => "http://www.w3.org/2001/XMLSchema#gYear",
            Self::GYearMonth => "http://www.w3.org/2001/XMLSchema#gYearMonth",
            Self::GMonth => "http://www.w3.org/2001/XMLSchema#gMonth",
            Self::GDay => "http://www.w3.org/2001/XMLSchema#gDay",
            Self::GMonthDay => "http://www.w3.org/2001/XMLSchema#gMonthDay",
            Self::Duration => "http://www.w3.org/2001/XMLSchema#duration",
            Self::YearMonthDuration => "http://www.w3.org/2001/XMLSchema#yearMonthDuration",
            Self::DayTimeDuration => "http://www.w3.org/2001/XMLSchema#dayTimeDuration",
            Self::Boolean => "http://www.w3.org/2001/XMLSchema#boolean",
            Self::HexBinary => "http://www.w3.org/2001/XMLSchema#hexBinary",
            Self::Base64Binary => "http://www.w3.org/2001/XMLSchema#base64Binary",
            Self::AnyUri => "http://www.w3.org/2001/XMLSchema#anyURI",
        }
    }
}
impl XsdDatatype {
    /// Select a requested datatype by its exact full IRI.
    ///
    /// # Errors
    /// Unsupported requests fail rather than selecting an opaque fallback.
    pub fn try_from_iri(iri: &str) -> Result<Self, UnsupportedXsdDatatype> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.iri() == iri)
            .ok_or(UnsupportedXsdDatatype)
    }
}
impl Serialize for XsdDatatype {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.iri())
    }
}
impl<'de> Deserialize<'de> for XsdDatatype {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Selected;
        impl Visitor<'_> for Selected {
            type Value = XsdDatatype;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("one supported full XSD datatype IRI")
            }
            fn visit_str<E: de::Error>(self, text: &str) -> Result<Self::Value, E> {
                XsdDatatype::try_from_iri(text).map_err(E::custom)
            }
        }
        deserializer.deserialize_str(Selected)
    }
}
