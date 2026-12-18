//! Disjoint pairs of a selected datatype and a selected or mandatory datatype.
use super::RdfSelectedDatatype;
use crate::Rdf12Datatype;
use datalog_structural_model::Rule;

/// A datatype of the extended map: mandatory or explicitly selected.
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "kebab-case")]
pub enum RdfMappedDatatype {
    /// A mandatory RDF 1.2 datatype.
    Default(Rdf12Datatype),
    /// An explicitly selected datatype.
    Selected(RdfSelectedDatatype),
}
impl RdfMappedDatatype {
    /// The exact datatype IRI.
    #[must_use]
    pub const fn iri(self) -> &'static str {
        match self {
            Self::Default(datatype) => datatype.iri(),
            Self::Selected(datatype) => datatype.iri(),
        }
    }
    /// Stable diagnostic name.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Default(Rdf12Datatype::String) => "string",
            Self::Default(Rdf12Datatype::LangString) => "rdf-langString",
            Self::Default(Rdf12Datatype::DirLangString) => "rdf-dirLangString",
            Self::Selected(datatype) => datatype.name(),
        }
    }
}

/// One selected datatype and a selected or mandatory datatype with disjoint value spaces.
///
/// A member typed by both makes the source inconsistent. These are
/// implementation diagnostic IDs, not W3C rule names; evaluate them with the
/// source-closure and evidence discipline of [`crate::Rdf12DatatypeConflictId`].
/// Pairs of two selected datatypes are canonical: `selected` precedes `other`
/// in [`RdfSelectedDatatype::ALL`].
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
#[serde(deny_unknown_fields)]
pub struct RdfSelectedDatatypeConflictId {
    selected: RdfSelectedDatatype,
    other: RdfMappedDatatype,
}
impl RdfSelectedDatatypeConflictId {
    /// The canonical pair, if the two value spaces are disjoint.
    #[must_use]
    pub fn try_new(a: RdfSelectedDatatype, b: RdfMappedDatatype) -> Option<Self> {
        match b {
            RdfMappedDatatype::Default(default) => {
                a.is_disjoint_from_default(default).then_some(Self {
                    selected: a,
                    other: b,
                })
            }
            RdfMappedDatatype::Selected(b) => a.is_disjoint_from(b).then(|| {
                let (selected, other) = if a < b { (a, b) } else { (b, a) };
                Self {
                    selected,
                    other: RdfMappedDatatype::Selected(other),
                }
            }),
        }
    }

    /// Every disjoint pair whose datatypes are all in `selection`, canonically ordered.
    pub fn selected(selection: &[RdfSelectedDatatype]) -> impl Iterator<Item = Self> + '_ {
        selection.iter().enumerate().flat_map(move |(i, a)| {
            let defaults = Rdf12Datatype::ALL
                .iter()
                .filter_map(move |d| Self::try_new(*a, RdfMappedDatatype::Default(*d)));
            let selected = selection[i + 1..]
                .iter()
                .filter(move |b| *b != a)
                .filter_map(move |b| Self::try_new(*a, RdfMappedDatatype::Selected(*b)));
            defaults.chain(selected)
        })
    }

    /// The two datatypes in canonical order.
    #[must_use]
    pub const fn datatypes(self) -> [RdfMappedDatatype; 2] {
        [RdfMappedDatatype::Selected(self.selected), self.other]
    }

    /// Unary diagnostic relation `(exact_member_key)`, never projected into user RDF.
    #[must_use]
    pub fn witness_relation(self) -> String {
        format!(
            "urn:rdf-reasoning:datatype-violation:{}:{}",
            self.selected.name(),
            self.other.name()
        )
    }

    /// Checked positive two-premise clause reporting one shared member key.
    #[must_use]
    pub fn definition(self) -> Rule {
        crate::rdf12_datatype_conflict::datatype_conflict_definition(
            self.datatypes().map(RdfMappedDatatype::iri),
            &self.witness_relation(),
        )
    }
}
