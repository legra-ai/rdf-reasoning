//! RDF JSON value interpretation independent of source term identity.

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::value::RawValue;
use std::collections::BTreeMap;
use std::fmt;
use std::hash::{Hash, Hasher};

/// Maximum UTF-8 lexical input bytes accepted by the JSON interpreter.
pub const RDF_JSON_MAX_BYTES: usize = 1_048_576;
/// Maximum child-edge depth; the root value has depth zero.
pub const RDF_JSON_MAX_DEPTH: usize = 32;
/// Maximum values (including the root) in one interpreted JSON literal.
pub const RDF_JSON_MAX_NODES: usize = 65_536;

/// A lexical or resource failure; limits do not establish ill-typedness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RdfJsonError {
    /// Invalid RFC8259/I-JSON syntax, decoded duplicate name or forbidden character.
    InvalidLexical,
    /// Input exceeds [`RDF_JSON_MAX_BYTES`].
    InputTooLarge,
    /// A child exceeds [`RDF_JSON_MAX_DEPTH`].
    TooDeep,
    /// The tree exceeds [`RDF_JSON_MAX_NODES`].
    TooManyNodes,
}
impl fmt::Display for RdfJsonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidLexical => "invalid RDF JSON lexical form",
            Self::InputTooLarge => "RDF JSON input byte limit exceeded",
            Self::TooDeep => "RDF JSON value depth limit exceeded",
            Self::TooManyNodes => "RDF JSON value node limit exceeded",
        })
    }
}
impl std::error::Error for RdfJsonError {}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Node {
    Null,
    Boolean(bool),
    Double(u64),
    String(String),
    // bounded: one literal's tree has explicit byte, node and depth caps.
    Array(Vec<Self>),
    // bounded: decoded members belong to one capped literal, never a graph.
    Object(BTreeMap<String, Self>),
}

/// An interpreted RDF 1.2 `rdf:JSON` value and its original lexical spelling.
///
/// Equality and hashing compare the semantic value, not lexical identity:
/// objects are unordered maps, arrays ordered lists, escapes decoded strings,
/// and numbers IEEE binary64 values including signed zeros and infinities.
/// This does not modify RDF terms or expand a preset's recognized datatype map.
///
/// JSON and binary Serde transport the lexical string and reapply the same
/// checked interpretation. Equal values can retain different lexical spellings.
#[derive(Debug, Clone)]
pub struct RdfJsonValue {
    lexical: String,
    value: Node,
}
impl RdfJsonValue {
    /// Apply RDF 1.2 Concepts Appendix A.3's lexical-to-value mapping.
    ///
    /// No normalization repairs invalid input. RFC7493 duplicate decoded names,
    /// lone surrogates and noncharacters are rejected. Its numeric SHOULD
    /// guidance does not prohibit RDF's explicitly specified overflow to infinity.
    ///
    /// # Errors
    /// Returns [`RdfJsonError::InvalidLexical`] or a distinct resource error.
    /// The fixed public limits apply equally to constructors and Serde decoding.
    pub fn parse_lexical(lexical: &str) -> Result<Self, RdfJsonError> {
        if lexical.len() > RDF_JSON_MAX_BYTES {
            return Err(RdfJsonError::InputTooLarge);
        }
        let raw: &RawValue =
            serde_json::from_str(lexical).map_err(|_| RdfJsonError::InvalidLexical)?;
        let value = Node::parse(raw, 0, &mut 0)?;
        Ok(Self {
            lexical: lexical.to_owned(),
            value,
        })
    }

    /// Original lexical form, retained independently of value equality.
    #[must_use]
    pub fn lexical(&self) -> &str {
        &self.lexical
    }

    /// The binary64 value for a numeric root, retaining signed zero/infinity.
    #[must_use]
    pub fn as_double(&self) -> Option<f64> {
        if let Node::Double(bits) = self.value {
            Some(f64::from_bits(bits))
        } else {
            None
        }
    }
}
impl PartialEq for RdfJsonValue {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}
impl Eq for RdfJsonValue {}
impl Hash for RdfJsonValue {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}
impl Serialize for RdfJsonValue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.lexical)
    }
}
impl<'de> Deserialize<'de> for RdfJsonValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let lexical = String::deserialize(deserializer)?;
        Self::parse_lexical(&lexical).map_err(serde::de::Error::custom)
    }
}

impl Node {
    fn parse(raw: &RawValue, depth: usize, nodes: &mut usize) -> Result<Self, RdfJsonError> {
        if depth > RDF_JSON_MAX_DEPTH {
            return Err(RdfJsonError::TooDeep);
        }
        *nodes += 1;
        if *nodes > RDF_JSON_MAX_NODES {
            return Err(RdfJsonError::TooManyNodes);
        }
        let text = raw.get();
        Ok(match text.as_bytes().first() {
            Some(b'n') => Self::Null,
            Some(b't') => Self::Boolean(true),
            Some(b'f') => Self::Boolean(false),
            Some(b'"') => {
                let value: String =
                    serde_json::from_str(text).map_err(|_| RdfJsonError::InvalidLexical)?;
                Self::validate_string(&value)?;
                Self::String(value)
            }
            Some(b'[') => {
                // bounded: borrowed slices point inside one input capped at MAX_BYTES.
                let values: Vec<&RawValue> =
                    serde_json::from_str(text).map_err(|_| RdfJsonError::InvalidLexical)?;
                let mut result = Vec::new(); // bounded: MAX_NODES and input byte cap.
                for value in values {
                    result.push(Self::parse(value, depth + 1, nodes)?);
                }
                Self::Array(result)
            }
            Some(b'{') => {
                let raw: RawObject<'_> =
                    serde_json::from_str(text).map_err(|_| RdfJsonError::InvalidLexical)?;
                let mut result = BTreeMap::new(); // bounded: MAX_NODES and input byte cap.
                for (key, value) in raw.0 {
                    Self::validate_string(&key)?;
                    result.insert(key, Self::parse(value, depth + 1, nodes)?);
                }
                Self::Object(result)
            }
            _ => {
                // RawValue already validated the strict JSON numeric grammar.
                // Direct binary64 FromStr uses nearest, ties-to-even (ADR0011).
                let number: f64 = text.parse().map_err(|_| RdfJsonError::InvalidLexical)?;
                Self::Double(number.to_bits())
            }
        })
    }

    fn validate_string(text: &str) -> Result<(), RdfJsonError> {
        if text.chars().any(|c| {
            let code = u32::from(c);
            (0xfdd0..=0xfdef).contains(&code) || code & 0xffff >= 0xfffe
        }) {
            return Err(RdfJsonError::InvalidLexical);
        }
        Ok(())
    }
}

// bounded: members borrow one literal's byte-capped raw input; decoded keys
// also total at most the input byte count. Never collect a graph relation.
struct RawObject<'a>(BTreeMap<String, &'a RawValue>);
impl<'de> Deserialize<'de> for RawObject<'de> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ObjectVisitor;
        impl<'de> serde::de::Visitor<'de> for ObjectVisitor {
            type Value = RawObject<'de>;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("an object with unique decoded names")
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut map: A,
            ) -> Result<Self::Value, A::Error> {
                let mut values = BTreeMap::new(); // bounded: lexical MAX_BYTES cap.
                while let Some((key, value)) = map.next_entry::<String, &'de RawValue>()? {
                    if values.insert(key, value).is_some() {
                        return Err(serde::de::Error::custom("duplicate decoded object name"));
                    }
                }
                Ok(RawObject(values))
            }
        }
        deserializer.deserialize_map(ObjectVisitor)
    }
}
