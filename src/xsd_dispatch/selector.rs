//! Exact finite optional XSD selection; no default-map recognition changes.
use super::UnsupportedXsdDatatype;
use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{self, Visitor},
};
use std::fmt;
macro_rules! selectors {
    ($($variant:ident => $name:literal),+ $(,)?)=>{
        /// Explicit optional selection of one of the 39 RDF-compatible XSD datatypes.
        ///
        /// Selection is exact full-IRI identity. This does not extend a default
        /// datatype map, preset, graph adapter or unknown encountered datatype.
        #[derive(Clone,Copy,Debug,Eq,PartialEq,Hash)]
        pub enum XsdDatatype { $(#[doc=concat!("XML Schema `",$name,"`.")] $variant),+ }
        impl XsdDatatype {
            /// All 39 supported selectors in stable catalog order.
            pub const ALL:[Self;39]=[$(Self::$variant),+];
            /// Exact canonical datatype IRI, without aliases or normalization.
            #[must_use]
            pub const fn iri(self)->&'static str {
                match self { $(Self::$variant=>concat!("http://www.w3.org/2001/XMLSchema#",$name)),+ }
            }
        }
    }
}
selectors! {
    Decimal=>"decimal",
    Integer=>"integer",
    Float=>"float",
    Double=>"double",
    NonPositiveInteger=>"nonPositiveInteger",
    NegativeInteger=>"negativeInteger",
    Long=>"long",
    Int=>"int",
    Short=>"short",
    Byte=>"byte",
    NonNegativeInteger=>"nonNegativeInteger",
    UnsignedLong=>"unsignedLong",
    UnsignedInt=>"unsignedInt",
    UnsignedShort=>"unsignedShort",
    UnsignedByte=>"unsignedByte",
    PositiveInteger=>"positiveInteger",
    String=>"string",
    NormalizedString=>"normalizedString",
    Token=>"token",
    Language=>"language",
    Name=>"Name",
    NcName=>"NCName",
    NmToken=>"NMTOKEN",
    DateTime=>"dateTime",
    DateTimeStamp=>"dateTimeStamp",
    Date=>"date",
    Time=>"time",
    GYear=>"gYear",
    GYearMonth=>"gYearMonth",
    GMonth=>"gMonth",
    GDay=>"gDay",
    GMonthDay=>"gMonthDay",
    Duration=>"duration",
    YearMonthDuration=>"yearMonthDuration",
    DayTimeDuration=>"dayTimeDuration",
    Boolean=>"boolean",
    HexBinary=>"hexBinary",
    Base64Binary=>"base64Binary",
    AnyUri=>"anyURI",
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
