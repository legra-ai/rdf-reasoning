//! Which namespace names an operation takes.
use super::{
    RdfXmlLiteralError as Error,
    parser::{XML, XMLNS},
};
use iri_rfc3987::IriRef;

/// Namespaces in XML 1.0 defines a namespace name as a URI reference, but does
/// not require a processor to check that.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum NamespaceNames {
    /// Only what the standard defines: RFC 3986 URI references.
    UriReferences,
    /// Also names with other characters than ASCII: RFC 3987 IRI references.
    IriReferences,
}

impl NamespaceNames {
    /// Check a declaration that binds `prefix`, empty for the default
    /// namespace, to `name`.
    pub(super) fn check_binding(self, prefix: &str, name: &str) -> Result<(), Error> {
        if prefix == "xmlns"
            || (prefix == "xml" && name != XML)
            || (prefix != "xml" && name == XML)
            || name == XMLNS
            || (!prefix.is_empty() && name.is_empty())
            || !self.admit(name)
        {
            return Err(Error::InvalidLexical);
        }
        Ok(())
    }

    fn admit(self, name: &str) -> bool {
        (self == Self::IriReferences || name.is_ascii()) && IriRef::parse(name).is_ok()
    }
}
