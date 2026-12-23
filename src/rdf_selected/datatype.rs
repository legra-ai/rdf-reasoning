//! Exact selectors: every RDF-compatible XSD datatype and the optional RDF datatypes.
use crate::XsdDatatype;

/// One explicitly selectable datatype outside the mandatory RDF 1.2 datatype map.
///
/// The selectable XSD datatypes are the RDF 1.2 Semantics list of XSD 1.1
/// datatypes usable in D-entailment, except `xsd:string`, which the mandatory
/// map already recognizes. `rdf:XMLLiteral` and `rdf:JSON` are the optional RDF
/// datatypes. `rdf:PlainLiteral` is not in RDF 1.2 Semantics; the datatype map of
/// OWL 2 RL has it. Encountering one of these IRIs in a graph never selects it; a
/// caller passes the selection explicitly. Serde uses the exact datatype IRI.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum RdfSelectedDatatype {
    /// One XML Schema datatype other than `xsd:string`.
    Xsd(XsdDatatype),
    /// `rdf:XMLLiteral`, whose values are normalized DOM fragments.
    XmlLiteral,
    /// `rdf:JSON`, whose values are RDF 1.2 JSON values.
    Json,
    /// `rdf:PlainLiteral`, whose values are those of `xsd:string` and `rdf:langString`.
    PlainLiteral,
}

impl RdfSelectedDatatype {
    /// The exact IRI of `rdf:XMLLiteral`.
    pub const XML_LITERAL_IRI: &'static str =
        "http://www.w3.org/1999/02/22-rdf-syntax-ns#XMLLiteral";
    /// The exact IRI of `rdf:JSON`.
    pub const JSON_IRI: &'static str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#JSON";
    /// The exact IRI of `rdf:PlainLiteral`.
    pub const PLAIN_LITERAL_IRI: &'static str =
        "http://www.w3.org/1999/02/22-rdf-syntax-ns#PlainLiteral";

    /// Every selectable datatype in stable catalogue order.
    pub const ALL: [Self; 41] = [
        Self::Xsd(XsdDatatype::Decimal),
        Self::Xsd(XsdDatatype::Integer),
        Self::Xsd(XsdDatatype::Float),
        Self::Xsd(XsdDatatype::Double),
        Self::Xsd(XsdDatatype::NonPositiveInteger),
        Self::Xsd(XsdDatatype::NegativeInteger),
        Self::Xsd(XsdDatatype::Long),
        Self::Xsd(XsdDatatype::Int),
        Self::Xsd(XsdDatatype::Short),
        Self::Xsd(XsdDatatype::Byte),
        Self::Xsd(XsdDatatype::NonNegativeInteger),
        Self::Xsd(XsdDatatype::UnsignedLong),
        Self::Xsd(XsdDatatype::UnsignedInt),
        Self::Xsd(XsdDatatype::UnsignedShort),
        Self::Xsd(XsdDatatype::UnsignedByte),
        Self::Xsd(XsdDatatype::PositiveInteger),
        Self::Xsd(XsdDatatype::NormalizedString),
        Self::Xsd(XsdDatatype::Token),
        Self::Xsd(XsdDatatype::Language),
        Self::Xsd(XsdDatatype::Name),
        Self::Xsd(XsdDatatype::NcName),
        Self::Xsd(XsdDatatype::NmToken),
        Self::Xsd(XsdDatatype::DateTime),
        Self::Xsd(XsdDatatype::DateTimeStamp),
        Self::Xsd(XsdDatatype::Date),
        Self::Xsd(XsdDatatype::Time),
        Self::Xsd(XsdDatatype::GYear),
        Self::Xsd(XsdDatatype::GYearMonth),
        Self::Xsd(XsdDatatype::GMonth),
        Self::Xsd(XsdDatatype::GDay),
        Self::Xsd(XsdDatatype::GMonthDay),
        Self::Xsd(XsdDatatype::Duration),
        Self::Xsd(XsdDatatype::YearMonthDuration),
        Self::Xsd(XsdDatatype::DayTimeDuration),
        Self::Xsd(XsdDatatype::Boolean),
        Self::Xsd(XsdDatatype::HexBinary),
        Self::Xsd(XsdDatatype::Base64Binary),
        Self::Xsd(XsdDatatype::AnyUri),
        Self::XmlLiteral,
        Self::Json,
        Self::PlainLiteral,
    ];

    /// Select an XSD datatype; `xsd:string` is mandatory and not selectable.
    #[must_use]
    pub fn from_xsd(datatype: XsdDatatype) -> Option<Self> {
        (datatype != XsdDatatype::String).then_some(Self::Xsd(datatype))
    }

    /// Select by exact, case-sensitive datatype IRI, without aliases.
    #[must_use]
    pub fn from_iri(iri: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|datatype| datatype.iri() == iri)
    }

    /// The exact datatype IRI.
    #[must_use]
    pub const fn iri(self) -> &'static str {
        match self {
            Self::Xsd(datatype) => datatype.iri(),
            Self::XmlLiteral => Self::XML_LITERAL_IRI,
            Self::Json => Self::JSON_IRI,
            Self::PlainLiteral => Self::PLAIN_LITERAL_IRI,
        }
    }

    /// Stable diagnostic name: the IRI local name, prefixed for RDF datatypes.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Xsd(datatype) => {
                let iri = datatype.iri();
                &iri["http://www.w3.org/2001/XMLSchema#".len()..]
            }
            Self::XmlLiteral => "rdf-XMLLiteral",
            Self::Json => "rdf-JSON",
            Self::PlainLiteral => "rdf-PlainLiteral",
        }
    }

    /// Position in [`Self::ALL`], the canonical order of conflict pairs.
    #[must_use]
    pub fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|candidate| *candidate == self)
            .expect("every selectable datatype is catalogued")
    }
}

impl PartialOrd for RdfSelectedDatatype {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for RdfSelectedDatatype {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.index().cmp(&other.index())
    }
}
