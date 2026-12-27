//! XMLLiteral interpretation with explicit XML 1.1 and DOM identity rules.
mod canonical;
pub(crate) mod lexical;
mod namespace_names;
mod parser;
pub use canonical::{
    RDF_XML_CANONICAL_MAX_BYTES, Rdf11XmlCanonicalForm, RdfXmlCanonicalError,
    canonicalize_xml10_fragment_with_namespace_context,
};
#[cfg(test)]
mod canonical_tests;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeMap;
use std::fmt;
use std::hash::{Hash, Hasher};

/// Maximum UTF-8 lexical bytes in one interpreted XML literal.
pub const RDF_XML_LITERAL_MAX_BYTES: usize = 1_048_576;
/// Maximum semantic child-edge depth, with fragment root at depth zero.
pub const RDF_XML_LITERAL_MAX_DEPTH: usize = 64;
/// Maximum retained nodes plus attributes in one XML literal.
pub const RDF_XML_LITERAL_MAX_NODES: usize = 65_536;

/// An XMLLiteral lexical or resource refusal; resource errors do not prove ill-typedness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RdfXmlLiteralError {
    /// Content violates XML 1.1 or Namespaces in XML 1.0 (Third Edition).
    InvalidLexical,
    /// Input exceeds [`RDF_XML_LITERAL_MAX_BYTES`].
    InputTooLarge,
    /// Semantic depth exceeds [`RDF_XML_LITERAL_MAX_DEPTH`].
    TooDeep,
    /// Retained nodes and attributes exceed [`RDF_XML_LITERAL_MAX_NODES`].
    TooManyNodes,
}
impl fmt::Display for RdfXmlLiteralError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidLexical => "invalid RDF XMLLiteral lexical form",
            Self::InputTooLarge => "XMLLiteral input byte limit exceeded",
            Self::TooDeep => "XMLLiteral semantic depth limit exceeded",
            Self::TooManyNodes => "XMLLiteral node and attribute limit exceeded",
        })
    }
}
impl std::error::Error for RdfXmlLiteralError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct NamespaceId(usize);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Element {
    namespace: NamespaceId,
    prefix: Option<String>,
    local: String,
    // bounded: one literal's byte/node/depth caps; attribute prefixes are not DOM identity.
    attributes: BTreeMap<(NamespaceId, String), String>,
    // bounded: one capped literal, never a graph relation.
    children: Vec<Node>,
}
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Node {
    Element(Element),
    Text(String),
    Cdata(String),
    Comment(String),
    Pi(String, String),
}

impl Node {
    fn remap_namespaces(&mut self, ranks: &[NamespaceId]) {
        if let Self::Element(element) = self {
            element.namespace = ranks[element.namespace.0];
            let attributes = std::mem::take(&mut element.attributes);
            for ((namespace, local), value) in attributes {
                element
                    .attributes
                    .insert((ranks[namespace.0], local), value);
            }
            for child in &mut element.children {
                child.remap_namespaces(ranks);
            }
        }
    }
}

/// An XMLLiteral semantic value with original lexical spelling retained separately.
///
/// Equality/hash implement normalized DOM node identity: element prefixes and
/// namespace declarations matter, attribute order/prefix does not, and CDATA,
/// comments and processing instructions retain their distinct node identity.
/// Only adjacent exclusive Text nodes merge; no Unicode or XML canonicalization
/// replaces this mapping. No external entities, network access or filesystem I/O
/// occur. This API does not expand datatype recognition or an entailment preset.
#[derive(Debug, Clone)]
pub struct RdfXmlLiteralValue {
    lexical: String,
    // bounded: distinct declaration URI bytes plus three fixed namespaces.
    namespaces: Vec<String>,
    // bounded: the public per-literal byte, node and depth caps apply.
    nodes: Vec<Node>,
}
impl RdfXmlLiteralValue {
    /// Interpret self-contained XML 1.1 content under Namespaces 1.0 third edition.
    ///
    /// A namespace name must be a URI reference, so one with other characters
    /// than ASCII is invalid here.
    ///
    /// # Errors
    /// Returns [`RdfXmlLiteralError::InvalidLexical`] for invalid content or
    /// namespace constraints, or a distinct resource error. No partial value is
    /// returned. The same caps and checks apply to JSON/binary deserialization.
    pub fn parse_lexical(lexical: &str) -> Result<Self, RdfXmlLiteralError> {
        if lexical.len() > RDF_XML_LITERAL_MAX_BYTES {
            return Err(RdfXmlLiteralError::InputTooLarge);
        }
        let parsed = parser::Parser::parse(lexical)?;
        Ok(Self {
            lexical: lexical.to_owned(),
            namespaces: parsed.namespaces,
            nodes: parsed.nodes,
        })
    }
    /// Original lexical form, independent of semantic equality.
    #[must_use]
    pub fn lexical(&self) -> &str {
        &self.lexical
    }
}
impl PartialEq for RdfXmlLiteralValue {
    fn eq(&self, other: &Self) -> bool {
        self.namespaces == other.namespaces && self.nodes == other.nodes
    }
}
impl Eq for RdfXmlLiteralValue {}
impl Hash for RdfXmlLiteralValue {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.namespaces.hash(state);
        self.nodes.hash(state);
    }
}
impl Serialize for RdfXmlLiteralValue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.lexical)
    }
}
impl<'de> Deserialize<'de> for RdfXmlLiteralValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::parse_lexical(&text).map_err(serde::de::Error::custom)
    }
}
