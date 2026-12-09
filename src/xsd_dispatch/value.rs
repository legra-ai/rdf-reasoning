//! Typed represented values retain provenance without inventing union equality.
use super::{XsdDatatype, XsdInterpretationError};
use crate::{
    OwlNumericDatatype, OwlNumericValue, XsdAnyUriValue, XsdBase64BinaryValue, XsdBooleanValue,
    XsdCalendarValue, XsdDurationValue, XsdHexBinaryValue, XsdStringValue,
};
/// A numeric interpretation retaining exact source spelling separately from value identity.
#[derive(Clone, Debug)]
pub(super) struct OwnedNumeric {
    // bounded: the dispatcher checks its fixed 1 MiB input cap before this copy.
    lexical: String,
    value: OwlNumericValue,
}
impl OwnedNumeric {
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
pub(super) enum OwnedValue {
    /// Numeric identity and original spelling.
    Numeric(OwnedNumeric),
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
impl OwnedValue {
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
    pub(super) value: OwnedValue,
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
    pub fn value(&self) -> XsdValue<'_> {
        self.value.view()
    }
}

/// Borrowed numeric provenance and identity from a checked interpretation.
#[derive(Clone, Copy, Debug)]
pub struct XsdNumericInterpretation<'a> {
    lexical: &'a str,
    value: &'a OwlNumericValue,
}
impl<'a> XsdNumericInterpretation<'a> {
    /// Original lexical spelling.
    #[must_use]
    pub const fn lexical(self) -> &'a str {
        self.lexical
    }
    /// Represented numeric identity, not arithmetic equality.
    #[must_use]
    pub const fn value(self) -> &'a OwlNumericValue {
        self.value
    }
}
/// Borrowed family view; owned checked transport belongs to [`XsdInterpretation`].
/// No independent owned payload or blanket semantic equality is exposed.
///
/// ```compile_fail
/// use rdf_reasoning::{XsdDatatype, XsdValue};
/// let view: XsdValue<'_>;
/// {
///     let owner = XsdDatatype::Integer.interpret("1").unwrap();
///     view = owner.value();
/// }
/// assert!(matches!(view, XsdValue::Numeric(_)));
/// ```
#[derive(Clone, Copy, Debug)]
pub enum XsdValue<'a> {
    /// Numeric identity and source spelling.
    Numeric(XsdNumericInterpretation<'a>),
    /// String-derived mapping.
    String(&'a XsdStringValue),
    /// Boolean mapping.
    Boolean(&'a XsdBooleanValue),
    /// Hexadecimal bytes.
    HexBinary(&'a XsdHexBinaryValue),
    /// Base64 bytes.
    Base64Binary(&'a XsdBase64BinaryValue),
    /// AnyURI character value.
    AnyUri(&'a XsdAnyUriValue),
    /// Local calendar properties, not normalized comparison.
    Calendar(&'a XsdCalendarValue),
    /// Exact months and seconds.
    Duration(&'a XsdDurationValue),
}
impl OwnedValue {
    fn view(&self) -> XsdValue<'_> {
        match self {
            Self::Numeric(v) => XsdValue::Numeric(XsdNumericInterpretation {
                lexical: v.lexical(),
                value: v.value(),
            }),
            Self::String(v) => XsdValue::String(v),
            Self::Boolean(v) => XsdValue::Boolean(v),
            Self::HexBinary(v) => XsdValue::HexBinary(v),
            Self::Base64Binary(v) => XsdValue::Base64Binary(v),
            Self::AnyUri(v) => XsdValue::AnyUri(v),
            Self::Calendar(v) => XsdValue::Calendar(v),
            Self::Duration(v) => XsdValue::Duration(v),
        }
    }
}
