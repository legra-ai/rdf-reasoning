//! Exact, restricted presets with no implicit standard-conformance claim.

use crate::RuleId::*;
use crate::{
    OwlCardinalityRuleId, OwlContradictionRuleId, OwlRlAxiomId, Rdf12AxiomId,
    Rdf12ContainerProperty, RuleId,
};
use datalog_structural_model::Program;
use std::{fmt, str::FromStr};

/// Deliberate omissions from the core rule presets.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Exclusion {
    /// RDF/RDFS axiomatic triples are not injected.
    AxiomaticTriples,
    /// Datatype recognition, value equivalence and ill-typed literal checks.
    DatatypeSemantics,
    /// Automatic classification of rdf:_n vocabulary IRIs.
    ContainerVocabularySeeding,
    /// Existential simple-entailment witnesses and query entailment checking.
    SimpleEntailmentChecking,
    /// Dedicated OWL equality derivation, reflexivity and replacement rules.
    Equality,
    /// RDF list-dependent intersections, unions, enumerations, chains and keys.
    ListRules,
    /// Cardinality and qualified-cardinality restriction rules.
    CardinalityRules,
    /// Rules detecting inconsistent assertions or datatype assignments.
    InconsistencyChecks,
    /// RDF/RDFS clauses other than the selected rdfs9 and rdfs11.
    OtherRdfsRules,
    /// OWL-specific clauses beyond the two selected RDFS rules.
    OwlRules,
    /// Typing of terms inside triple terms, and triple terms as propositions.
    TripleTermTyping,
}

/// The container property the standard's closure always describes.
const FIRST_CONTAINER: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#_1";

/// An exact, finite ruleset, separate from forward/backward execution strategy.
///
/// These names denote exact rule sets with explicit exclusions, not an implementation of
/// a standard: [`Self::Rdfs`] and [`Self::Owl2Rl`] state what a program can state, and
/// [`Self::exclusions`] what an executor adds.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Preset {
    /// No inferred assertions or axioms.
    None,
    /// Fourteen positive RDF/RDFS structural rules, with explicit exclusions.
    RdfsCore,
    /// RDFS core plus symmetric, transitive and inverse property assertions.
    RdfsPlusCore,
    /// All sixty implemented RDFS/OWL positive flat relational clauses.
    RdfsOwl2RlRelationalCore,
    /// The relational core excluding ten dedicated OWL identity-equality clauses.
    RdfsOwl2RlRelationalCoreWithoutOwlEqualityRules,
    /// Only membership inheritance (rdfs9) and subclass transitivity (rdfs11).
    RdfsSubclass,
    /// The RDFS core clauses with every finite RDF 1.2 ground axiom and `rdf:_1`.
    ///
    /// This is the part of the finite RDFS closure that a positive Datalog program
    /// can state. An executor of the full closure adds the clauses that
    /// [`Self::exclusions`] lists, from [`crate::Rdf12OccurrenceRuleId`], the
    /// datatype catalogues, [`crate::Rdf12ExistentialAxiomId`] and
    /// [`Rdf12ContainerProperty`].
    Rdfs,
    /// OWL 2 RL with the RDFS rules: [`Self::Rdfs`], the four families of
    /// [`OwlRlAxiomId`], all sixty flat clauses, and those of [`OwlCardinalityRuleId`]
    /// and [`OwlContradictionRuleId`].
    ///
    /// This is the part that a finite program can state. An executor adds the rules
    /// about lists, whose clauses depend on the length ([`crate::OwlListRuleId`]), the
    /// rules about datatypes, and what [`Self::Rdfs`] leaves out.
    #[serde(rename = "owl2-rl")]
    Owl2Rl,
}

impl Preset {
    /// Every implemented preset.
    pub const ALL: &'static [Self] = &[
        Self::None,
        Self::RdfsCore,
        Self::RdfsPlusCore,
        Self::RdfsOwl2RlRelationalCore,
        Self::RdfsOwl2RlRelationalCoreWithoutOwlEqualityRules,
        Self::RdfsSubclass,
        Self::Rdfs,
        Self::Owl2Rl,
    ];

    const WITHOUT_OWL_EQUALITY: [RuleId; 50] = Self::without_owl_equality();

    const fn without_owl_equality() -> [RuleId; 50] {
        // bounded: filtering sixty built-in rule identifiers at compile time.
        let mut selected = [Rdf1; 50];
        let mut input = 0;
        let mut output = 0;
        while input < RuleId::ALL.len() {
            let rule = RuleId::ALL[input];
            if !rule.has_owl_equality_semantics() {
                selected[output] = rule;
                output += 1;
            }
            input += 1;
        }
        assert!(output == selected.len());
        selected
    }

    /// Stable, exact selector used by text APIs.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::RdfsSubclass => "rdfs-subclass",
            Self::RdfsCore => "rdfs-core",
            Self::Rdfs => "rdfs",
            Self::Owl2Rl => "owl2-rl",
            Self::RdfsPlusCore => "rdfs-plus-core",
            Self::RdfsOwl2RlRelationalCore => "rdfs-owl2-rl-relational-core",
            Self::RdfsOwl2RlRelationalCoreWithoutOwlEqualityRules => {
                "rdfs-owl2-rl-relational-core-without-owl-equality-rules"
            }
        }
    }

    /// Exact selected flat rule identifiers, in deterministic compilation order.
    ///
    /// The program of [`Self::Owl2Rl`] has further clauses, of catalogues of their own.
    #[must_use]
    pub const fn rules(self) -> &'static [RuleId] {
        match self {
            Self::None => &[],
            Self::RdfsSubclass => &[Rdfs9, Rdfs11],
            Self::RdfsCore | Self::Rdfs => &[
                Rdf1, Rdfs2, Rdfs3, Rdfs4a, Rdfs4b, Rdfs5, Rdfs6, Rdfs7, Rdfs8, Rdfs9, Rdfs10,
                Rdfs11, Rdfs12, Rdfs13,
            ],
            Self::RdfsPlusCore => &[
                Rdf1, Rdfs2, Rdfs3, Rdfs4a, Rdfs4b, Rdfs5, Rdfs6, Rdfs7, Rdfs8, Rdfs9, Rdfs10,
                Rdfs11, Rdfs12, Rdfs13, PrpSymp, PrpTrp, PrpInv1, PrpInv2,
            ],
            Self::RdfsOwl2RlRelationalCore | Self::Owl2Rl => RuleId::ALL,
            Self::RdfsOwl2RlRelationalCoreWithoutOwlEqualityRules => &Self::WITHOUT_OWL_EQUALITY,
        }
    }

    /// Finite ground axiom families that [`Self::program`] states as facts.
    ///
    /// Only [`Self::Rdfs`] and [`Self::Owl2Rl`] have any; their programs also state the
    /// four axioms of the container property `rdf:_1`.
    #[must_use]
    pub const fn axioms(self) -> &'static [Rdf12AxiomId] {
        match self {
            Self::Rdfs | Self::Owl2Rl => Rdf12AxiomId::ALL,
            _ => &[],
        }
    }

    /// Ground axiom families of OWL 2 RL that [`Self::program`] states as facts.
    #[must_use]
    pub const fn owl_axioms(self) -> &'static [OwlRlAxiomId] {
        match self {
            Self::Owl2Rl => OwlRlAxiomId::ALL,
            _ => &[],
        }
    }

    /// Semantics intentionally absent from the core presets.
    ///
    /// `None` excludes all inference by definition and has no rule contract.
    #[must_use]
    pub const fn exclusions(self) -> &'static [Exclusion] {
        match self {
            Self::None => &[],
            Self::RdfsSubclass => &[
                Exclusion::OtherRdfsRules,
                Exclusion::OwlRules,
                Exclusion::AxiomaticTriples,
                Exclusion::DatatypeSemantics,
                Exclusion::ContainerVocabularySeeding,
                Exclusion::SimpleEntailmentChecking,
                Exclusion::Equality,
                Exclusion::ListRules,
                Exclusion::CardinalityRules,
                Exclusion::InconsistencyChecks,
            ],
            Self::Rdfs => &[
                Exclusion::DatatypeSemantics,
                Exclusion::ContainerVocabularySeeding,
                Exclusion::SimpleEntailmentChecking,
                Exclusion::TripleTermTyping,
                Exclusion::Equality,
            ],
            Self::Owl2Rl => &[
                Exclusion::DatatypeSemantics,
                Exclusion::ContainerVocabularySeeding,
                Exclusion::SimpleEntailmentChecking,
                Exclusion::TripleTermTyping,
                Exclusion::ListRules,
            ],
            Self::RdfsCore | Self::RdfsPlusCore => &[
                Exclusion::AxiomaticTriples,
                Exclusion::DatatypeSemantics,
                Exclusion::ContainerVocabularySeeding,
                Exclusion::SimpleEntailmentChecking,
                Exclusion::Equality,
            ],
            Self::RdfsOwl2RlRelationalCore => &[
                Exclusion::AxiomaticTriples,
                Exclusion::DatatypeSemantics,
                Exclusion::ContainerVocabularySeeding,
                Exclusion::SimpleEntailmentChecking,
                Exclusion::ListRules,
                Exclusion::CardinalityRules,
                Exclusion::InconsistencyChecks,
            ],
            Self::RdfsOwl2RlRelationalCoreWithoutOwlEqualityRules => &[
                Exclusion::AxiomaticTriples,
                Exclusion::DatatypeSemantics,
                Exclusion::ContainerVocabularySeeding,
                Exclusion::SimpleEntailmentChecking,
                Exclusion::Equality,
                Exclusion::ListRules,
                Exclusion::CardinalityRules,
                Exclusion::InconsistencyChecks,
            ],
        }
    }

    /// Compile the finite catalogue into a validated positive Datalog program.
    ///
    /// Clauses of [`Self::Owl2Rl`] that find a contradiction conclude a witness relation
    /// ([`OwlContradictionRuleId::witness_relation`]) and no RDF fact. Those about a
    /// maximum cardinality read a relation of literals that the executor supplies.
    ///
    /// No graph is read or materialized. Callers supply execution and graph scope.
    #[must_use]
    pub fn program(self) -> Program {
        // bounded: at most 75 rules and 99 ground axioms, independent of graph size.
        let mut rules: Vec<_> = self
            .axioms()
            .iter()
            .flat_map(|family| family.definitions())
            .collect();
        if matches!(self, Self::Rdfs | Self::Owl2Rl) {
            let first = Rdf12ContainerProperty::try_new(FIRST_CONTAINER)
                .expect("rdf:_1 is a canonical container property");
            rules.push(first.rdf_definition());
            rules.extend(first.rdfs_definitions());
        }
        // RDFS declares some of the datatypes already.
        for axiom in self.owl_axioms().iter().flat_map(|id| id.definitions()) {
            if !rules.contains(&axiom) {
                rules.push(axiom);
            }
        }
        rules.extend(self.rules().iter().map(|rule| rule.definition()));
        if self == Self::Owl2Rl {
            rules.extend(OwlCardinalityRuleId::ALL.iter().map(|id| id.definition()));
            rules.extend(OwlContradictionRuleId::ALL.iter().map(|id| id.definition()));
        }
        Program::try_new(rules).expect("the built-in RDF preset catalogue must be safe Datalog")
    }
}

impl fmt::Display for Preset {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}

/// An unknown or unimplemented preset; no weaker preset is substituted.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PresetParseError {
    input: String,
}

impl PresetParseError {
    /// The exact rejected selection.
    #[must_use]
    pub fn input(&self) -> &str {
        &self.input
    }
}

impl FromStr for Preset {
    type Err = PresetParseError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        match input {
            "none" => Ok(Self::None),
            "rdfs-subclass" => Ok(Self::RdfsSubclass),
            "rdfs" => Ok(Self::Rdfs),
            "owl2-rl" => Ok(Self::Owl2Rl),
            "rdfs-core" => Ok(Self::RdfsCore),
            "rdfs-plus-core" => Ok(Self::RdfsPlusCore),
            "rdfs-owl2-rl-relational-core" => Ok(Self::RdfsOwl2RlRelationalCore),
            "rdfs-owl2-rl-relational-core-without-owl-equality-rules" => {
                Ok(Self::RdfsOwl2RlRelationalCoreWithoutOwlEqualityRules)
            }
            _ => Err(PresetParseError {
                input: input.to_owned(),
            }),
        }
    }
}

impl fmt::Display for PresetParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "unknown or unimplemented RDF reasoning preset {:?}",
            self.input
        )
    }
}

impl std::error::Error for PresetParseError {}
