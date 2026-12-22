//! OWL 2 RL/RDF contradiction witnesses, separate from RDF consequences.
use crate::rule::Pattern;
use datalog_structural_model::{Atom, Literal, PredicateSymbol, Rule};

/// Unary relation of the literals with the value of `"0"^^xsd:nonNegativeInteger`.
///
/// The cardinality clauses of OWL 2 RL have that literal as a constant. A literal is
/// identified by its value, so `"00"^^xsd:nonNegativeInteger` and `"0"^^xsd:integer`
/// are the same constant. The adapter interprets literals and supplies every one of
/// the source that has this value; an ill-typed literal has no value.
pub const OWL_ZERO_CARDINALITY_RELATION: &str = "urn:rdf-reasoning:owl-zero-cardinality";

/// The contradiction clauses of OWL 2 RL/RDF Second Edition (2012) that need neither
/// lists nor datatype membership.
///
/// Heads are diagnostic relations, never user RDF. Positive Datalog support is
/// insufficient to certify inconsistency detection: an executor must explicitly
/// opt into the witness contract and reporting policy. Existing presets do not
/// select these clauses. This catalogue is not a generic denial executor.
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "kebab-case")]
pub enum OwlContradictionRuleId {
    /// Equality and difference for the same ordered pair: witness `(x, y)`.
    EqDiff1,
    /// Irreflexive property used on itself: witness `(p, x)`.
    PrpIrp,
    /// Asymmetric property used in both directions: witness `(p, x, y)`.
    PrpAsyp,
    /// Disjoint properties share an assertion: witness `(p1, p2, x, y)`.
    PrpPdw,
    /// Disjoint classes share an instance: witness `(c1, c2, x)`.
    CaxDw,
    /// Complement classes share an instance: witness `(c1, c2, x)`.
    ClsCom,
    /// An instance belongs to Nothing: witness `(x)`.
    ClsNothing2,
    /// A negative assertion about an individual is asserted: witness `(n, i1, p, i2)`,
    /// where `n` is the negative property assertion.
    PrpNpa1,
    /// A negative assertion about a literal is asserted: witness `(n, i, p, lt)`.
    PrpNpa2,
    /// A value where the maximum cardinality is 0: witness `(c, p, u, y)`, where `c` is
    /// the restriction.
    ClsMaxc1,
    /// A value of the class of which at most 0 are allowed: witness `(c, p, d, u, y)`.
    ClsMaxqc1,
    /// As [`Self::ClsMaxqc1`] for `owl:Thing`, which every value is in: witness
    /// `(c, p, u, y)`.
    ClsMaxqc2,
}

impl OwlContradictionRuleId {
    /// All twelve diagnostic clauses, independent of ordinary presets.
    pub const ALL: &'static [Self] = &[
        Self::EqDiff1,
        Self::PrpIrp,
        Self::PrpAsyp,
        Self::PrpPdw,
        Self::CaxDw,
        Self::ClsCom,
        Self::ClsNothing2,
        Self::PrpNpa1,
        Self::PrpNpa2,
        Self::ClsMaxc1,
        Self::ClsMaxqc1,
        Self::ClsMaxqc2,
    ];

    /// Exact standard clause identity, also used by Serde.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::EqDiff1 => "eq-diff1",
            Self::PrpIrp => "prp-irp",
            Self::PrpAsyp => "prp-asyp",
            Self::PrpPdw => "prp-pdw",
            Self::CaxDw => "cax-dw",
            Self::ClsCom => "cls-com",
            Self::ClsNothing2 => "cls-nothing2",
            Self::PrpNpa1 => "prp-npa1",
            Self::PrpNpa2 => "prp-npa2",
            Self::ClsMaxc1 => "cls-maxc1",
            Self::ClsMaxqc1 => "cls-maxqc1",
            Self::ClsMaxqc2 => "cls-maxqc2",
        }
    }

    /// Stable non-RDF diagnostic relation with the variant's ordered projection.
    ///
    /// Preserve exact bound RDF identities and selected source scope. Equal
    /// witness tuples have ordinary relation-set identity; multiplicity, order
    /// and provenance are not supplied by this catalogue. Consumers must never
    /// project these tuples into RDF or silently discard unsupported diagnostics.
    #[must_use]
    pub const fn witness_relation(self) -> &'static str {
        match self {
            Self::EqDiff1 => "urn:rdf-reasoning:owl-violation:eq-diff1",
            Self::PrpIrp => "urn:rdf-reasoning:owl-violation:prp-irp",
            Self::PrpAsyp => "urn:rdf-reasoning:owl-violation:prp-asyp",
            Self::PrpPdw => "urn:rdf-reasoning:owl-violation:prp-pdw",
            Self::CaxDw => "urn:rdf-reasoning:owl-violation:cax-dw",
            Self::ClsCom => "urn:rdf-reasoning:owl-violation:cls-com",
            Self::ClsNothing2 => "urn:rdf-reasoning:owl-violation:cls-nothing2",
            Self::PrpNpa1 => "urn:rdf-reasoning:owl-violation:prp-npa1",
            Self::PrpNpa2 => "urn:rdf-reasoning:owl-violation:prp-npa2",
            Self::ClsMaxc1 => "urn:rdf-reasoning:owl-violation:cls-maxc1",
            Self::ClsMaxqc1 => "urn:rdf-reasoning:owl-violation:cls-maxqc1",
            Self::ClsMaxqc2 => "urn:rdf-reasoning:owl-violation:cls-maxqc2",
        }
    }

    /// Construct a checked positive clause producing a contradiction witness.
    ///
    /// A matching body establishes the identified inconsistency. This is not
    /// closed-world negation; no missing premise implies a violation. The caller
    /// owns bounded execution, evidence retention, reporting and termination.
    ///
    /// Premises are triples. The three cardinality clauses end with one more, of
    /// [`OWL_ZERO_CARDINALITY_RELATION`].
    #[must_use]
    pub fn definition(self) -> Rule {
        let (projection, body): (&[&str], &[[&str; 3]]) = match self {
            Self::EqDiff1 => (
                &["?x", "?y"],
                &[
                    ["?x", "owl:sameAs", "?y"],
                    ["?x", "owl:differentFrom", "?y"],
                ],
            ),
            Self::PrpIrp => (
                &["?p", "?x"],
                &[
                    ["?p", "rdf:type", "owl:IrreflexiveProperty"],
                    ["?x", "?p", "?x"],
                ],
            ),
            Self::PrpAsyp => (
                &["?p", "?x", "?y"],
                &[
                    ["?p", "rdf:type", "owl:AsymmetricProperty"],
                    ["?x", "?p", "?y"],
                    ["?y", "?p", "?x"],
                ],
            ),
            Self::PrpPdw => (
                &["?p1", "?p2", "?x", "?y"],
                &[
                    ["?p1", "owl:propertyDisjointWith", "?p2"],
                    ["?x", "?p1", "?y"],
                    ["?x", "?p2", "?y"],
                ],
            ),
            Self::CaxDw => (
                &["?c1", "?c2", "?x"],
                &[
                    ["?c1", "owl:disjointWith", "?c2"],
                    ["?x", "rdf:type", "?c1"],
                    ["?x", "rdf:type", "?c2"],
                ],
            ),
            Self::ClsCom => (
                &["?c1", "?c2", "?x"],
                &[
                    ["?c1", "owl:complementOf", "?c2"],
                    ["?x", "rdf:type", "?c1"],
                    ["?x", "rdf:type", "?c2"],
                ],
            ),
            Self::ClsNothing2 => (&["?x"], &[["?x", "rdf:type", "owl:Nothing"]]),
            _ => return self.restricted(),
        };
        self.rule(projection, body, false)
    }
    /// The clauses about negative assertions and restrictions.
    fn restricted(self) -> Rule {
        const NEGATIVE: [[&str; 3]; 2] = [
            ["?n", "owl:sourceIndividual", "?s"],
            ["?n", "owl:assertionProperty", "?p"],
        ];
        let negative = |target| [NEGATIVE[0], NEGATIVE[1], target, ["?s", "?p", "?o"]];
        let restriction = |maximum| {
            [
                ["?c", maximum, "?zero"],
                ["?c", "owl:onProperty", "?p"],
                ["?u", "rdf:type", "?c"],
                ["?u", "?p", "?y"],
            ]
        };
        let qualified = restriction("owl:maxQualifiedCardinality");
        // bounded: at most six fixed body triples.
        match self {
            Self::PrpNpa1 => {
                let body = negative(["?n", "owl:targetIndividual", "?o"]);
                self.rule(&["?n", "?s", "?p", "?o"], &body, false)
            }
            Self::PrpNpa2 => {
                let body = negative(["?n", "owl:targetValue", "?o"]);
                self.rule(&["?n", "?s", "?p", "?o"], &body, false)
            }
            Self::ClsMaxc1 => {
                let body = restriction("owl:maxCardinality");
                self.rule(&["?c", "?p", "?u", "?y"], &body, true)
            }
            Self::ClsMaxqc1 => {
                let class = [["?c", "owl:onClass", "?d"], ["?y", "rdf:type", "?d"]];
                let body = [&qualified[..], &class].concat();
                self.rule(&["?c", "?p", "?d", "?u", "?y"], &body, true)
            }
            Self::ClsMaxqc2 => {
                let class = [["?c", "owl:onClass", "owl:Thing"]];
                let body = [&qualified[..], &class].concat();
                self.rule(&["?c", "?p", "?u", "?y"], &body, true)
            }
            _ => unreachable!("the other clauses have their own definitions"),
        }
    }
    /// A clause, with `?zero` as the literal 0 if it has a cardinality.
    fn rule(self, projection: &[&str], body: &[[&str; 3]], zero: bool) -> Rule {
        let atom = |relation, terms: &[&str]| Atom {
            predicate: PredicateSymbol::new(relation),
            terms: terms.iter().map(|term| Pattern::term(term)).collect(),
        };
        let triples = body.iter().map(|row| Pattern(*row).atom());
        let zero = zero.then(|| atom(OWL_ZERO_CARDINALITY_RELATION, &["?zero"]));
        Rule::try_new(
            atom(self.witness_relation(), projection),
            triples.chain(zero).map(Literal::Positive).collect(),
        )
        .expect("OWL contradiction clauses must be checked safe Datalog")
    }
}
