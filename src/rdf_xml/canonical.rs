//! Exclusive canonical bytes are an operation result, not DOM value identity.
mod writer;
use super::{RDF_XML_LITERAL_MAX_BYTES, RdfXmlLiteralError, lexical::XmlVersion, parser::Parser};
use iri_rfc3987::Iri;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::{
    fmt,
    hash::{Hash, Hasher},
};
use writer::Writer;

/// Maximum UTF-8 bytes in one exclusive canonical output.
pub const RDF_XML_CANONICAL_MAX_BYTES: usize = 8_388_608;

/// Invalid XML 1.0 or incomplete canonicalization, never partial successful output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RdfXmlCanonicalError {
    /// Input is not self-contained XML 1.0 Fifth Edition content.
    InvalidXml10,
    /// Original input exceeds the shared XML input byte cap.
    InputTooLarge,
    /// Input exceeds the shared XML child-depth cap.
    TooDeep,
    /// Input exceeds the shared XML node/attribute cap.
    TooManyNodes,
    /// Canonicalization refuses a relative namespace URI, even in valid XML.
    RelativeNamespace,
    /// Expanded output would exceed [`RDF_XML_CANONICAL_MAX_BYTES`].
    OutputTooLarge,
}
impl fmt::Display for RdfXmlCanonicalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidXml10 => "invalid XML 1.0 content",
            Self::InputTooLarge => "XML canonicalization input byte limit exceeded",
            Self::TooDeep => "XML canonicalization child-depth limit exceeded",
            Self::TooManyNodes => "XML canonicalization node/attribute limit exceeded",
            Self::RelativeNamespace => "exclusive canonicalization refuses relative namespace URIs",
            Self::OutputTooLarge => "XML canonicalization output byte limit exceeded",
        })
    }
}
impl std::error::Error for RdfXmlCanonicalError {}
impl From<RdfXmlLiteralError> for RdfXmlCanonicalError {
    fn from(error: RdfXmlLiteralError) -> Self {
        match error {
            RdfXmlLiteralError::InvalidLexical => Self::InvalidXml10,
            RdfXmlLiteralError::InputTooLarge => Self::InputTooLarge,
            RdfXmlLiteralError::TooDeep => Self::TooDeep,
            RdfXmlLiteralError::TooManyNodes => Self::TooManyNodes,
        }
    }
}

/// XML 1.0 exclusive canonical output, with comments and an empty prefix list.
///
/// This source-based operation preserves qualified names. Its equality/hash
/// compare canonical bytes, **not XMLLiteral DOM identity**. DOM equality can
/// ignore attribute prefixes that canonical syntax preserves, and exclusive
/// output removes unused namespace declarations and CDATA boundaries.
///
/// Checked Serde carries original lexical input and recomputes output. Call
/// [`Self::as_str`] to obtain canonical XML rather than provenance transport.
#[derive(Debug, Clone)]
pub struct Rdf11XmlCanonicalForm {
    // bounded: at most RDF_XML_LITERAL_MAX_BYTES original UTF-8 bytes.
    lexical: String,
    // bounded: at most RDF_XML_CANONICAL_MAX_BYTES expanded UTF-8 bytes.
    canonical: String,
}
impl Rdf11XmlCanonicalForm {
    /// Canonicalize self-contained XML 1.0 content without fetching entities.
    ///
    /// The fragment is embedded below an unnamespaced element whose node is
    /// excluded from output. No document wrapper or document-root newlines are
    /// emitted. No namespace prefix rewriting or InclusiveNamespaces is applied.
    ///
    /// # Errors
    /// Returns XML admission, resource or relative-namespace refusal errors.
    /// Failure never returns a partial form or proves datatype ill-typedness.
    pub fn canonicalize(lexical: &str) -> Result<Self, RdfXmlCanonicalError> {
        if lexical.len() > RDF_XML_LITERAL_MAX_BYTES {
            return Err(RdfXmlCanonicalError::InputTooLarge);
        }
        let parsed = Parser::parse_version(lexical, XmlVersion::Xml10)?;
        for uri in &parsed.namespaces {
            if !uri.is_empty() && Iri::parse(uri.as_str()).is_err() {
                return Err(RdfXmlCanonicalError::RelativeNamespace);
            }
        }
        let namespaces = parsed.namespaces;
        drop(parsed.nodes);
        let canonical = Writer::write(lexical, &namespaces)?;
        Ok(Self {
            lexical: lexical.to_owned(),
            canonical,
        })
    }
    /// Canonical XML bytes interpreted as UTF-8 text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.canonical
    }
    /// Original XML lexical input, retained independently of canonical bytes.
    #[must_use]
    pub fn lexical(&self) -> &str {
        &self.lexical
    }
}
impl PartialEq for Rdf11XmlCanonicalForm {
    fn eq(&self, other: &Self) -> bool {
        self.canonical == other.canonical
    }
}
impl Eq for Rdf11XmlCanonicalForm {}
impl Hash for Rdf11XmlCanonicalForm {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.canonical.hash(state);
    }
}
impl Serialize for Rdf11XmlCanonicalForm {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.lexical)
    }
}
impl<'de> Deserialize<'de> for Rdf11XmlCanonicalForm {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let lexical = String::deserialize(deserializer)?;
        Self::canonicalize(&lexical).map_err(serde::de::Error::custom)
    }
}
