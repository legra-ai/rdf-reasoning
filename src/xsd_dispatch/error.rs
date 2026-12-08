//! Interpretation refusals retain their selected family and resource distinction.
use crate::{
    NumericLexicalError, XsdAnyUriError, XsdBinaryError, XsdBooleanError, XsdCalendarError,
    XsdDurationError, XsdStringError,
};
use std::{error::Error, fmt};
/// A requested IRI is outside the explicitly selected optional 39-XSD component.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UnsupportedXsdDatatype;
impl fmt::Display for UnsupportedXsdDatatype {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("unsupported optional XSD datatype IRI")
    }
}
impl Error for UnsupportedXsdDatatype {}
/// No partial interpreted value is returned after a refusal.
///
/// Representation/resource limits are not proof that a literal is ill-typed.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum XsdInterpretationError {
    /// Original UTF-8 input exceeds the fixed 1 MiB dispatcher cap, before delegation.
    InputTooLarge,
    /// The selected numeric mapper refused the lexical form, range or representation.
    Numeric(NumericLexicalError),
    /// The selected string-family mapper refused the input.
    String(XsdStringError),
    /// The boolean mapper refused the input.
    Boolean(XsdBooleanError),
    /// The selected binary mapper refused the input.
    Binary(XsdBinaryError),
    /// The anyURI character mapper refused the input.
    AnyUri(XsdAnyUriError),
    /// The selected calendar mapper refused the input or exact representation.
    Calendar(XsdCalendarError),
    /// The selected duration mapper refused the input or numeric budget.
    Duration(XsdDurationError),
}
impl fmt::Display for XsdInterpretationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InputTooLarge => f.write_str("optional XSD input byte limit exceeded"),
            Self::Numeric(e) => write!(f, "XSD numeric mapping: {e}"),
            Self::String(e) => write!(f, "XSD string mapping: {e}"),
            Self::Boolean(e) => write!(f, "XSD boolean mapping: {e}"),
            Self::Binary(e) => write!(f, "XSD binary mapping: {e}"),
            Self::AnyUri(e) => write!(f, "XSD anyURI mapping: {e}"),
            Self::Calendar(e) => write!(f, "XSD calendar mapping: {e}"),
            Self::Duration(e) => write!(f, "XSD duration mapping: {e}"),
        }
    }
}
impl Error for XsdInterpretationError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InputTooLarge => None,
            Self::Numeric(e) => Some(e),
            Self::String(e) => Some(e),
            Self::Boolean(e) => Some(e),
            Self::Binary(e) => Some(e),
            Self::AnyUri(e) => Some(e),
            Self::Calendar(e) => Some(e),
            Self::Duration(e) => Some(e),
        }
    }
}
