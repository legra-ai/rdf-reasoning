//! The OWL 2 RL rules about equal and different values, for literals of every datatype.
use crate::rule::Pattern;
use datalog_structural_model::{Atom, BuiltinFilter, Literal, PredicateSymbol, Rule};

/// Binary relation `(literal, value)` of literals and what they have as their value.
///
/// Two literals have the same second member exactly if their
/// [`crate::RdfValueIdentity`] is equal, under one
/// [`NumericIdentityPolicy`](crate::NumericIdentityPolicy) for the whole relation. OWL 2 RL
/// means [`XsdValueSpaces`](crate::NumericIdentityPolicy::XsdValueSpaces). A hash alone is no
/// identity, since different values can share it.
///
/// A literal is only in the relation if its value is known. Leave out ill-typed literals,
/// those that a resource limit refused, and those of a datatype that is not recognized.
/// They are neither equal to nor different from another literal by these rules.
pub const OWL_LITERAL_VALUE_RELATION: &str = "urn:rdf-reasoning:owl-literal-value";

/// `dt-eq` and `dt-diff` of OWL 2 RL.
///
/// No preset selects them. An adapter supplies [`OWL_LITERAL_VALUE_RELATION`] and accepts
/// literals as subjects. [`crate::OwlNumericRuleId`] has the same rules for numbers only.
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "kebab-case")]
pub enum OwlDatatypeRuleId {
    /// Literals with the same value are the same: `owl:sameAs`.
    DtEq,
    /// Literals with different values are different: `owl:differentFrom`.
    ///
    /// `n` values give `n²` conclusions, and each follows from the values alone. An executor
    /// can compare the values where the difference matters instead.
    DtDiff,
}
impl OwlDatatypeRuleId {
    /// Both clauses.
    pub const ALL: &'static [Self] = &[Self::DtEq, Self::DtDiff];

    /// The name in the rule tables of OWL 2 RL.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::DtEq => "dt-eq",
            Self::DtDiff => "dt-diff",
        }
    }

    /// The checked clause. Its conclusions have a literal as subject, for both orders of a
    /// pair, and `DtEq` also for each literal with itself.
    #[must_use]
    pub fn definition(self) -> Rule {
        let (predicate, value) = match self {
            Self::DtEq => ("owl:sameAs", "?left_value"),
            Self::DtDiff => ("owl:differentFrom", "?right_value"),
        };
        // bounded: two atoms and at most one filter.
        let mut body = vec![
            Literal::Positive(Self::value(["?left", "?left_value"])),
            Literal::Positive(Self::value(["?right", value])),
        ];
        if self == Self::DtDiff {
            body.push(Literal::Filter(BuiltinFilter::Ne(
                Pattern::term("?left_value"),
                Pattern::term("?right_value"),
            )));
        }
        Rule::try_new(Pattern(["?left", predicate, "?right"]).atom(), body)
            .expect("the datatype clauses are safe Datalog")
    }

    fn value(terms: [&str; 2]) -> Atom {
        Atom {
            predicate: PredicateSymbol::new(OWL_LITERAL_VALUE_RELATION),
            // bounded: two terms.
            terms: terms.into_iter().map(Pattern::term).collect(),
        }
    }
}
