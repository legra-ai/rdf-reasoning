//! Value identities of selectable datatypes, compared within one primitive space.
use super::{
    RdfMappedDatatype, RdfSelectedDatatype, RdfValueSpace, language_string::LanguageString,
};
use crate::{
    Rdf12Datatype, RdfJsonError, RdfJsonValue, RdfXmlLiteralError, RdfXmlLiteralValue,
    XsdAnyUriValue, XsdBase64BinaryValue, XsdBooleanValue, XsdCalendarDatatype as C,
    XsdCalendarValue, XsdDatatype as X, XsdDurationDatatype as D, XsdDurationValue,
    XsdHexBinaryValue, XsdInterpretationError, XsdNumericDatatype, XsdStringDatatype as S,
    XsdStringValue,
};
use std::{error::Error, fmt};
use xsd_datatypes::{ExactNumber, XsdNumericValue};

/// A lexical-to-value refusal; only [`Self::is_ill_typed`] errors make a literal ill-typed.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum RdfSelectedValueError {
    /// The shared XSD mapping refused the lexical form, range or a resource bound.
    Xsd(XsdInterpretationError),
    /// The XMLLiteral mapping refused the content or a resource bound.
    XmlLiteral(RdfXmlLiteralError),
    /// The JSON mapping refused the content or a resource bound.
    Json(RdfJsonError),
    /// Text of `rdf:PlainLiteral` does not end in `@` with a language tag or nothing
    /// after it, or a language tag is malformed.
    LanguageTag,
}
impl RdfSelectedValueError {
    /// Whether the lexical form is outside the lexical space, so the literal is ill-typed.
    ///
    /// Input-size, depth, node-count and representation refusals are resource
    /// limits of this implementation and never establish ill-typedness.
    #[must_use]
    pub const fn is_ill_typed(self) -> bool {
        use crate::{
            NumericLexicalError as N, XsdAnyUriError as U, XsdBinaryError as B,
            XsdBooleanError as O, XsdCalendarError as Ca, XsdDurationError as Du,
            XsdInterpretationError as I, XsdStringError as St,
        };
        match self {
            Self::Xsd(error) => matches!(
                error,
                I::Numeric(N::InvalidLexicalForm | N::OutOfRange)
                    | I::String(St::InvalidLexical)
                    | I::Boolean(O::InvalidLexical)
                    | I::Binary(B::InvalidLexical)
                    | I::AnyUri(U::InvalidLexical)
                    | I::Calendar(Ca::InvalidLexical)
                    | I::Duration(Du::InvalidLexical)
            ),
            Self::XmlLiteral(error) => matches!(error, RdfXmlLiteralError::InvalidLexical),
            Self::Json(error) => matches!(error, RdfJsonError::InvalidLexical),
            Self::LanguageTag => true,
        }
    }
}
impl fmt::Display for RdfSelectedValueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Xsd(error) => error.fmt(f),
            Self::XmlLiteral(error) => error.fmt(f),
            Self::Json(error) => error.fmt(f),
            Self::LanguageTag => f.write_str("missing or malformed language tag"),
        }
    }
}
impl Error for RdfSelectedValueError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Xsd(error) => Some(error),
            Self::XmlLiteral(error) => Some(error),
            Self::Json(error) => Some(error),
            Self::LanguageTag => None,
        }
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
enum Inner {
    Numeric(XsdNumericValue),
    String(XsdStringValue),
    Boolean(XsdBooleanValue),
    HexBinary(XsdHexBinaryValue),
    Base64Binary(XsdBase64BinaryValue),
    AnyUri(XsdAnyUriValue),
    // The primitive space separates calendar kinds whose local fields coincide.
    Calendar(RdfValueSpace, XsdCalendarValue),
    Duration(XsdDurationValue),
    XmlLiteral(RdfXmlLiteralValue),
    Json(RdfJsonValue),
    LanguageString(LanguageString),
}

/// The value a valid literal of a selectable datatype denotes.
///
/// Equality and hashing are XSD 1.1 value identity within one primitive space;
/// values of distinct primitive spaces are never equal. Derived datatypes share
/// their primitive's identities: `"01"^^xsd:byte` equals `"1"^^xsd:integer`,
/// `"P1Y"^^xsd:yearMonthDuration` equals `"P12M"^^xsd:duration` and
/// `"a"^^xsd:token` equals `"a"^^xsd:string`. `"a@"^^rdf:PlainLiteral` equals the
/// latter too, and `"a@en"^^rdf:PlainLiteral` equals `"a"@en`, in which the case of
/// the tag does not matter. Calendar identity keeps the
/// timezone offset: `12:00:00Z` and `13:00:00+01:00` are equal instants but not
/// identical values, and a value without a timezone is never identical to one
/// with a timezone. Float and double keep signed zeros and one NaN each.
/// Lexical spelling and RDF term identity are not part of the value.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct RdfSelectedValue(Inner);

impl RdfSelectedDatatype {
    /// Apply this datatype's lexical-to-value mapping to one complete lexical form.
    ///
    /// # Errors
    /// [`RdfSelectedValueError::is_ill_typed`] distinguishes ill-typed lexical
    /// forms from resource refusals, which never establish ill-typedness.
    pub fn interpret(self, lexical: &str) -> Result<RdfSelectedValue, RdfSelectedValueError> {
        let xsd = RdfSelectedValueError::Xsd;
        let inner = match self {
            Self::XmlLiteral => RdfXmlLiteralValue::parse_lexical(lexical)
                .map(Inner::XmlLiteral)
                .map_err(RdfSelectedValueError::XmlLiteral)?,
            Self::Json => RdfJsonValue::parse_lexical(lexical)
                .map(Inner::Json)
                .map_err(RdfSelectedValueError::Json)?,
            Self::PlainLiteral => return RdfSelectedValue::interpret_plain(lexical),
            Self::Xsd(datatype) => {
                if let Some(numeric) = Self::numeric(datatype) {
                    numeric
                        .parse_lexical(lexical)
                        .map(Inner::Numeric)
                        .map_err(|e| xsd(XsdInterpretationError::Numeric(e)))?
                } else if let Some(string) = Self::string(datatype) {
                    Inner::String(
                        string
                            .parse_lexical(lexical)
                            .map_err(|e| xsd(XsdInterpretationError::String(e)))?,
                    )
                } else if let Some(calendar) = Self::calendar(datatype) {
                    Inner::Calendar(
                        self.value_space(),
                        calendar
                            .parse_lexical(lexical)
                            .map_err(|e| xsd(XsdInterpretationError::Calendar(e)))?,
                    )
                } else if let Some(duration) = Self::duration(datatype) {
                    Inner::Duration(
                        duration
                            .parse_lexical(lexical)
                            .map_err(|e| xsd(XsdInterpretationError::Duration(e)))?,
                    )
                } else {
                    Self::other(datatype, lexical)?
                }
            }
        };
        Ok(RdfSelectedValue(inner))
    }

    fn other(datatype: X, lexical: &str) -> Result<Inner, RdfSelectedValueError> {
        let xsd = RdfSelectedValueError::Xsd;
        Ok(match datatype {
            X::Boolean => Inner::Boolean(
                XsdBooleanValue::parse_lexical(lexical)
                    .map_err(|e| xsd(XsdInterpretationError::Boolean(e)))?,
            ),
            X::HexBinary => Inner::HexBinary(
                XsdHexBinaryValue::parse_lexical(lexical)
                    .map_err(|e| xsd(XsdInterpretationError::Binary(e)))?,
            ),
            X::Base64Binary => Inner::Base64Binary(
                XsdBase64BinaryValue::parse_lexical(lexical)
                    .map_err(|e| xsd(XsdInterpretationError::Binary(e)))?,
            ),
            _ => Inner::AnyUri(
                XsdAnyUriValue::parse_lexical(lexical)
                    .map_err(|e| xsd(XsdInterpretationError::AnyUri(e)))?,
            ),
        })
    }

    pub(super) fn numeric(datatype: X) -> Option<XsdNumericDatatype> {
        XsdNumericDatatype::try_from_iri(datatype.iri()).ok()
    }
    fn string(datatype: X) -> Option<S> {
        S::ALL.into_iter().find(|s| s.iri() == datatype.iri())
    }
    fn duration(datatype: X) -> Option<D> {
        D::ALL.into_iter().find(|d| d.iri() == datatype.iri())
    }
    const fn calendar(datatype: X) -> Option<C> {
        Some(match datatype {
            X::DateTime => C::DateTime,
            X::DateTimeStamp => C::DateTimeStamp,
            X::Date => C::Date,
            X::Time => C::Time,
            X::GYear => C::GYear,
            X::GYearMonth => C::GYearMonth,
            X::GMonth => C::GMonth,
            X::GDay => C::GDay,
            X::GMonthDay => C::GMonthDay,
            _ => return None,
        })
    }
}

impl RdfSelectedValue {
    /// Interpret a literal of the mandatory `xsd:string`, sharing the string space
    /// with the selected string-derived datatypes.
    ///
    /// # Errors
    /// The same lexical and resource distinction as [`RdfSelectedDatatype::interpret`].
    pub fn interpret_string(lexical: &str) -> Result<Self, RdfSelectedValueError> {
        S::String
            .parse_lexical(lexical)
            .map(|value| Self(Inner::String(value)))
            .map_err(|e| RdfSelectedValueError::Xsd(XsdInterpretationError::String(e)))
    }

    /// The value of a literal of the mandatory `rdf:langString`, sharing the space of
    /// `rdf:PlainLiteral`. Text with a base direction has no such value.
    ///
    /// # Errors
    /// The language tag is malformed.
    pub fn interpret_language_string(
        text: &str,
        language: &str,
    ) -> Result<Self, RdfSelectedValueError> {
        LanguageString::try_new(text, language)
            .map(|value| Self(Inner::LanguageString(value)))
            .ok_or(RdfSelectedValueError::LanguageTag)
    }

    // The part after the last `@` is a language tag or empty.
    fn interpret_plain(lexical: &str) -> Result<Self, RdfSelectedValueError> {
        let (text, language) = lexical
            .rsplit_once('@')
            .ok_or(RdfSelectedValueError::LanguageTag)?;
        let string = Self::interpret_string(text)?;
        if language.is_empty() {
            return Ok(string);
        }
        Self::interpret_language_string(text, language)
    }

    /// The primitive value space containing this value.
    #[must_use]
    pub fn value_space(&self) -> RdfValueSpace {
        match &self.0 {
            Inner::Numeric(value) => {
                if value.is_member_of(XsdNumericDatatype::Float) {
                    RdfValueSpace::Float
                } else if value.is_member_of(XsdNumericDatatype::Double) {
                    RdfValueSpace::Double
                } else {
                    RdfValueSpace::Decimal
                }
            }
            Inner::String(_) => RdfValueSpace::String,
            Inner::Boolean(_) => RdfValueSpace::Boolean,
            Inner::HexBinary(_) => RdfValueSpace::HexBinary,
            Inner::Base64Binary(_) => RdfValueSpace::Base64Binary,
            Inner::AnyUri(_) => RdfValueSpace::AnyUri,
            Inner::Calendar(space, _) => *space,
            Inner::Duration(_) => RdfValueSpace::Duration,
            Inner::XmlLiteral(_) => RdfValueSpace::XmlLiteral,
            Inner::Json(_) => RdfValueSpace::Json,
            Inner::LanguageString(_) => RdfValueSpace::PlainLiteral,
        }
    }

    /// Whether this value is in the value space of `datatype`.
    ///
    /// This is value membership, independent of the literal's own datatype:
    /// `"1"^^xsd:integer` is a member of `xsd:byte`, `"PT0S"^^xsd:duration` of
    /// `xsd:yearMonthDuration`, and a timezoned `dateTime` of `dateTimeStamp`.
    #[must_use]
    pub fn is_member_of(&self, datatype: RdfSelectedDatatype) -> bool {
        if datatype == RdfSelectedDatatype::PlainLiteral {
            return Rdf12Datatype::ALL
                .iter()
                .any(|datatype| self.is_member_of_default(*datatype));
        }
        if self.value_space() != datatype.value_space() {
            return false;
        }
        let RdfSelectedDatatype::Xsd(xsd) = datatype else {
            return true;
        };
        match &self.0 {
            Inner::Numeric(value) => {
                RdfSelectedDatatype::numeric(xsd).is_some_and(|numeric| value.is_member_of(numeric))
            }
            Inner::String(value) => {
                RdfSelectedDatatype::string(xsd).is_some_and(|string| value.is_member_of(string))
            }
            Inner::Calendar(_, value) => {
                xsd != X::DateTimeStamp || C::DateTimeStamp.parse_lexical(value.lexical()).is_ok()
            }
            Inner::Duration(value) => match xsd {
                X::YearMonthDuration => *value.seconds() == Self::zero(),
                X::DayTimeDuration => value.months().bits() == 0,
                _ => true,
            },
            _ => true,
        }
    }

    /// Whether this value is in the value space of a mandatory datatype.
    ///
    /// Only string-space values are members of `xsd:string`, and only those of
    /// `rdf:PlainLiteral` with a language tag are members of `rdf:langString`. No
    /// value here has a base direction.
    #[must_use]
    pub fn is_member_of_default(&self, datatype: Rdf12Datatype) -> bool {
        match datatype {
            Rdf12Datatype::String => self.value_space() == RdfValueSpace::String,
            Rdf12Datatype::LangString => self.value_space() == RdfValueSpace::PlainLiteral,
            Rdf12Datatype::DirLangString => false,
        }
    }

    /// Whether this value is in the value space of a mandatory or selected datatype.
    #[must_use]
    pub fn is_member_of_mapped(&self, datatype: RdfMappedDatatype) -> bool {
        match datatype {
            RdfMappedDatatype::Default(datatype) => self.is_member_of_default(datatype),
            RdfMappedDatatype::Selected(datatype) => self.is_member_of(datatype),
        }
    }

    pub(super) const fn as_number(&self) -> Option<&XsdNumericValue> {
        match &self.0 {
            Inner::Numeric(value) => Some(value),
            _ => None,
        }
    }

    fn zero() -> ExactNumber {
        ExactNumber::try_from_integer("0").expect("zero is an exact integer")
    }
}
