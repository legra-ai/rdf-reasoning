//! Optional strict39-XSD dispatch over shared mapping implementations.
mod error;
mod selector;
mod value;
mod wire;
use crate::{
    OwlNumericDatatype as N, XsdAnyUriValue, XsdBase64BinaryValue, XsdBooleanValue,
    XsdCalendarDatatype as C, XsdDurationDatatype as D, XsdHexBinaryValue, XsdStringDatatype as S,
};
pub use error::{UnsupportedXsdDatatype, XsdInterpretationError};
pub use selector::XsdDatatype;
use value::{OwnedNumeric, OwnedValue};
pub use value::{XsdInterpretation, XsdNumericInterpretation, XsdValue};
/// Maximum original UTF-8 bytes before any dispatcher-owned copy or helper delegation.
pub const XSD_INTERPRETATION_MAX_BYTES: usize = 1_048_576;
impl XsdDatatype {
    /// Interpret raw input with the explicitly selected optional XSD mapping.
    ///
    /// This operation does not recognize arbitrary graph datatypes, expand a
    /// default D-map, normalize RDF term identity, or enable a reasoning preset.
    /// # Errors
    /// Oversized input fails before copying/delegation; family refusals retain
    /// lexical/range/resource distinctions and return no partial result.
    pub fn interpret(self, lexical: &str) -> Result<XsdInterpretation, XsdInterpretationError> {
        if lexical.len() > XSD_INTERPRETATION_MAX_BYTES {
            return Err(XsdInterpretationError::InputTooLarge);
        }
        let value = match self {
            Self::Decimal => OwnedValue::Numeric(OwnedNumeric::parse(N::Decimal, lexical)?),
            Self::Integer => OwnedValue::Numeric(OwnedNumeric::parse(N::Integer, lexical)?),
            Self::Float => OwnedValue::Numeric(OwnedNumeric::parse(N::Float, lexical)?),
            Self::Double => OwnedValue::Numeric(OwnedNumeric::parse(N::Double, lexical)?),
            Self::NonPositiveInteger => {
                OwnedValue::Numeric(OwnedNumeric::parse(N::NonPositiveInteger, lexical)?)
            }
            Self::NegativeInteger => {
                OwnedValue::Numeric(OwnedNumeric::parse(N::NegativeInteger, lexical)?)
            }
            Self::Long => OwnedValue::Numeric(OwnedNumeric::parse(N::Long, lexical)?),
            Self::Int => OwnedValue::Numeric(OwnedNumeric::parse(N::Int, lexical)?),
            Self::Short => OwnedValue::Numeric(OwnedNumeric::parse(N::Short, lexical)?),
            Self::Byte => OwnedValue::Numeric(OwnedNumeric::parse(N::Byte, lexical)?),
            Self::NonNegativeInteger => {
                OwnedValue::Numeric(OwnedNumeric::parse(N::NonNegativeInteger, lexical)?)
            }
            Self::UnsignedLong => {
                OwnedValue::Numeric(OwnedNumeric::parse(N::UnsignedLong, lexical)?)
            }
            Self::UnsignedInt => OwnedValue::Numeric(OwnedNumeric::parse(N::UnsignedInt, lexical)?),
            Self::UnsignedShort => {
                OwnedValue::Numeric(OwnedNumeric::parse(N::UnsignedShort, lexical)?)
            }
            Self::UnsignedByte => {
                OwnedValue::Numeric(OwnedNumeric::parse(N::UnsignedByte, lexical)?)
            }
            Self::PositiveInteger => {
                OwnedValue::Numeric(OwnedNumeric::parse(N::PositiveInteger, lexical)?)
            }
            Self::String => OwnedValue::String(
                S::String
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::String)?,
            ),
            Self::NormalizedString => OwnedValue::String(
                S::NormalizedString
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::String)?,
            ),
            Self::Token => OwnedValue::String(
                S::Token
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::String)?,
            ),
            Self::Language => OwnedValue::String(
                S::Language
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::String)?,
            ),
            Self::Name => OwnedValue::String(
                S::Name
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::String)?,
            ),
            Self::NcName => OwnedValue::String(
                S::NcName
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::String)?,
            ),
            Self::NmToken => OwnedValue::String(
                S::NmToken
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::String)?,
            ),
            Self::DateTime => OwnedValue::Calendar(
                C::DateTime
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::Calendar)?,
            ),
            Self::DateTimeStamp => OwnedValue::Calendar(
                C::DateTimeStamp
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::Calendar)?,
            ),
            Self::Date => OwnedValue::Calendar(
                C::Date
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::Calendar)?,
            ),
            Self::Time => OwnedValue::Calendar(
                C::Time
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::Calendar)?,
            ),
            Self::GYear => OwnedValue::Calendar(
                C::GYear
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::Calendar)?,
            ),
            Self::GYearMonth => OwnedValue::Calendar(
                C::GYearMonth
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::Calendar)?,
            ),
            Self::GMonth => OwnedValue::Calendar(
                C::GMonth
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::Calendar)?,
            ),
            Self::GDay => OwnedValue::Calendar(
                C::GDay
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::Calendar)?,
            ),
            Self::GMonthDay => OwnedValue::Calendar(
                C::GMonthDay
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::Calendar)?,
            ),
            Self::Duration => OwnedValue::Duration(
                D::Duration
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::Duration)?,
            ),
            Self::YearMonthDuration => OwnedValue::Duration(
                D::YearMonthDuration
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::Duration)?,
            ),
            Self::DayTimeDuration => OwnedValue::Duration(
                D::DayTimeDuration
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::Duration)?,
            ),
            Self::Boolean => OwnedValue::Boolean(
                XsdBooleanValue::parse_lexical(lexical).map_err(XsdInterpretationError::Boolean)?,
            ),
            Self::HexBinary => OwnedValue::HexBinary(
                XsdHexBinaryValue::parse_lexical(lexical)
                    .map_err(XsdInterpretationError::Binary)?,
            ),
            Self::Base64Binary => OwnedValue::Base64Binary(
                XsdBase64BinaryValue::parse_lexical(lexical)
                    .map_err(XsdInterpretationError::Binary)?,
            ),
            Self::AnyUri => OwnedValue::AnyUri(
                XsdAnyUriValue::parse_lexical(lexical).map_err(XsdInterpretationError::AnyUri)?,
            ),
        };
        Ok(XsdInterpretation {
            datatype: self,
            value,
        })
    }
}
