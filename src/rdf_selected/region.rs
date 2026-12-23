//! Profile regions: the partition of mapped values by exact datatype membership.
use super::{RdfMappedDatatype, RdfMappedDatatypeSet, RdfSelectedDatatype, RdfValueSpace};
use crate::{Rdf12Datatype, XsdDatatype as X};

/// How many values a region holds, as XSD 1.1 value identity counts them.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RdfValueCapacity {
    /// Exactly this many values.
    Finite(u128),
    /// Infinitely many values.
    Infinite,
}
impl RdfValueCapacity {
    /// Whether at least `count` distinct values exist.
    #[must_use]
    pub const fn admits(self, count: u128) -> bool {
        match self {
            Self::Finite(size) => size >= count,
            Self::Infinite => true,
        }
    }

    const fn plus(self, other: Self) -> Self {
        match (self, other) {
            (Self::Finite(a), Self::Finite(b)) => match a.checked_add(b) {
                Some(sum) => Self::Finite(sum),
                None => Self::Infinite,
            },
            _ => Self::Infinite,
        }
    }
}

/// The nonempty set of values whose mapped memberships are exactly `profile`.
///
/// Relative to a datatype map, every value of a mapped datatype lies in exactly
/// one region; two values in one region are typed by the same mapped datatypes.
/// A resource typed by the datatypes `T` can denote exactly the values of the
/// regions whose profile includes `T`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RdfValueRegion {
    profile: RdfMappedDatatypeSet,
    capacity: RdfValueCapacity,
}
impl RdfValueRegion {
    /// The mapped datatypes containing every value of the region, and no other.
    #[must_use]
    pub const fn profile(self) -> RdfMappedDatatypeSet {
        self.profile
    }

    /// The number of values in the region.
    #[must_use]
    pub const fn capacity(self) -> RdfValueCapacity {
        self.capacity
    }

    /// Whether a resource typed by `typing` may denote a value of this region.
    #[must_use]
    pub const fn lies_within(self, typing: RdfMappedDatatypeSet) -> bool {
        typing.is_subset_of(self.profile)
    }
}

impl RdfMappedDatatypeSet {
    /// The profile regions of this datatype map, in canonical profile order.
    ///
    /// Capacities follow the XSD 1.1 value identities of [`super::RdfSelectedValue`]:
    /// `boolean` has 2 values; a bounded integer interval its width; `float` and
    /// `double` keep both zeros and one NaN (`2^32 - 2^24 + 3` and
    /// `2^64 - 2^53 + 3`); `gMonth`, `gDay` and `gMonthDay` combine 12, 31 and
    /// 366 dates with 1682 timezone choices (none, or −14:00 to +14:00 in
    /// minutes). The zero duration is the only value of both
    /// `yearMonthDuration` and `dayTimeDuration`. Every other region is infinite.
    #[must_use]
    pub fn regions(self) -> Vec<RdfValueRegion> {
        // bounded: one entry per atomic class of the finite catalogue.
        let mut regions: Vec<RdfValueRegion> = Vec::new();
        for class in Class::all(self) {
            let profile: Self = self.iter().filter(|d| class.lies_in(*d)).collect();
            if profile.is_empty() {
                continue;
            }
            match regions.iter_mut().find(|r| r.profile == profile) {
                Some(region) => region.capacity = region.capacity.plus(class.capacity()),
                None => regions.push(RdfValueRegion {
                    profile,
                    capacity: class.capacity(),
                }),
            }
        }
        regions.sort_by_key(|r| r.profile);
        regions
    }
}

impl super::RdfSelectedValue {
    /// The datatypes of `map` whose value spaces contain this value.
    #[must_use]
    pub fn profile(&self, map: RdfMappedDatatypeSet) -> RdfMappedDatatypeSet {
        map.iter()
            .filter(|d| self.is_member_of_mapped(*d))
            .collect()
    }
}

impl RdfSelectedDatatype {
    /// Whether the value space is finite: `boolean`, bounded integers, `float`,
    /// `double`, `gMonth`, `gDay` and `gMonthDay`.
    ///
    /// A model cannot give arbitrarily many distinct terms fresh values here.
    #[must_use]
    pub fn has_finite_value_space(self) -> bool {
        RdfMappedDatatypeSet::from_iter([RdfMappedDatatype::Selected(self)])
            .regions()
            .iter()
            .all(|r| r.capacity != RdfValueCapacity::Infinite)
    }
}

// Disjoint atomic value classes covering every mapped value space; each lies
// entirely inside or outside every mapped datatype of the map it was built for.
#[derive(Clone, Copy, Debug)]
enum Class {
    LangString,
    DirLangString,
    // Strings whose smallest string-derived datatype is this one.
    String(X),
    NonIntegerDecimal,
    Integers(Option<i128>, Option<i128>),
    Duration { months: bool, seconds: bool },
    DateTime { timezone: bool },
    Space(RdfValueSpace),
}

const STRING_CHAIN: [X; 7] = [
    X::String,
    X::NormalizedString,
    X::Token,
    X::NmToken,
    X::Name,
    X::NcName,
    X::Language,
];

impl Class {
    // bounded: fixed spaces plus one integer interval per map breakpoint.
    fn all(map: RdfMappedDatatypeSet) -> Vec<Self> {
        use RdfValueSpace as S;
        let mut classes = vec![Self::LangString, Self::DirLangString];
        classes.extend(STRING_CHAIN.map(Self::String));
        classes.push(Self::NonIntegerDecimal);
        classes.extend(Self::intervals(map));
        for (months, seconds) in [(true, true), (true, false), (false, true), (false, false)] {
            classes.push(Self::Duration { months, seconds });
        }
        classes.extend([true, false].map(|timezone| Self::DateTime { timezone }));
        classes.extend(
            [
                S::Float,
                S::Double,
                S::Boolean,
                S::HexBinary,
                S::Base64Binary,
                S::AnyUri,
                S::Date,
                S::Time,
                S::GYear,
                S::GYearMonth,
                S::GMonth,
                S::GMonthDay,
                S::GDay,
                S::XmlLiteral,
                S::Json,
            ]
            .map(Self::Space),
        );
        classes
    }

    // The integers split at every bound of the map's integer datatypes.
    fn intervals(map: RdfMappedDatatypeSet) -> Vec<Self> {
        // bounded: two breakpoints per mapped integer datatype.
        let mut points: Vec<i128> = map
            .iter()
            .filter_map(|d| match d {
                RdfMappedDatatype::Selected(s) => s.integer_bounds(),
                RdfMappedDatatype::Default(_) => None,
            })
            .flat_map(|(lo, hi)| [lo, hi.map(|hi| hi + 1)])
            .flatten()
            .collect();
        points.sort_unstable();
        points.dedup();
        let mut intervals = Vec::with_capacity(points.len() + 1);
        let mut lower = None;
        for point in points {
            intervals.push(Self::Integers(lower, Some(point - 1)));
            lower = Some(point);
        }
        intervals.push(Self::Integers(lower, None));
        intervals
    }

    fn capacity(self) -> RdfValueCapacity {
        use RdfValueCapacity::{Finite, Infinite};
        const TIMEZONES: u128 = 1 + 2 * 840 + 1;
        match self {
            Self::Integers(Some(lo), Some(hi)) => Finite((hi - lo + 1) as u128),
            Self::Duration {
                months: false,
                seconds: false,
            } => Finite(1),
            Self::Space(space) => match space {
                RdfValueSpace::Boolean => Finite(2),
                RdfValueSpace::Float => Finite((1 << 32) - (1 << 24) + 3),
                RdfValueSpace::Double => Finite((1 << 64) - (1 << 53) + 3),
                RdfValueSpace::GMonth => Finite(12 * TIMEZONES),
                RdfValueSpace::GDay => Finite(31 * TIMEZONES),
                RdfValueSpace::GMonthDay => Finite(366 * TIMEZONES),
                _ => Infinite,
            },
            _ => Infinite,
        }
    }

    fn lies_in(self, datatype: RdfMappedDatatype) -> bool {
        let selected = match datatype {
            RdfMappedDatatype::Default(Rdf12Datatype::String) => {
                return matches!(self, Self::String(_));
            }
            RdfMappedDatatype::Default(Rdf12Datatype::LangString) => {
                return matches!(self, Self::LangString);
            }
            RdfMappedDatatype::Default(Rdf12Datatype::DirLangString) => {
                return matches!(self, Self::DirLangString);
            }
            RdfMappedDatatype::Selected(selected) => selected,
        };
        let xsd = match selected {
            RdfSelectedDatatype::Xsd(xsd) => xsd,
            RdfSelectedDatatype::XmlLiteral => {
                return matches!(self, Self::Space(RdfValueSpace::XmlLiteral));
            }
            RdfSelectedDatatype::Json => return matches!(self, Self::Space(RdfValueSpace::Json)),
            RdfSelectedDatatype::PlainLiteral => {
                return matches!(self, Self::LangString | Self::String(_));
            }
        };
        match self {
            Self::LangString | Self::DirLangString => false,
            Self::String(level) => {
                level != X::String
                    && RdfSelectedDatatype::Xsd(level).is_subset_of(RdfSelectedDatatype::Xsd(xsd))
            }
            Self::NonIntegerDecimal => xsd == X::Decimal,
            Self::Integers(lo, hi) => {
                xsd == X::Decimal
                    || selected.integer_bounds().is_some_and(|(b_lo, b_hi)| {
                        RdfSelectedDatatype::at_least(lo, b_lo)
                            && RdfSelectedDatatype::at_most(hi, b_hi)
                    })
            }
            Self::Duration { months, seconds } => match xsd {
                X::Duration => true,
                X::YearMonthDuration => !seconds,
                X::DayTimeDuration => !months,
                _ => false,
            },
            Self::DateTime { timezone } => match xsd {
                X::DateTime => true,
                X::DateTimeStamp => timezone,
                _ => false,
            },
            Self::Space(space) => selected.value_space() == space,
        }
    }
}
