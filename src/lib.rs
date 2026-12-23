#![doc = include_str!("../README.md")]

mod list;
mod literal;
mod owl_axioms;
mod owl_cardinality;
mod owl_contradictions;
mod owl_datatype_rules;
mod owl_lists;
mod owl_numeric;
mod owl_numeric_membership;
mod owl_numeric_rules;
mod owl_numeric_violation;
mod owlrl;
mod preset;
mod rdf12_axioms;
mod rdf12_container;
mod rdf12_datatype;
mod rdf12_datatype_conflict;
mod rdf12_existential;
mod rdf12_literal;
mod rdf12_occurrence;
mod rdf12_proposition;
mod rdf_json;
mod rdf_xml;
mod rule;

pub use list::{ListRuleId, RDF_LIST_MEMBER_RELATION};
pub use literal::{LITERAL_VALUE_RELATION, LiteralRuleId};
pub use owl_axioms::OwlRlAxiomId;
pub use owl_cardinality::{OWL_ONE_CARDINALITY_RELATION, OwlCardinalityRuleId};
pub use owl_contradictions::{OWL_ZERO_CARDINALITY_RELATION, OwlContradictionRuleId};
pub use owl_datatype_rules::{OWL_LITERAL_VALUE_RELATION, OwlDatatypeRuleId};
pub use owl_lists::{OwlListLengthError, OwlListRuleId};
pub use owl_numeric::{OwlFiniteNumericValue, OwlNumericDatatype, OwlNumericValue};
pub use owl_numeric_membership::{
    OWL_NUMERIC_MEMBER_RELATION, OWL_NUMERIC_NONMEMBER_RELATION,
    OWL_NUMERIC_TYPE_VIOLATION_RELATION, OwlNumericMembershipRuleId,
};
pub use owl_numeric_rules::{OWL_NUMERIC_VALUE_RELATION, OwlNumericRuleId};
pub use owl_numeric_violation::OwlNumericTypeViolation;
pub use owlrl::Owlrl762RuleId;
pub use preset::{Exclusion, Preset, PresetParseError};
pub use rdf_json::{
    RDF_JSON_MAX_BYTES, RDF_JSON_MAX_DEPTH, RDF_JSON_MAX_NODES, RdfJsonError, RdfJsonValue,
};
pub use rdf12_axioms::Rdf12AxiomId;
pub use rdf12_container::{InvalidRdf12ContainerProperty, Rdf12ContainerProperty};
pub use rdf12_datatype::{Rdf12Datatype, Rdf12LexicalError, UnsupportedRdf12Datatype};
pub use rdf12_datatype_conflict::Rdf12DatatypeConflictId;
pub use rdf12_existential::Rdf12ExistentialAxiomId;
pub use rdf12_literal::{RDF12_LITERAL_DATATYPE_RELATION, Rdf12LiteralRuleId};
pub use rdf12_occurrence::{
    RDF12_APPEARING_TERM_RELATION, RDF12_APPEARING_TRIPLE_RELATION, Rdf12OccurrenceRuleId,
};
pub use rdf12_proposition::Rdf12PropositionRuleId;
pub use rule::{RuleId, TRIPLE_RELATION};
pub use xsd_datatypes::{ExactNumber, ExactNumberError};
pub use xsd_datatypes::{NumericLexicalError, XsdNumericDatatype};

#[cfg(test)]
mod rdf_json_tests;

pub use rdf_xml::{
    RDF_XML_LITERAL_MAX_BYTES, RDF_XML_LITERAL_MAX_DEPTH, RDF_XML_LITERAL_MAX_NODES,
    RdfXmlLiteralError, RdfXmlLiteralValue,
};

#[cfg(test)]
mod xsd_boolean_tests;

pub use xsd_datatypes::{XSD_BOOLEAN_MAX_BYTES, XsdBooleanError, XsdBooleanValue};

#[cfg(test)]
mod numeric_requirement_tests;

#[cfg(test)]
mod xsd_string_tests;
#[cfg(test)]
mod xsd_string_transport_tests;

pub use xsd_datatypes::{XSD_STRING_MAX_BYTES, XsdStringDatatype, XsdStringError, XsdStringValue};

#[cfg(test)]
mod xsd_any_uri_tests;

pub use xsd_datatypes::{XSD_ANY_URI_MAX_BYTES, XsdAnyUriError, XsdAnyUriValue};

#[cfg(test)]
mod xsd_binary_tests;
#[cfg(test)]
mod xsd_binary_transport_tests;

pub use xsd_datatypes::{
    XSD_BINARY_MAX_BYTES, XsdBase64BinaryValue, XsdBinaryError, XsdHexBinaryValue,
};

#[cfg(test)]
mod xsd_calendar_tests;

pub use xsd_datatypes::{
    XSD_CALENDAR_MAX_BYTES, XsdCalendarDatatype, XsdCalendarError, XsdCalendarValue,
};

#[cfg(test)]
mod xsd_calendar_transport_tests;

#[cfg(test)]
mod xsd_duration_tests;

pub use xsd_datatypes::{
    XSD_DURATION_MAX_BYTES, XSD_DURATION_MAX_DIGITS, XsdDurationDatatype, XsdDurationError,
    XsdDurationValue,
};

#[cfg(test)]
mod xsd_partial_calendar_tests;

#[cfg(test)]
mod xsd_partial_calendar_transport_tests;

pub use rdf_xml::{
    RDF_XML_CANONICAL_MAX_BYTES, Rdf11XmlCanonicalForm, RdfXmlCanonicalError,
    canonicalize_xml10_fragment_with_namespace_context,
};

#[cfg(test)]
mod rdf12_rounding_tests;

#[cfg(test)]
mod xsd_dispatch_tests;

mod rdf_selected;
pub use rdf_selected::{
    NumericIdentityCase, NumericIdentityPolicy, RdfDatatypeIntersection, RdfMappedDatatype,
    RdfMappedDatatypeSet, RdfSelectedDatatype, RdfSelectedDatatypeConflictId, RdfSelectedValue,
    RdfSelectedValueError, RdfValueCapacity, RdfValueIdentity, RdfValueRegion, RdfValueSpace,
    UnknownNumericIdentityPolicy,
};
#[cfg(test)]
mod rdf_selected_tests;

mod xsd_dispatch;
pub use xsd_dispatch::{
    UnsupportedXsdDatatype, XSD_INTERPRETATION_MAX_BYTES, XsdDatatype, XsdInterpretation,
    XsdInterpretationError, XsdNumericInterpretation, XsdValue,
};

/// Identity of the rule catalogue compiled from this release.
pub const RULE_CATALOGUE_ID: &str = concat!("rdf-reasoning/", env!("CARGO_PKG_VERSION"));

#[cfg(test)]
mod catalogue_identity_tests {
    #[test]
    fn catalogue_identity_reports_the_compiled_package_version() {
        assert_eq!(
            crate::RULE_CATALOGUE_ID,
            format!("rdf-reasoning/{}", env!("CARGO_PKG_VERSION"))
        );
    }
}
