//! Pairs of numbers with the answer of every policy.
use super::NumericIdentityPolicy as Policy;
use xsd_datatypes::XsdNumericDatatype as D;

/// Two numeric literals, and under which policies they are the same number.
///
/// Every product that has a [`NumericIdentityPolicy`](Policy) can run [`Self::ALL`]
/// against its own comparison, so that a policy means the same everywhere.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NumericIdentityCase {
    /// The datatype and the lexical form of one literal.
    pub left: (D, &'static str),
    /// The datatype and the lexical form of the other.
    pub right: (D, &'static str),
    /// The first policy in the order of [`Policy::ALL`] that makes them the same number.
    /// Those after it do so too. `None` if no policy does.
    pub same_from: Option<Policy>,
}
impl NumericIdentityCase {
    const fn new(
        left: (D, &'static str),
        right: (D, &'static str),
        same_from: Option<Policy>,
    ) -> Self {
        Self {
            left,
            right,
            same_from,
        }
    }
    /// Whether the two are the same number under a policy.
    #[must_use]
    pub fn is_same(&self, policy: Policy) -> bool {
        self.same_from.is_some_and(|first| first <= policy)
    }

    /// The cases, which have every rule in the documentation of [`Policy`].
    pub const ALL: &'static [Self] = &[
        // Spellings of one value in one datatype.
        Self::new(
            (D::Integer, "1"),
            (D::Integer, "01"),
            Some(Policy::XsdStrict),
        ),
        Self::new(
            (D::Integer, "0"),
            (D::Integer, "-0"),
            Some(Policy::XsdStrict),
        ),
        Self::new(
            (D::Decimal, "1.5"),
            (D::Decimal, "+1.50"),
            Some(Policy::XsdStrict),
        ),
        Self::new(
            (D::Decimal, "-0.0"),
            (D::Decimal, "0"),
            Some(Policy::XsdStrict),
        ),
        Self::new(
            (D::Double, "100"),
            (D::Double, "1e2"),
            Some(Policy::XsdStrict),
        ),
        Self::new(
            (D::Float, "0.1"),
            (D::Float, "0.10000000149"),
            Some(Policy::XsdStrict),
        ),
        Self::new(
            (D::Double, "NaN"),
            (D::Double, "NaN"),
            Some(Policy::XsdStrict),
        ),
        Self::new(
            (D::Double, "INF"),
            (D::Double, "+INF"),
            Some(Policy::XsdStrict),
        ),
        // Datatypes that share the value space of xsd:decimal.
        Self::new(
            (D::Int, "10"),
            (D::Integer, "10"),
            Some(Policy::XsdValueSpaces),
        ),
        Self::new(
            (D::Integer, "10"),
            (D::Decimal, "10.0"),
            Some(Policy::XsdValueSpaces),
        ),
        Self::new(
            (D::Byte, "7"),
            (D::UnsignedLong, "007"),
            Some(Policy::XsdValueSpaces),
        ),
        Self::new(
            (D::Integer, "123456789012345678901234567890"),
            (D::Decimal, "123456789012345678901234567890.0"),
            Some(Policy::XsdValueSpaces),
        ),
        // Other value spaces with the same exact value.
        Self::new(
            (D::Integer, "1"),
            (D::Double, "1"),
            Some(Policy::ExactNumber),
        ),
        Self::new(
            (D::Integer, "1"),
            (D::Float, "1.0"),
            Some(Policy::ExactNumber),
        ),
        Self::new((D::Float, "1"), (D::Double, "1"), Some(Policy::ExactNumber)),
        Self::new(
            (D::Decimal, "0.5"),
            (D::Float, "5e-1"),
            Some(Policy::ExactNumber),
        ),
        Self::new(
            (D::Decimal, "0.100000001490116119384765625"),
            (D::Float, "0.1"),
            Some(Policy::ExactNumber),
        ),
        Self::new(
            (D::Integer, "9007199254740992"),
            (D::Double, "9007199254740993"),
            Some(Policy::ExactNumber),
        ),
        // Two zeros, and what is not finite.
        Self::new(
            (D::Double, "0"),
            (D::Double, "-0"),
            Some(Policy::ExactNumber),
        ),
        Self::new(
            (D::Integer, "0"),
            (D::Float, "-0"),
            Some(Policy::ExactNumber),
        ),
        Self::new(
            (D::Float, "INF"),
            (D::Double, "INF"),
            Some(Policy::ExactNumber),
        ),
        Self::new(
            (D::Float, "-INF"),
            (D::Double, "-INF"),
            Some(Policy::ExactNumber),
        ),
        Self::new(
            (D::Float, "NaN"),
            (D::Double, "NaN"),
            Some(Policy::ExactNumber),
        ),
        // Different numbers.
        Self::new((D::Integer, "1"), (D::Integer, "2"), None),
        Self::new((D::Integer, "1"), (D::Integer, "-1"), None),
        Self::new((D::Decimal, "0.1"), (D::Double, "0.1"), None),
        Self::new((D::Decimal, "0.1"), (D::Float, "0.1"), None),
        Self::new((D::Float, "0.1"), (D::Double, "0.1"), None),
        Self::new(
            (D::Integer, "9007199254740993"),
            (D::Double, "9007199254740993"),
            None,
        ),
        Self::new((D::Double, "INF"), (D::Double, "-INF"), None),
        Self::new((D::Double, "NaN"), (D::Double, "0"), None),
    ];
}
