//! Exact XSD string-family lexical mappings and a common string value space.
use crate::Rdf12Datatype;
use crate::rdf_xml::lexical::Lexical;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;

/// Maximum original UTF-8 bytes in one interpreted string-family literal.
pub const XSD_STRING_MAX_BYTES: usize = 1_048_576;

/// A string-family lexical or resource refusal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum XsdStringError {
    /// The raw string is outside the selected datatype's lexical space.
    InvalidLexical,
    /// Original input exceeds [`XSD_STRING_MAX_BYTES`].
    InputTooLarge,
}

impl fmt::Display for XsdStringError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidLexical => "invalid XSD string-family lexical form",
            Self::InputTooLarge => "XSD string-family input byte limit exceeded",
        })
    }
}
impl std::error::Error for XsdStringError {}

/// One of seven XSD string-family datatypes, with exact full-IRI serialization.
///
/// Raw RDF lexical membership is checked without XML Schema pre-lexical
/// whitespace processing. All selectors map into a common string-valued domain;
/// narrower datatypes restrict its subsets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum XsdStringDatatype {
    /// XML 1.1 Char strings, including the empty string.
    String,
    /// Strings without tab, carriage return or line feed.
    NormalizedString,
    /// Normalized strings without edge spaces or repeated internal ASCII spaces.
    Token,
    /// XSD's language pattern, distinct from BCP47 validation and tag equality.
    Language,
    /// XML 1.1 Names, including colons.
    Name,
    /// XML 1.1 non-colonized Names.
    NcName,
    /// Nonempty sequences of XML 1.1 NameChar characters, including colons.
    NmToken,
}

impl XsdStringDatatype {
    /// All seven string-family selectors supported by this interpreter.
    pub const ALL: [Self; 7] = [
        Self::String,
        Self::NormalizedString,
        Self::Token,
        Self::Language,
        Self::Name,
        Self::NcName,
        Self::NmToken,
    ];

    /// Exact datatype IRI, also used for text and binary Serde.
    pub const fn iri(self) -> &'static str {
        match self {
            Self::String => "http://www.w3.org/2001/XMLSchema#string",
            Self::NormalizedString => "http://www.w3.org/2001/XMLSchema#normalizedString",
            Self::Token => "http://www.w3.org/2001/XMLSchema#token",
            Self::Language => "http://www.w3.org/2001/XMLSchema#language",
            Self::Name => "http://www.w3.org/2001/XMLSchema#Name",
            Self::NcName => "http://www.w3.org/2001/XMLSchema#NCName",
            Self::NmToken => "http://www.w3.org/2001/XMLSchema#NMTOKEN",
        }
    }

    /// Interpret a raw lexical form as an unchanged common string value.
    ///
    /// # Errors
    /// Returns [`XsdStringError::InvalidLexical`] for nonmembership, or
    /// [`XsdStringError::InputTooLarge`] before interpreting oversized input.
    pub fn parse_lexical(self, lexical: &str) -> Result<XsdStringValue, XsdStringError> {
        if lexical.len() > XSD_STRING_MAX_BYTES {
            return Err(XsdStringError::InputTooLarge);
        }
        if Rdf12Datatype::String.validate_lexical(lexical).is_err() || !self.accepts(lexical) {
            return Err(XsdStringError::InvalidLexical);
        }
        Ok(XsdStringValue(lexical.to_owned()))
    }

    fn accepts(self, lexical: &str) -> bool {
        match self {
            Self::String => true,
            Self::NormalizedString => !lexical.contains(['\t', '\r', '\n']),
            Self::Token => {
                Self::NormalizedString.accepts(lexical)
                    && !lexical.starts_with(' ')
                    && !lexical.ends_with(' ')
                    && !lexical.contains("  ")
            }
            Self::Language => Self::language(lexical),
            Self::Name => {
                let mut chars = lexical.chars();
                chars
                    .next()
                    .is_some_and(|c| c == ':' || Lexical::name_start(c))
                    && chars.all(|c| c == ':' || Lexical::name_char(c))
            }
            Self::NcName => Lexical::ncname(lexical),
            Self::NmToken => {
                !lexical.is_empty() && lexical.chars().all(|c| c == ':' || Lexical::name_char(c))
            }
        }
    }

    fn language(lexical: &str) -> bool {
        let mut subtags = lexical.split('-');
        let primary = subtags.next().expect("split always returns its first item");
        (1..=8).contains(&primary.len())
            && primary.bytes().all(|c| c.is_ascii_alphabetic())
            && subtags.all(|subtag| {
                (1..=8).contains(&subtag.len()) && subtag.bytes().all(|c| c.is_ascii_alphanumeric())
            })
    }
}

impl Serialize for XsdStringDatatype {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.iri())
    }
}
impl<'de> Deserialize<'de> for XsdStringDatatype {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let iri = String::deserialize(deserializer)?;
        Self::ALL
            .into_iter()
            .find(|datatype| datatype.iri() == iri)
            .ok_or_else(|| serde::de::Error::custom("unsupported XSD string-family datatype IRI"))
    }
}

/// A checked common XSD string value, independent of the admitting datatype.
///
/// Equality and hashing use exact Unicode string identity. The selector used to
/// admit a value is not retained: `string`, `token` and `NCName` can denote the
/// same value. Serialization carries only the string and checks the common
/// XML 1.1 Char domain on decode. A consumer preserving a narrower datatype
/// transports that selector separately and calls [`Self::is_member_of`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct XsdStringValue(
    // bounded: one checked literal, at most XSD_STRING_MAX_BYTES UTF-8 bytes.
    String,
);

impl XsdStringValue {
    /// Interpret the raw lexical form in the common `xsd:string` domain.
    ///
    /// # Errors
    /// Returns [`XsdStringError::InvalidLexical`] for XML 1.1 Char violations,
    /// or [`XsdStringError::InputTooLarge`] for input exceeding the byte cap.
    pub fn parse_lexical(lexical: &str) -> Result<Self, XsdStringError> {
        XsdStringDatatype::String.parse_lexical(lexical)
    }

    /// Original lexical string, identical to the interpreted value.
    pub fn lexical(&self) -> &str {
        &self.0
    }

    /// Interpreted string value, with no whitespace, case or Unicode normalization.
    pub fn value(&self) -> &str {
        &self.0
    }

    /// Whether this common value belongs to the selected narrower value space.
    pub fn is_member_of(&self, datatype: XsdStringDatatype) -> bool {
        datatype.accepts(&self.0)
    }
}

impl Serialize for XsdStringValue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}
impl<'de> Deserialize<'de> for XsdStringValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let lexical = String::deserialize(deserializer)?;
        Self::parse_lexical(&lexical).map_err(serde::de::Error::custom)
    }
}
