//! Finite sets of mapped datatypes and their common-value test.
use super::{RdfMappedDatatype, RdfSelectedDatatype};
use crate::Rdf12Datatype;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A set of mandatory and selected datatypes, in canonical catalogue order.
///
/// Used for a datatype map, for the datatypes typing one resource, and for the
/// profile of a value: the mapped datatypes whose value spaces contain it.
/// Serde uses the ordered list of member datatypes.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RdfMappedDatatypeSet(u64);

impl RdfMappedDatatypeSet {
    /// The empty set.
    pub const EMPTY: Self = Self(0);

    /// The mandatory map plus `selected`.
    #[must_use]
    pub fn with_defaults(selected: impl IntoIterator<Item = RdfSelectedDatatype>) -> Self {
        Rdf12Datatype::ALL
            .iter()
            .map(|d| RdfMappedDatatype::Default(*d))
            .chain(selected.into_iter().map(RdfMappedDatatype::Selected))
            .collect()
    }

    /// Add one datatype; returns whether it was absent.
    pub fn insert(&mut self, datatype: RdfMappedDatatype) -> bool {
        let bit = Self::bit(datatype);
        let absent = self.0 & bit == 0;
        self.0 |= bit;
        absent
    }

    /// Whether `datatype` is a member.
    #[must_use]
    pub fn contains(self, datatype: RdfMappedDatatype) -> bool {
        self.0 & Self::bit(datatype) != 0
    }

    /// Whether every member is also a member of `other`.
    #[must_use]
    pub const fn is_subset_of(self, other: Self) -> bool {
        self.0 & !other.0 == 0
    }

    /// Whether the set has no member.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// The number of members.
    #[must_use]
    pub const fn len(self) -> u32 {
        self.0.count_ones()
    }

    /// Members of both sets.
    #[must_use]
    pub const fn intersection(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }

    /// Members in canonical order: the mandatory datatypes, then [`RdfSelectedDatatype::ALL`].
    pub fn iter(self) -> impl Iterator<Item = RdfMappedDatatype> {
        Self::catalogue().filter(move |d| self.contains(*d))
    }

    /// Whether some value belongs to every member's value space.
    ///
    /// Pairwise overlap is sufficient: integer datatypes are intervals, the
    /// string-derived datatypes form a chain, `dateTimeStamp` is inside
    /// `dateTime`, the three duration datatypes share the zero duration, and
    /// `rdf:PlainLiteral` contains every datatype that it overlaps.
    /// The empty set has a common value.
    #[must_use]
    pub fn has_common_value(self) -> bool {
        let members = self.iter();
        members
            .enumerate()
            .all(|(i, a)| self.iter().skip(i + 1).all(|b| !a.is_disjoint_from(b)))
    }

    /// Every mapped datatype in canonical order.
    pub(super) fn catalogue() -> impl Iterator<Item = RdfMappedDatatype> {
        Rdf12Datatype::ALL
            .iter()
            .map(|d| RdfMappedDatatype::Default(*d))
            .chain(
                RdfSelectedDatatype::ALL
                    .into_iter()
                    .map(RdfMappedDatatype::Selected),
            )
    }

    fn bit(datatype: RdfMappedDatatype) -> u64 {
        let index = match datatype {
            RdfMappedDatatype::Default(d) => Rdf12Datatype::ALL
                .iter()
                .position(|candidate| *candidate == d)
                .expect("every mandatory datatype is catalogued"),
            RdfMappedDatatype::Selected(d) => Rdf12Datatype::ALL.len() + d.index(),
        };
        1 << index
    }
}

impl FromIterator<RdfMappedDatatype> for RdfMappedDatatypeSet {
    fn from_iter<I: IntoIterator<Item = RdfMappedDatatype>>(iter: I) -> Self {
        let mut set = Self::EMPTY;
        for datatype in iter {
            set.insert(datatype);
        }
        set
    }
}

impl Serialize for RdfMappedDatatypeSet {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeSeq;
        let mut seq = serializer.serialize_seq(Some(self.len() as usize))?;
        for datatype in self.iter() {
            seq.serialize_element(&datatype)?;
        }
        seq.end()
    }
}
impl<'de> Deserialize<'de> for RdfMappedDatatypeSet {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        // bounded: the catalogue has 44 datatypes; duplicates are rejected below.
        let members = Vec::<RdfMappedDatatype>::deserialize(deserializer)?;
        let mut set = Self::EMPTY;
        for datatype in members {
            if !set.insert(datatype) {
                return Err(serde::de::Error::custom("duplicate mapped datatype"));
            }
        }
        Ok(set)
    }
}

impl RdfMappedDatatype {
    /// Whether no value belongs to both datatypes.
    ///
    /// The three mandatory datatypes are pairwise disjoint.
    #[must_use]
    pub fn is_disjoint_from(self, other: Self) -> bool {
        match (self, other) {
            (Self::Default(a), Self::Default(b)) => a != b,
            (Self::Selected(a), Self::Default(b)) | (Self::Default(b), Self::Selected(a)) => {
                a.is_disjoint_from_default(b)
            }
            (Self::Selected(a), Self::Selected(b)) => a.is_disjoint_from(b),
        }
    }
}

/// A nonempty set of mapped datatypes whose value spaces share a value.
///
/// Serde checks both conditions; the empty or disjoint list is refused.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(transparent)]
pub struct RdfDatatypeIntersection(RdfMappedDatatypeSet);
impl RdfDatatypeIntersection {
    /// The intersection, if the set is nonempty and its members share a value.
    #[must_use]
    pub fn try_new(datatypes: RdfMappedDatatypeSet) -> Option<Self> {
        (!datatypes.is_empty() && datatypes.has_common_value()).then_some(Self(datatypes))
    }

    /// The member datatypes.
    #[must_use]
    pub const fn datatypes(self) -> RdfMappedDatatypeSet {
        self.0
    }
}
impl<'de> Deserialize<'de> for RdfDatatypeIntersection {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let datatypes = RdfMappedDatatypeSet::deserialize(deserializer)?;
        Self::try_new(datatypes).ok_or_else(|| serde::de::Error::custom("datatypes share no value"))
    }
}
