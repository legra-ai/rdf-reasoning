//! Positive witnesses for selected numeric datatypes with disjoint value spaces.
use crate::RdfNumericLiteralRuleId;
use datalog_structural_model::Rule;

/// The seven unordered selected numeric pairs whose XSD value spaces are disjoint.
///
/// Float, double and decimal are distinct primitive XSD 1.1 value spaces; integer
/// values are decimal values, so integer/decimal is never a conflict; `xsd:int`
/// values are integers, so int/integer and int/decimal are never conflicts either. A member
/// typed by both datatypes of one pair makes the selected source inconsistent.
/// These are implementation diagnostic IDs, not named W3C entailment rules.
/// Evaluate them with the same source-closure, evidence and asynchronous-access
/// discipline as [`crate::Rdf12DatatypeConflictId`]. A witness is non-RDF
/// diagnostic data; absent premises never establish nonmembership.
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "kebab-case")]
pub enum RdfNumericDatatypeConflictId {
    /// Integer values are decimal values, never binary32 floats.
    IntegerFloat,
    /// Integer values are decimal values, never binary64 doubles.
    IntegerDouble,
    /// Decimal and float value spaces are disjoint.
    DecimalFloat,
    /// Decimal and double value spaces are disjoint.
    DecimalDouble,
    /// Float and double value spaces are disjoint.
    FloatDouble,
    /// Int values are decimal values, never binary32 floats.
    IntFloat,
    /// Int values are decimal values, never binary64 doubles.
    IntDouble,
}

impl RdfNumericDatatypeConflictId {
    /// All seven canonical unordered disjoint pairs.
    pub const ALL: [Self; 7] = [
        Self::IntegerFloat,
        Self::IntegerDouble,
        Self::DecimalFloat,
        Self::DecimalDouble,
        Self::FloatDouble,
        Self::IntFloat,
        Self::IntDouble,
    ];

    /// The canonical pair for two selected datatypes, if their spaces are disjoint.
    #[must_use]
    pub fn try_new(a: RdfNumericLiteralRuleId, b: RdfNumericLiteralRuleId) -> Option<Self> {
        Self::ALL.into_iter().find(|id| {
            let [first, second] = id.datatypes();
            (first, second) == (a, b) || (first, second) == (b, a)
        })
    }

    /// Stable implementation diagnostic name, also used by Serde.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::IntegerFloat => "integer-float",
            Self::IntegerDouble => "integer-double",
            Self::DecimalFloat => "decimal-float",
            Self::DecimalDouble => "decimal-double",
            Self::FloatDouble => "float-double",
            Self::IntFloat => "int-float",
            Self::IntDouble => "int-double",
        }
    }

    /// The two selected datatypes in canonical order.
    #[must_use]
    pub const fn datatypes(self) -> [RdfNumericLiteralRuleId; 2] {
        use RdfNumericLiteralRuleId::{Decimal, Double, Float, Int, Integer};
        match self {
            Self::IntegerFloat => [Integer, Float],
            Self::IntegerDouble => [Integer, Double],
            Self::DecimalFloat => [Decimal, Float],
            Self::DecimalDouble => [Decimal, Double],
            Self::FloatDouble => [Float, Double],
            Self::IntFloat => [Int, Float],
            Self::IntDouble => [Int, Double],
        }
    }

    /// Unary diagnostic relation `(exact_member_key)`, never projected into user RDF.
    #[must_use]
    pub const fn witness_relation(self) -> &'static str {
        match self {
            Self::IntegerFloat => "urn:rdf-reasoning:numeric-violation:integer-float",
            Self::IntegerDouble => "urn:rdf-reasoning:numeric-violation:integer-double",
            Self::DecimalFloat => "urn:rdf-reasoning:numeric-violation:decimal-float",
            Self::DecimalDouble => "urn:rdf-reasoning:numeric-violation:decimal-double",
            Self::FloatDouble => "urn:rdf-reasoning:numeric-violation:float-double",
            Self::IntFloat => "urn:rdf-reasoning:numeric-violation:int-float",
            Self::IntDouble => "urn:rdf-reasoning:numeric-violation:int-double",
        }
    }

    /// Checked positive two-premise clause reporting one shared member key.
    ///
    /// Both class IRIs are constants; this performs no lexical mapping and does
    /// not compare values across spaces.
    #[must_use]
    pub fn definition(self) -> Rule {
        crate::rdf12_datatype_conflict::datatype_conflict_definition(
            self.datatypes().map(RdfNumericLiteralRuleId::datatype_iri),
            self.witness_relation(),
        )
    }
}
