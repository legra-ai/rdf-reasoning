//! Opt-in RDF 1.2 `rdf:XMLLiteral` typing, class and disjointness clauses.
use crate::{
    Rdf12Datatype, RdfNumericLiteralRuleId, RdfXmlLiteralError, RdfXmlLiteralValue,
    rdf12_literal::{
        datatype_class_declarations, datatype_class_definitions, literal_typing_definition,
    },
};
use datalog_structural_model::Rule;

/// Opt-in generalized literal typing for `rdf:XMLLiteral`.
///
/// `rdf:XMLLiteral` is not part of the mandatory RDF 1.2 datatype map. A caller
/// that explicitly recognizes it uses [`RdfXmlLiteralValue::parse_lexical`] as the
/// lexical-to-value mapping: [`RdfXmlLiteralError::InvalidLexical`] means the
/// literal is ill-typed, while resource refusals never establish ill-typedness.
/// Its value space (normalized DOM fragments) is disjoint from the string,
/// language-string, directional-language-string and every numeric value space.
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
pub enum RdfXmlLiteralRuleId {
    /// GrdfD1 for explicitly recognized `rdf:XMLLiteral`.
    #[serde(rename = "grdf-d1")]
    GrdfD1,
}

impl RdfXmlLiteralRuleId {
    /// Every selectable XMLLiteral clause.
    pub const ALL: [Self; 1] = [Self::GrdfD1];

    /// The exact datatype IRI of `rdf:XMLLiteral`.
    pub const DATATYPE_IRI: &'static str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#XMLLiteral";

    /// Standard clause name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::GrdfD1 => "grdf-d1",
        }
    }

    /// The selected datatype IRI.
    #[must_use]
    pub const fn datatype_iri(self) -> &'static str {
        Self::DATATYPE_IRI
    }

    /// Select the clause by its exact, case-sensitive datatype IRI.
    #[must_use]
    pub fn from_datatype_iri(iri: &str) -> Option<Self> {
        (iri == Self::DATATYPE_IRI).then_some(Self::GrdfD1)
    }

    /// Apply the selected lexical-to-value mapping to one complete lexical form.
    ///
    /// # Errors
    /// [`RdfXmlLiteralError::InvalidLexical`] identifies an ill-typed literal;
    /// the resource errors are refusals and are never ill-typedness evidence.
    pub fn interpret(self, lexical: &str) -> Result<RdfXmlLiteralValue, RdfXmlLiteralError> {
        RdfXmlLiteralValue::parse_lexical(lexical)
    }

    /// Construct GrdfD1 over validated metadata for `rdf:XMLLiteral`.
    #[must_use]
    pub fn definition(self) -> Rule {
        literal_typing_definition(self.datatype_iri())
    }

    /// RDFS declarations for the selected datatype class.
    #[must_use]
    pub const fn class_declarations(self) -> [[&'static str; 3]; 2] {
        datatype_class_declarations(self.datatype_iri())
    }

    /// Compile the selected datatype declarations into checked ground facts.
    #[must_use]
    pub fn class_definitions(self) -> [Rule; 2] {
        datatype_class_definitions(self.class_declarations())
    }

    /// Report membership in both `rdf:XMLLiteral` and a mandatory datatype.
    ///
    /// The caller supplies a dedicated unary diagnostic relation for this pair.
    #[must_use]
    pub fn conflict_definition(self, other: Rdf12Datatype, relation: &str) -> Rule {
        crate::rdf12_datatype_conflict::datatype_conflict_definition(
            [self.datatype_iri(), other.iri()],
            relation,
        )
    }

    /// Report membership in both `rdf:XMLLiteral` and a selected numeric datatype.
    ///
    /// Every numeric value space is disjoint from the XMLLiteral value space.
    /// The caller supplies a dedicated unary diagnostic relation for this pair.
    #[must_use]
    pub fn numeric_conflict_definition(
        self,
        numeric: RdfNumericLiteralRuleId,
        relation: &str,
    ) -> Rule {
        crate::rdf12_datatype_conflict::datatype_conflict_definition(
            [self.datatype_iri(), numeric.datatype_iri()],
            relation,
        )
    }
}
