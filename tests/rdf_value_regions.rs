//! Profile regions, capacities and common values of mapped datatype sets.
use rdf_reasoning::{
    Rdf12Datatype, Rdf12ExistentialAxiomId as E, RdfDatatypeIntersection, RdfMappedDatatype as M,
    RdfMappedDatatypeSet as Set, RdfSelectedDatatype as D, RdfValueCapacity as C, XsdDatatype as X,
};

fn s(x: X) -> M {
    M::Selected(D::from_xsd(x).unwrap())
}
fn mapped(selected: &[X]) -> Set {
    Set::with_defaults(selected.iter().map(|x| D::from_xsd(*x).unwrap()))
}
fn set(members: &[M]) -> Set {
    members.iter().copied().collect()
}
fn capacity(map: Set, profile: &[M]) -> Option<C> {
    let profile = set(profile);
    map.regions()
        .into_iter()
        .find(|r| r.profile() == profile)
        .map(|r| r.capacity())
}
const STRING: M = M::Default(Rdf12Datatype::String);

#[test]
fn overlapping_bounded_integers_split_into_three_finite_regions() {
    let map = mapped(&[X::Byte, X::UnsignedByte]);
    assert_eq!(capacity(map, &[s(X::Byte)]), Some(C::Finite(128)));
    assert_eq!(
        capacity(map, &[s(X::Byte), s(X::UnsignedByte)]),
        Some(C::Finite(128))
    );
    assert_eq!(capacity(map, &[s(X::UnsignedByte)]), Some(C::Finite(128)));
    assert_eq!(capacity(map, &[STRING]), Some(C::Infinite));
    // Two mandatory language-string regions, the strings and three integer regions.
    assert_eq!(map.regions().len(), 6);
    let both = set(&[s(X::Byte), s(X::UnsignedByte)]);
    let within: Vec<_> = map
        .regions()
        .into_iter()
        .filter(|r| r.lies_within(both))
        .collect();
    assert_eq!(within.len(), 1);
}

#[test]
fn separated_integer_ranges_merge_by_profile_and_may_leave_no_minimum() {
    let map = mapped(&[X::Integer, X::Byte]);
    assert_eq!(capacity(map, &[s(X::Integer)]), Some(C::Infinite));
    let split = mapped(&[X::Integer, X::NonNegativeInteger, X::NegativeInteger]);
    assert_eq!(capacity(split, &[s(X::Integer)]), None);
    assert_eq!(
        capacity(split, &[s(X::Integer), s(X::NonNegativeInteger)]),
        Some(C::Infinite)
    );
    let decimal = mapped(&[X::Decimal, X::Int]);
    assert_eq!(capacity(decimal, &[s(X::Decimal)]), Some(C::Infinite));
    assert_eq!(
        capacity(decimal, &[s(X::Decimal), s(X::Int)]),
        Some(C::Finite(1 << 32))
    );
}

#[test]
fn finite_spaces_have_exact_identity_counts() {
    let map = mapped(&[
        X::Boolean,
        X::Float,
        X::GMonth,
        X::YearMonthDuration,
        X::DayTimeDuration,
    ]);
    assert_eq!(capacity(map, &[s(X::Boolean)]), Some(C::Finite(2)));
    assert_eq!(
        capacity(map, &[s(X::Float)]),
        Some(C::Finite((1 << 32) - (1 << 24) + 3))
    );
    assert_eq!(capacity(map, &[s(X::GMonth)]), Some(C::Finite(12 * 1682)));
    assert_eq!(
        capacity(map, &[s(X::YearMonthDuration), s(X::DayTimeDuration)]),
        Some(C::Finite(1))
    );
    assert_eq!(capacity(map, &[s(X::YearMonthDuration)]), Some(C::Infinite));
    for x in [
        X::Boolean,
        X::Float,
        X::Double,
        X::GDay,
        X::GMonthDay,
        X::UnsignedLong,
    ] {
        assert!(D::from_xsd(x).unwrap().has_finite_value_space(), "{x:?}");
    }
    for x in [
        X::Integer,
        X::Date,
        X::Time,
        X::GYear,
        X::Duration,
        X::Token,
    ] {
        assert!(!D::from_xsd(x).unwrap().has_finite_value_space(), "{x:?}");
    }
}

#[test]
fn string_derived_datatypes_form_infinite_chain_regions() {
    let map = mapped(&[X::Token, X::NcName]);
    assert_eq!(capacity(map, &[STRING]), Some(C::Infinite));
    assert_eq!(capacity(map, &[STRING, s(X::Token)]), Some(C::Infinite));
    assert_eq!(
        capacity(map, &[STRING, s(X::Token), s(X::NcName)]),
        Some(C::Infinite)
    );
    let value = D::from_xsd(X::Token).unwrap().interpret("ab").unwrap();
    assert_eq!(
        value.profile(map),
        set(&[STRING, s(X::Token), s(X::NcName)])
    );
    let byte = D::from_xsd(X::Byte).unwrap().interpret("5").unwrap();
    assert_eq!(byte.profile(map), Set::EMPTY);
}

#[test]
fn common_values_follow_pairwise_overlap() {
    assert!(set(&[s(X::Byte), s(X::UnsignedByte), s(X::Short)]).has_common_value());
    assert!(!set(&[s(X::NegativeInteger), s(X::NonNegativeInteger)]).has_common_value());
    assert!(set(&[s(X::YearMonthDuration), s(X::DayTimeDuration)]).has_common_value());
    assert!(!set(&[STRING, s(X::Boolean)]).has_common_value());
    assert!(!set(&[STRING, M::Default(Rdf12Datatype::LangString)]).has_common_value());
    assert!(RdfDatatypeIntersection::try_new(Set::EMPTY).is_none());
}

#[test]
fn intersection_witnesses_have_every_member_class_and_checked_serde() {
    let members = set(&[s(X::Byte), s(X::UnsignedByte)]);
    let id = E::SelectedIntersection(RdfDatatypeIntersection::try_new(members).unwrap());
    assert_eq!(id.name(), "selectedIntersection");
    let classes: Vec<_> = id.class_iris().collect();
    assert_eq!(classes, [X::Byte.iri(), X::UnsignedByte.iri()]);
    assert_eq!(id.class_iri(), X::Byte.iri());
    let json = serde_json::to_string(&id).unwrap();
    assert_eq!(serde_json::from_str::<E>(&json).unwrap(), id);
    let bytes = postcard::to_allocvec(&id).unwrap();
    assert_eq!(postcard::from_bytes::<E>(&bytes).unwrap(), id);
    let disjoint = json
        .replace("unsignedByte", "negativeInteger")
        .replace("#byte", "#nonNegativeInteger");
    assert!(serde_json::from_str::<E>(&disjoint).is_err());
    let duplicate = serde_json::to_string(&vec![s(X::Byte), s(X::Byte)]).unwrap();
    assert!(serde_json::from_str::<Set>(&duplicate).is_err());
}
