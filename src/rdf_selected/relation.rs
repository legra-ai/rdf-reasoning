//! Exact XSD 1.1 value-space relations between selectable datatypes.
use super::RdfSelectedDatatype;
use crate::{Rdf12Datatype, XsdDatatype as X};

/// The primitive value space containing every value of a selectable datatype.
///
/// XSD 1.1 primitive value spaces are pairwise disjoint, even where their
/// abstractions look alike (`hexBinary` and `base64Binary` octets, `string` and
/// `anyURI` characters). Derived datatypes share their primitive's values:
/// `"1"^^xsd:byte` and `"1.0"^^xsd:decimal` denote one value. `rdf:XMLLiteral`
/// and `rdf:JSON` values are disjoint from every XSD space and from the
/// language-tagged spaces of the mandatory map. Only [`Self::PlainLiteral`] overlaps
/// another space: it contains [`Self::String`].
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "kebab-case")]
pub enum RdfValueSpace {
    /// Exact decimals, including every integer-derived value.
    Decimal,
    /// IEEE binary32 values.
    Float,
    /// IEEE binary64 values.
    Double,
    /// Character strings, shared by `xsd:string` and its derived datatypes.
    String,
    /// The two truth values.
    Boolean,
    /// Octet sequences of `xsd:hexBinary`.
    HexBinary,
    /// Octet sequences of `xsd:base64Binary`.
    Base64Binary,
    /// Character sequences of `xsd:anyURI`.
    AnyUri,
    /// Months and seconds, shared by `xsd:duration` and its derived datatypes.
    Duration,
    /// Seven-property `dateTime` values, shared with `dateTimeStamp`.
    DateTime,
    /// `date` values.
    Date,
    /// `time` values.
    Time,
    /// `gYear` values.
    GYear,
    /// `gYearMonth` values.
    GYearMonth,
    /// `gMonth` values.
    GMonth,
    /// `gMonthDay` values.
    GMonthDay,
    /// `gDay` values.
    GDay,
    /// Normalized DOM fragments of `rdf:XMLLiteral`.
    XmlLiteral,
    /// RDF 1.2 JSON values of `rdf:JSON`.
    Json,
    /// Strings, and strings with a language tag. Of a value, that it has a tag:
    /// one without is in [`Self::String`].
    PlainLiteral,
}

// Inclusive integer bounds; `None` is unbounded.
pub(super) type Bounds = (Option<i128>, Option<i128>);

impl RdfSelectedDatatype {
    /// The primitive value space of this datatype.
    #[must_use]
    pub const fn value_space(self) -> RdfValueSpace {
        use RdfValueSpace as S;
        match self {
            Self::XmlLiteral => S::XmlLiteral,
            Self::Json => S::Json,
            Self::PlainLiteral => S::PlainLiteral,
            Self::Xsd(datatype) => match datatype {
                X::Float => S::Float,
                X::Double => S::Double,
                X::String
                | X::NormalizedString
                | X::Token
                | X::Language
                | X::Name
                | X::NcName
                | X::NmToken => S::String,
                X::Boolean => S::Boolean,
                X::HexBinary => S::HexBinary,
                X::Base64Binary => S::Base64Binary,
                X::AnyUri => S::AnyUri,
                X::Duration | X::YearMonthDuration | X::DayTimeDuration => S::Duration,
                X::DateTime | X::DateTimeStamp => S::DateTime,
                X::Date => S::Date,
                X::Time => S::Time,
                X::GYear => S::GYear,
                X::GYearMonth => S::GYearMonth,
                X::GMonth => S::GMonth,
                X::GMonthDay => S::GMonthDay,
                X::GDay => S::GDay,
                _ => S::Decimal,
            },
        }
    }

    /// Integer bounds of `xsd:integer` and its derived datatypes.
    pub(super) const fn integer_bounds(self) -> Option<Bounds> {
        const LONG: i128 = i64::MAX as i128;
        let Self::Xsd(datatype) = self else {
            return None;
        };
        Some(match datatype {
            X::Integer => (None, None),
            X::NonPositiveInteger => (None, Some(0)),
            X::NegativeInteger => (None, Some(-1)),
            X::Long => (Some(-LONG - 1), Some(LONG)),
            X::Int => (Some(i32::MIN as i128), Some(i32::MAX as i128)),
            X::Short => (Some(i16::MIN as i128), Some(i16::MAX as i128)),
            X::Byte => (Some(i8::MIN as i128), Some(i8::MAX as i128)),
            X::NonNegativeInteger => (Some(0), None),
            X::UnsignedLong => (Some(0), Some(u64::MAX as i128)),
            X::UnsignedInt => (Some(0), Some(u32::MAX as i128)),
            X::UnsignedShort => (Some(0), Some(u16::MAX as i128)),
            X::UnsignedByte => (Some(0), Some(u8::MAX as i128)),
            X::PositiveInteger => (Some(1), None),
            _ => return None,
        })
    }

    /// Whether no value belongs to both datatypes.
    ///
    /// Distinct primitive spaces are disjoint. Within the decimal space, integer
    /// datatypes are disjoint exactly when their bounds do not overlap (for
    /// example `negativeInteger` and `nonNegativeInteger`). Derived string,
    /// duration and dateTime datatypes always share a value with their siblings
    /// (`yearMonthDuration` and `dayTimeDuration` share the zero duration).
    #[must_use]
    pub fn is_disjoint_from(self, other: Self) -> bool {
        if self.value_space() != other.value_space() {
            return !(self.has_strings() && other.has_strings());
        }
        match (self.integer_bounds(), other.integer_bounds()) {
            (Some((a_min, a_max)), Some((b_min, b_max))) => {
                Self::below(a_max, b_min) || Self::below(b_max, a_min)
            }
            _ => false,
        }
    }

    /// Whether no value belongs to both this and a mandatory datatype.
    ///
    /// The string-derived datatypes share values with `xsd:string`, and
    /// `rdf:PlainLiteral` with both `xsd:string` and `rdf:langString`. It has no
    /// strings with a base direction, which are not among its values.
    #[must_use]
    pub fn is_disjoint_from_default(self, datatype: Rdf12Datatype) -> bool {
        match datatype {
            Rdf12Datatype::String => !self.has_strings(),
            Rdf12Datatype::LangString => self != Self::PlainLiteral,
            Rdf12Datatype::DirLangString => true,
        }
    }

    /// Whether some value is a string without a language tag.
    const fn has_strings(self) -> bool {
        matches!(
            self.value_space(),
            RdfValueSpace::String | RdfValueSpace::PlainLiteral
        )
    }

    /// Whether every value of this datatype is a value of `other`.
    ///
    /// Exact for the XSD 1.1 derivation hierarchy and integer bounds, including
    /// `language` ⊆ `NCName` ⊆ `Name` ⊆ `NMTOKEN` ⊆ `token`, which follow from
    /// their lexical patterns. Unrelated datatypes are never reported as subsets.
    #[must_use]
    pub fn is_subset_of(self, other: Self) -> bool {
        if self == other {
            return true;
        }
        if self.value_space() != other.value_space() {
            return other == Self::PlainLiteral && self.has_strings();
        }
        if let (Some((a_min, a_max)), Some((b_min, b_max))) =
            (self.integer_bounds(), other.integer_bounds())
        {
            return Self::at_least(a_min, b_min) && Self::at_most(a_max, b_max);
        }
        let (Self::Xsd(a), Self::Xsd(b)) = (self, other) else {
            return false;
        };
        match b {
            X::Decimal | X::Duration | X::DateTime | X::String => true,
            X::NormalizedString => a != X::String,
            X::Token => !matches!(a, X::String | X::NormalizedString),
            X::NmToken => matches!(a, X::Name | X::NcName | X::Language),
            X::Name => matches!(a, X::NcName | X::Language),
            X::NcName => a == X::Language,
            _ => false,
        }
    }

    /// Whether every value of this datatype is a value of a mandatory datatype.
    #[must_use]
    pub fn is_subset_of_default(self, datatype: Rdf12Datatype) -> bool {
        datatype == Rdf12Datatype::String && self.value_space() == RdfValueSpace::String
    }

    // `a < b` for an upper bound `a` and a lower bound `b`.
    fn below(a: Option<i128>, b: Option<i128>) -> bool {
        matches!((a, b), (Some(a), Some(b)) if a < b)
    }
    // Lower bound `a` is at least lower bound `b`.
    pub(super) fn at_least(a: Option<i128>, b: Option<i128>) -> bool {
        match (a, b) {
            (_, None) => true,
            (None, Some(_)) => false,
            (Some(a), Some(b)) => a >= b,
        }
    }
    // Upper bound `a` is at most upper bound `b`.
    pub(super) fn at_most(a: Option<i128>, b: Option<i128>) -> bool {
        match (a, b) {
            (_, None) => true,
            (None, Some(_)) => false,
            (Some(a), Some(b)) => a <= b,
        }
    }
}
