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
            Self::Decimal => {
                XsdValue::Numeric(XsdNumericInterpretation::parse(N::Decimal, lexical)?)
            }
            Self::Integer => {
                XsdValue::Numeric(XsdNumericInterpretation::parse(N::Integer, lexical)?)
            }
            Self::Float => XsdValue::Numeric(XsdNumericInterpretation::parse(N::Float, lexical)?),
            Self::Double => XsdValue::Numeric(XsdNumericInterpretation::parse(N::Double, lexical)?),
            Self::NonPositiveInteger => XsdValue::Numeric(XsdNumericInterpretation::parse(
                N::NonPositiveInteger,
                lexical,
            )?),
            Self::NegativeInteger => XsdValue::Numeric(XsdNumericInterpretation::parse(
                N::NegativeInteger,
                lexical,
            )?),
            Self::Long => XsdValue::Numeric(XsdNumericInterpretation::parse(N::Long, lexical)?),
            Self::Int => XsdValue::Numeric(XsdNumericInterpretation::parse(N::Int, lexical)?),
            Self::Short => XsdValue::Numeric(XsdNumericInterpretation::parse(N::Short, lexical)?),
            Self::Byte => XsdValue::Numeric(XsdNumericInterpretation::parse(N::Byte, lexical)?),
            Self::NonNegativeInteger => XsdValue::Numeric(XsdNumericInterpretation::parse(
                N::NonNegativeInteger,
                lexical,
            )?),
            Self::UnsignedLong => {
                XsdValue::Numeric(XsdNumericInterpretation::parse(N::UnsignedLong, lexical)?)
            }
            Self::UnsignedInt => {
                XsdValue::Numeric(XsdNumericInterpretation::parse(N::UnsignedInt, lexical)?)
            }
            Self::UnsignedShort => {
                XsdValue::Numeric(XsdNumericInterpretation::parse(N::UnsignedShort, lexical)?)
            }
            Self::UnsignedByte => {
                XsdValue::Numeric(XsdNumericInterpretation::parse(N::UnsignedByte, lexical)?)
            }
            Self::PositiveInteger => XsdValue::Numeric(XsdNumericInterpretation::parse(
                N::PositiveInteger,
                lexical,
            )?),
            Self::String => XsdValue::String(
                S::String
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::String)?,
            ),
            Self::NormalizedString => XsdValue::String(
                S::NormalizedString
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::String)?,
            ),
            Self::Token => XsdValue::String(
                S::Token
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::String)?,
            ),
            Self::Language => XsdValue::String(
                S::Language
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::String)?,
            ),
            Self::Name => XsdValue::String(
                S::Name
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::String)?,
            ),
            Self::NcName => XsdValue::String(
                S::NcName
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::String)?,
            ),
            Self::NmToken => XsdValue::String(
                S::NmToken
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::String)?,
            ),
            Self::DateTime => XsdValue::Calendar(
                C::DateTime
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::Calendar)?,
            ),
            Self::DateTimeStamp => XsdValue::Calendar(
                C::DateTimeStamp
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::Calendar)?,
            ),
            Self::Date => XsdValue::Calendar(
                C::Date
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::Calendar)?,
            ),
            Self::Time => XsdValue::Calendar(
                C::Time
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::Calendar)?,
            ),
            Self::GYear => XsdValue::Calendar(
                C::GYear
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::Calendar)?,
            ),
            Self::GYearMonth => XsdValue::Calendar(
                C::GYearMonth
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::Calendar)?,
            ),
            Self::GMonth => XsdValue::Calendar(
                C::GMonth
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::Calendar)?,
            ),
            Self::GDay => XsdValue::Calendar(
                C::GDay
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::Calendar)?,
            ),
            Self::GMonthDay => XsdValue::Calendar(
                C::GMonthDay
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::Calendar)?,
            ),
            Self::Duration => XsdValue::Duration(
                D::Duration
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::Duration)?,
            ),
            Self::YearMonthDuration => XsdValue::Duration(
                D::YearMonthDuration
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::Duration)?,
            ),
            Self::DayTimeDuration => XsdValue::Duration(
                D::DayTimeDuration
                    .parse_lexical(lexical)
                    .map_err(XsdInterpretationError::Duration)?,
            ),
            Self::Boolean => XsdValue::Boolean(
                XsdBooleanValue::parse_lexical(lexical).map_err(XsdInterpretationError::Boolean)?,
            ),
            Self::HexBinary => XsdValue::HexBinary(
                XsdHexBinaryValue::parse_lexical(lexical)
                    .map_err(XsdInterpretationError::Binary)?,
            ),
            Self::Base64Binary => XsdValue::Base64Binary(
                XsdBase64BinaryValue::parse_lexical(lexical)
                    .map_err(XsdInterpretationError::Binary)?,
            ),
            Self::AnyUri => XsdValue::AnyUri(
                XsdAnyUriValue::parse_lexical(lexical).map_err(XsdInterpretationError::AnyUri)?,
            ),
        };
        Ok(XsdInterpretation {
            datatype: self,
            value,
        })
    }
}
