//! XSD anyURI character values, independent of IRI and scheme validation.
use crate::Rdf12Datatype;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;

/// Maximum original UTF-8 bytes in one interpreted anyURI literal.
pub const XSD_ANY_URI_MAX_BYTES: usize = 1_048_576;

/// An anyURI lexical or resource refusal; resource errors do not prove ill-typedness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum XsdAnyUriError {
    /// The raw lexical form contains a character outside XML 1.1 Char.
    InvalidLexical,
    /// Original input exceeds [`XSD_ANY_URI_MAX_BYTES`].
    InputTooLarge,
}

impl fmt::Display for XsdAnyUriError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidLexical => "invalid XSD anyURI lexical form",
            Self::InputTooLarge => "XSD anyURI input byte limit exceeded",
        })
    }
}
impl std::error::Error for XsdAnyUriError {}

/// An opaque XSD anyURI value with exact XML character identity.
///
/// The lexical mapping is identity over XML 1.1 Char strings, including empty
/// strings. Generic IRI/URI and scheme-specific syntax constraints are not part
/// of this datatype. Whitespace, case, percent-escapes, line endings and Unicode
/// spelling remain unchanged. Equality/hash compare exact characters within
/// this datatype; they do not claim cross-primitive datatype relationships.
/// Checked text and binary deserialization applies the same character and size
/// checks. No default datatype map, preset or graph policy is selected.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct XsdAnyUriValue(
    // bounded: one string, at most XSD_ANY_URI_MAX_BYTES original UTF-8 bytes.
    String,
);

impl XsdAnyUriValue {
    /// Interpret an unmodified anyURI lexical form using XML 1.1 Char.
    ///
    /// This performs no whitespace processing, URI validation, resolution,
    /// normalization, escaping or network access.
    ///
    /// # Errors
    /// Returns [`XsdAnyUriError::InputTooLarge`] before interpreting oversized
    /// input, or [`XsdAnyUriError::InvalidLexical`] for invalid XML characters.
    pub fn parse_lexical(lexical: &str) -> Result<Self, XsdAnyUriError> {
        if lexical.len() > XSD_ANY_URI_MAX_BYTES {
            return Err(XsdAnyUriError::InputTooLarge);
        }
        Rdf12Datatype::String
            .validate_lexical(lexical)
            .map_err(|_| XsdAnyUriError::InvalidLexical)?;
        Ok(Self(lexical.to_owned()))
    }

    /// Original lexical spelling, unchanged by the identity mapping.
    #[must_use]
    pub fn lexical(&self) -> &str {
        &self.0
    }

    /// The unchanged XML character sequence denoted by this value.
    #[must_use]
    pub fn value(&self) -> &str {
        &self.0
    }
}

impl Serialize for XsdAnyUriValue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.lexical())
    }
}
impl<'de> Deserialize<'de> for XsdAnyUriValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let lexical = String::deserialize(deserializer)?;
        Self::parse_lexical(&lexical).map_err(serde::de::Error::custom)
    }
}
