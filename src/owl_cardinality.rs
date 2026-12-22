//! The OWL 2 RL/RDF clauses that make terms equal because at most one is allowed.
use crate::rule::Pattern;
use datalog_structural_model::{Atom, Literal, PredicateSymbol, Rule};

/// Unary relation of the literals with the value of `"1"^^xsd:nonNegativeInteger`.
///
/// It is to the clauses of [`OwlCardinalityRuleId`] what
/// [`crate::OWL_ZERO_CARDINALITY_RELATION`] is to those that conclude `false`: the
/// adapter interprets literals and supplies every one of the source with this value.
pub const OWL_ONE_CARDINALITY_RELATION: &str = "urn:rdf-reasoning:owl-one-cardinality";

/// The clauses of OWL 2 RL/RDF Second Edition (2012) for a maximum cardinality of 1.
///
/// Those for a maximum of 0 conclude `false` and are in
/// [`crate::OwlContradictionRuleId`]. Existing presets select none of them.
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "kebab-case")]
pub enum OwlCardinalityRuleId {
    /// Two values where at most one is allowed are equal.
    ClsMaxc2,
    /// Two values of a class of which at most one is allowed are equal.
    ClsMaxqc3,
    /// As [`Self::ClsMaxqc3`] for `owl:Thing`, which every value is in.
    ClsMaxqc4,
}
impl OwlCardinalityRuleId {
    /// All three clauses.
    pub const ALL: &'static [Self] = &[Self::ClsMaxc2, Self::ClsMaxqc3, Self::ClsMaxqc4];

    /// Exact standard clause identity, also used by Serde.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::ClsMaxc2 => "cls-maxc2",
            Self::ClsMaxqc3 => "cls-maxqc3",
            Self::ClsMaxqc4 => "cls-maxqc4",
        }
    }
    /// Construct the checked clause. Its last premise is one of
    /// [`OWL_ONE_CARDINALITY_RELATION`], the others are triples.
    #[must_use]
    pub fn definition(self) -> Rule {
        let maximum = match self {
            Self::ClsMaxc2 => "owl:maxCardinality",
            Self::ClsMaxqc3 | Self::ClsMaxqc4 => "owl:maxQualifiedCardinality",
        };
        // bounded: at most eight fixed body triples.
        let mut body = vec![["?c", maximum, "?one"], ["?c", "owl:onProperty", "?p"]];
        match self {
            Self::ClsMaxc2 => {}
            Self::ClsMaxqc3 => body.push(["?c", "owl:onClass", "?d"]),
            Self::ClsMaxqc4 => body.push(["?c", "owl:onClass", "owl:Thing"]),
        }
        body.push(["?u", "rdf:type", "?c"]);
        for value in ["?y1", "?y2"] {
            body.push(["?u", "?p", value]);
            if self == Self::ClsMaxqc3 {
                body.push([value, "rdf:type", "?d"]);
            }
        }
        let one = Atom {
            predicate: PredicateSymbol::new(OWL_ONE_CARDINALITY_RELATION),
            terms: vec![Pattern::term("?one")],
        };
        let triples = body.into_iter().map(|row| Pattern(row).atom());
        Rule::try_new(
            Pattern(["?y1", "owl:sameAs", "?y2"]).atom(),
            triples.chain([one]).map(Literal::Positive).collect(),
        )
        .expect("the cardinality clauses are safe Datalog")
    }
}
