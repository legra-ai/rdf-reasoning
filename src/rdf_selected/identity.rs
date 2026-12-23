//! Which numbers are the same number, by a policy that callers choose.
use super::{RdfSelectedDatatype, RdfSelectedValue};
use serde::{Deserialize, Serialize};
use std::{error::Error, fmt, str::FromStr};
use xsd_datatypes::{XsdExactValue, XsdNumericDatatype};

/// Which numeric literals denote the same number.
///
/// The policy is only about numbers. All other literals have the identity of
/// [`RdfSelectedValue`] under every policy; two times with different offsets, for
/// example, stay different values.
///
/// There is no default, since products choose their own. A rule of a standard that
/// compares values, such as `dt-eq` of OWL 2 RL, means [`Self::XsdValueSpaces`].
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NumericIdentityPolicy {
    /// The same value and the same written datatype: `"01"` and `"1"` as `xsd:integer`,
    /// but not `"1"^^xsd:int` and `"1"^^xsd:integer`.
    XsdStrict,
    /// The value identity of XSD 1.1. `xsd:decimal` and the datatypes derived from it share
    /// one value space, which also has the decimals of `owl:rational`. `xsd:float` and
    /// `xsd:double` each have their own, with two zeros and one `NaN`.
    XsdValueSpaces,
    /// The same exact value, whatever the datatype: `1` as `xsd:integer`, `xsd:float` and
    /// `xsd:double`. A float keeps the value that it was rounded to, so `0.1` as
    /// `xsd:decimal`, `xsd:float` and `xsd:double` are three numbers. `-0` is `0`, and float
    /// and double share `INF`, `-INF` and `NaN`.
    ExactNumber,
}
impl NumericIdentityPolicy {
    /// Every policy, from the fewest equal numbers to the most.
    pub const ALL: [Self; 3] = [Self::XsdStrict, Self::XsdValueSpaces, Self::ExactNumber];

    /// The name in options, configuration and metadata.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::XsdStrict => "xsd-strict",
            Self::XsdValueSpaces => "xsd-value-spaces",
            Self::ExactNumber => "exact-number",
        }
    }
}
impl fmt::Display for NumericIdentityPolicy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.name())
    }
}

/// A name that is none of the [`NumericIdentityPolicy`] names.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UnknownNumericIdentityPolicy;
impl fmt::Display for UnknownNumericIdentityPolicy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("expected the numeric identity policy")?;
        for (place, policy) in NumericIdentityPolicy::ALL.into_iter().enumerate() {
            let before = [" ", ", ", " or "][place];
            write!(f, "{before}{policy}")?;
        }
        Ok(())
    }
}
impl Error for UnknownNumericIdentityPolicy {}
impl FromStr for NumericIdentityPolicy {
    type Err = UnknownNumericIdentityPolicy;
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        let mut all = Self::ALL.into_iter();
        all.find(|policy| policy.name() == name)
            .ok_or(UnknownNumericIdentityPolicy)
    }
}

/// What the literals with one value have in common under a [`NumericIdentityPolicy`].
///
/// Two literals have the same value exactly if their identities are equal. Only identities
/// of one policy can be compared: do not mix those of different policies.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct RdfValueIdentity(Identity);
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
enum Identity {
    Written(XsdNumericDatatype, RdfSelectedValue),
    Value(RdfSelectedValue),
    Exact(XsdExactValue),
}

impl RdfSelectedValue {
    /// The identity of this value in a literal that was written with `datatype`.
    ///
    /// The datatype only matters for numbers under [`NumericIdentityPolicy::XsdStrict`].
    #[must_use]
    pub fn into_identity(
        self,
        datatype: RdfSelectedDatatype,
        policy: NumericIdentityPolicy,
    ) -> RdfValueIdentity {
        let written = match datatype {
            RdfSelectedDatatype::Xsd(datatype) => RdfSelectedDatatype::numeric(datatype),
            _ => None,
        };
        RdfValueIdentity(match (policy, written, self.as_number()) {
            (NumericIdentityPolicy::XsdStrict, Some(written), Some(_)) => {
                Identity::Written(written, self)
            }
            (NumericIdentityPolicy::ExactNumber, _, Some(number)) => {
                Identity::Exact(number.to_exact())
            }
            _ => Identity::Value(self),
        })
    }
}
