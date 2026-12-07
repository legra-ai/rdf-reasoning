//! Checked XML Schema boolean interpretation with separate lexical identity.
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::hash::{Hash, Hasher};

/// Maximum original UTF-8 lexical bytes in one interpreted boolean literal.
pub const XSD_BOOLEAN_MAX_BYTES: usize = 1_048_576;

/// A boolean lexical or resource refusal; a resource refusal is not ill-typedness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum XsdBooleanError {
    /// The input does not match the boolean grammar after XML whitespace collapse.
    InvalidLexical,
    /// Original input exceeds [`XSD_BOOLEAN_MAX_BYTES`].
    InputTooLarge,
}

impl fmt::Display for XsdBooleanError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidLexical => "invalid XSD boolean lexical form",
            Self::InputTooLarge => "XSD boolean input byte limit exceeded",
        })
    }
}

impl std::error::Error for XsdBooleanError {}

/// An XSD 1.1 boolean value with original lexical spelling retained separately.
///
/// Equality and hashing use the boolean value, so `true` and `1` compare equal.
/// Fixed whitespace collapse applies only to space, tab, line feed and carriage
/// return. Original spelling, including that whitespace, survives checked Serde.
/// This semantic identity does not replace RDF literal term identity or select
/// a datatype map, reasoning preset or graph consistency policy.
#[derive(Debug, Clone)]
pub struct XsdBooleanValue {
    // bounded: one checked literal, at most XSD_BOOLEAN_MAX_BYTES UTF-8 bytes.
    lexical: String,
    value: bool,
}

impl XsdBooleanValue {
    /// Interpret `true`, `false`, `1` or `0` after fixed XML whitespace collapse.
    ///
    /// # Errors
    /// Returns [`XsdBooleanError::InvalidLexical`] for invalid spelling, or
    /// [`XsdBooleanError::InputTooLarge`] before interpreting oversized input.
    /// The same checks apply during text and binary deserialization.
    pub fn parse_lexical(lexical: &str) -> Result<Self, XsdBooleanError> {
        if lexical.len() > XSD_BOOLEAN_MAX_BYTES {
            return Err(XsdBooleanError::InputTooLarge);
        }
        // All four tokens contain no whitespace, so edge trimming followed by
        // exact matching is equivalent to collapse without allocating a copy.
        let token = lexical.trim_matches([' ', '\t', '\n', '\r']);
        let value = match token {
            "true" | "1" => true,
            "false" | "0" => false,
            _ => return Err(XsdBooleanError::InvalidLexical),
        };
        Ok(Self {
            lexical: lexical.to_owned(),
            value,
        })
    }

    /// Original lexical spelling, independent of semantic equality.
    pub fn lexical(&self) -> &str {
        &self.lexical
    }

    /// Interpreted boolean value.
    pub fn value(&self) -> bool {
        self.value
    }
}

impl PartialEq for XsdBooleanValue {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl Eq for XsdBooleanValue {}

impl Hash for XsdBooleanValue {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

impl Serialize for XsdBooleanValue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.lexical)
    }
}

impl<'de> Deserialize<'de> for XsdBooleanValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let lexical = String::deserialize(deserializer)?;
        Self::parse_lexical(&lexical).map_err(serde::de::Error::custom)
    }
}
