//! Typed represented values retain provenance without inventing union equality.
use super::{XsdDatatype, XsdInterpretationError};
use crate::{
    OwlNumericDatatype, OwlNumericValue, XsdAnyUriValue, XsdBase64BinaryValue, XsdBooleanValue,
    XsdCalendarValue, XsdDurationValue, XsdHexBinaryValue, XsdStringValue,
};
/// A numeric interpretation retaining exact source spelling separately from value identity.
#[derive(Clone, Debug)]
pub struct XsdNumericInterpretation {
    // bounded: the dispatcher checks its fixed 1 MiB input cap before this copy.
    lexical: String,
    value: OwlNumericValue,
}
impl XsdNumericInterpretation {
    pub(super) fn parse(
        datatype: OwlNumericDatatype,
        lexical: &str,
    ) -> Result<Self, XsdInterpretationError> {
        let value = datatype
            .parse_lexical(lexical)
            .map_err(XsdInterpretationError::Numeric)?;
        Ok(Self {
            lexical: lexical.to_owned(),
            value,
        })
    }
    /// Original lexical spelling, not a reconstructed canonical spelling.
    #[must_use]
    pub fn lexical(&self) -> &str {
        &self.lexical
    }
    /// Numeric identity in the selected primitive space, not arithmetic equality.
    #[must_use]
    pub const fn value(&self) -> &OwlNumericValue {
        &self.value
    }
}
/// Typed outputs of the optional dispatcher, without blanket equality/hash.
///
/// Family identities are not a universal XSD semantic comparator. Calendar
/// values retain local properties and offset; normalized equality/order and
/// canonical serialization are separate operations, not supplied here.
#[derive(Clone, Debug)]
pub enum XsdValue {
    /// Numeric identity and original spelling.
    Numeric(XsdNumericInterpretation),
    /// A common string value admitted by the selected string-derived grammar.
    String(XsdStringValue),
    /// A boolean value with original spelling.
    Boolean(XsdBooleanValue),
    /// A hexadecimal binary primitive value.
    HexBinary(XsdHexBinaryValue),
    /// A base64 binary primitive value.
    Base64Binary(XsdBase64BinaryValue),
    /// An anyURI character value, without URI syntax or network processing.
    AnyUri(XsdAnyUriValue),
    /// A seven-property local calendar value, not a normalized timeline key.
    Calendar(XsdCalendarValue),
    /// Exact months and decimal seconds, without general-duration total order.
    Duration(XsdDurationValue),
}
impl XsdValue {
    pub(super) fn lexical(&self) -> &str {
        match self {
            Self::Numeric(v) => v.lexical(),
            Self::String(v) => v.lexical(),
            Self::Boolean(v) => v.lexical(),
            Self::HexBinary(v) => v.lexical(),
            Self::Base64Binary(v) => v.lexical(),
            Self::AnyUri(v) => v.lexical(),
            Self::Calendar(v) => v.lexical(),
            Self::Duration(v) => v.lexical(),
        }
    }
}
/// Checked selected datatype, original lexical provenance and typed represented value.
///
/// Construction is through [`XsdDatatype::interpret`], so the selector cannot
/// be paired with a caller-injected inconsistent payload. This result supplies
/// no blanket Eq/Hash, normalized comparison, preset or default-map expansion.
///
/// Checked Serde carries only full datatype IRI and original lexical input,
/// recomputing the result. The outer decoder owns pre-callback allocation
/// limits and strict framing/EOF; generic Deserialize cannot reject arbitrary
/// unconsumed suffix bytes in a non-self-describing stream.
#[derive(Clone, Debug)]
pub struct XsdInterpretation {
    pub(super) datatype: XsdDatatype,
    pub(super) value: XsdValue,
}
impl XsdInterpretation {
    /// The exact selected datatype, including narrower derived selectors.
    #[must_use]
    pub const fn datatype(&self) -> XsdDatatype {
        self.datatype
    }
    /// Unchanged original lexical input.
    #[must_use]
    pub fn lexical(&self) -> &str {
        self.value.lexical()
    }
    /// The represented typed value; consult that family's identity contract.
    #[must_use]
    pub const fn value(&self) -> &XsdValue {
        &self.value
    }
}
