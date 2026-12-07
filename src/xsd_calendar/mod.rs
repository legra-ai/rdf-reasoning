//! Checked local calendar identities, separate from timeline equality.
mod lexical;
use crate::ExactNumber;
use lexical::Lexical;
use num_bigint::BigInt;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::hash::{Hash, Hasher};

/// Maximum original UTF-8 bytes in one calendar lexical input.
pub const XSD_CALENDAR_MAX_BYTES: usize = 1_048_576;

/// An explicitly selected XSD calendar lexical grammar.
///
/// Serde selector names are `date-time`, `date-time-stamp`, `date`, `time`,
/// `g-year`, `g-year-month`, `g-month`, `g-day`, and `g-month-day`;
/// these transport identifiers are not datatype IRIs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum XsdCalendarDatatype {
    /// Calendar date and local clock, with optional timezone.
    DateTime,
    /// The dateTime subset requiring a timezone.
    DateTimeStamp,
    /// Calendar date, with optional timezone and no clock fields.
    Date,
    /// Local clock, with optional timezone and no date fields.
    Time,
    /// Calendar year, with other date and clock properties absent.
    GYear,
    /// Calendar year and month, with day and clock properties absent.
    GYearMonth,
    /// Recurring month, with year, day and clock properties absent.
    GMonth,
    /// Recurring day of month, with year, month and clock properties absent.
    GDay,
    /// Recurring month and day, with year and clock properties absent.
    GMonthDay,
}

/// A calendar lexical or representation refusal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum XsdCalendarError {
    /// Raw input violates the selected lexical grammar or Gregorian constraints.
    InvalidLexical,
    /// Input exceeds [`XSD_CALENDAR_MAX_BYTES`], before parsing or copying.
    InputTooLarge,
    /// An exact numeric normalization exceeds its representation limits.
    RepresentationLimit,
}
impl fmt::Display for XsdCalendarError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidLexical => "invalid XSD calendar lexical form",
            Self::InputTooLarge => "XSD calendar input byte limit exceeded",
            Self::RepresentationLimit => "exact calendar representation limit exceeded",
        })
    }
}
impl std::error::Error for XsdCalendarError {}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct DateFields {
    // bounded: one arbitrary year from a capped lexical value.
    year: Option<BigInt>,
    month: Option<u8>,
    day: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Fields {
    // bounded: one arbitrary year derived from the capped lexical input.
    date: Option<DateFields>,
    time: Option<(u8, u8, ExactNumber)>,
    timezone: Option<i16>,
}

/// An opaque calendar value preserving local properties and timezone identity.
///
/// Equality/hash compare normalized local fields and optional offset, excluding
/// source spelling and the derived dateTimeStamp selector. Equal instants with
/// different offsets need not be identical. No default timezone or ordering is
/// imposed. Checked JSON/Postcard transport retains the selector and spelling.
#[derive(Debug, Clone)]
pub struct XsdCalendarValue {
    datatype: XsdCalendarDatatype,
    // bounded: at most XSD_CALENDAR_MAX_BYTES original UTF-8 bytes.
    lexical: String,
    fields: Fields,
}

impl XsdCalendarDatatype {
    /// Interpret the unmodified lexical string without schema preprocessing.
    ///
    /// # Errors
    /// Returns lexical, input-byte-budget or exact-representation errors.
    pub fn parse_lexical(self, lexical: &str) -> Result<XsdCalendarValue, XsdCalendarError> {
        if lexical.len() > XSD_CALENDAR_MAX_BYTES {
            return Err(XsdCalendarError::InputTooLarge);
        }
        let fields = Lexical::parse(lexical, self)?;
        Ok(XsdCalendarValue {
            datatype: self,
            lexical: lexical.to_owned(),
            fields,
        })
    }
}

impl XsdCalendarValue {
    /// Selected lexical grammar; dateTimeStamp shares the dateTime value domain.
    #[must_use]
    pub fn datatype(&self) -> XsdCalendarDatatype {
        self.datatype
    }

    /// The unchanged original RDF lexical spelling.
    #[must_use]
    pub fn lexical(&self) -> &str {
        &self.lexical
    }
}

impl PartialEq for XsdCalendarValue {
    fn eq(&self, other: &Self) -> bool {
        self.fields == other.fields
    }
}
impl Eq for XsdCalendarValue {}
impl Hash for XsdCalendarValue {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.fields.hash(state);
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CalendarWire {
    datatype: XsdCalendarDatatype,
    lexical: String,
}
impl Serialize for XsdCalendarValue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // bounded: one already-capped lexical value, serialized without a clone.
        #[derive(Serialize)]
        struct Wire<'a> {
            datatype: XsdCalendarDatatype,
            lexical: &'a str,
        }
        Wire {
            datatype: self.datatype,
            lexical: &self.lexical,
        }
        .serialize(serializer)
    }
}
impl<'de> Deserialize<'de> for XsdCalendarValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let wire = CalendarWire::deserialize(deserializer)?;
        wire.datatype
            .parse_lexical(&wire.lexical)
            .map_err(serde::de::Error::custom)
    }
}
