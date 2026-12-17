//! GrdfD1 over explicit, validated literal-metadata premises.
use crate::{Rdf12Datatype, TRIPLE_RELATION, rule::Pattern};
use datalog_structural_model::{Atom, ConstantSymbol, Literal, PredicateSymbol, Rule, Term};
use xsd_datatypes::XsdNumericDatatype;

/// Auxiliary metadata relation `(exact_literal_key, declared_datatype_iri)`.
///
/// The adapter selects source, target-context or recursively occurring literals
/// in its immutable semantic scope. It validates standard metadata and recognized
/// lexical forms before exposing positive premises. Unknown encountered datatypes
/// remain opaque and do not match any default-map GrdfD1 definition.
///
/// These premises are not asserted RDF triples. Preserve occurrence/origin and
/// lexical-validation evidence separately; never fabricate graph premises or
/// project this auxiliary relation into RDF output. Unsupported relation binding
/// must fail explicitly before execution. Positive Datalog syntax admission alone
/// does not certify literal inspection, UTF-8 validation or semantic execution.
pub const RDF12_LITERAL_DATATYPE_RELATION: &str = "urn:rdf-reasoning:rdf12-literal-datatype";

/// Parameterized literal rules for the mandatory default RDF 1.2 datatype map.
///
/// This is separate from existing restricted presets. Every GrdfD1 instance fixes
/// its recognized datatype as a constant; input `rdf:type rdfs:Datatype` assertions
/// cannot extend recognition. Metadata inspection and execution remain caller-owned.
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
pub enum Rdf12LiteralRuleId {
    /// Infer generalized literal membership for one default recognized datatype.
    #[serde(rename = "grdf-d1")]
    GrdfD1(Rdf12Datatype),
}

impl Rdf12LiteralRuleId {
    /// Exactly three instances, one for each mandatory default datatype.
    pub const ALL: &'static [Self] = &[
        Self::GrdfD1(Rdf12Datatype::String),
        Self::GrdfD1(Rdf12Datatype::LangString),
        Self::GrdfD1(Rdf12Datatype::DirLangString),
    ];

    /// Standard clause name; semantic identity also includes [`Self::datatype`].
    #[must_use]
    pub const fn name(self) -> &'static str {
        "grdf-d1"
    }

    /// The exact recognized datatype parameter of this clause instance.
    #[must_use]
    pub const fn datatype(self) -> Rdf12Datatype {
        match self {
            Self::GrdfD1(datatype) => datatype,
        }
    }

    /// Construct the checked one-premise generalized literal-typing clause.
    ///
    /// The same rule can consume validated source or target-context metadata,
    /// according to the caller's explicit entailment phase. It does not choose
    /// that phase, certify consistency or introduce an existential witness.
    #[must_use]
    pub fn definition(self) -> Rule {
        literal_typing_definition(self.datatype().iri())
    }
}

/// Opt-in generalized literal typing for the selectable XSD numeric datatypes.
///
/// `xsd:int` is derived from `xsd:integer`: its value space is a subset of the
/// integer (and decimal) space, so equal values share one identity across them.
///
/// Supply a premise only after checking the declared datatype's lexical mapping.
/// The premise uses RDF term identity. Use the separate literal-value relation
/// for substitutions based on a checked shared numeric value. Float and double
/// values follow `xsd-datatypes`: signed zeros are distinct, each floating space
/// has one NaN and out-of-range lexical forms map to the signed infinities.
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "kebab-case")]
pub enum RdfNumericLiteralRuleId {
    /// GrdfD1 for explicitly recognized `xsd:integer`.
    Integer,
    /// GrdfD1 for explicitly recognized `xsd:decimal`.
    Decimal,
    /// GrdfD1 for explicitly recognized binary32 `xsd:float`.
    Float,
    /// GrdfD1 for explicitly recognized binary64 `xsd:double`.
    Double,
    /// GrdfD1 for explicitly recognized `xsd:int`, derived from `xsd:integer`.
    ///
    /// Its values are the integers from -2147483648 through 2147483647; they are
    /// the same decimal-space values that `xsd:integer` and `xsd:decimal` denote.
    Int,
}

impl RdfNumericLiteralRuleId {
    /// Every selectable numeric clause, in canonical order.
    pub const ALL: [Self; 5] = [
        Self::Integer,
        Self::Decimal,
        Self::Float,
        Self::Double,
        Self::Int,
    ];

    /// The shared XSD numeric datatype supplying lexical mapping and value identity.
    #[must_use]
    pub const fn xsd_datatype(self) -> XsdNumericDatatype {
        match self {
            Self::Integer => XsdNumericDatatype::Integer,
            Self::Decimal => XsdNumericDatatype::Decimal,
            Self::Float => XsdNumericDatatype::Float,
            Self::Double => XsdNumericDatatype::Double,
            Self::Int => XsdNumericDatatype::Int,
        }
    }

    /// Select a clause by its shared XSD datatype; other numeric types have none.
    #[must_use]
    pub fn from_xsd_datatype(datatype: XsdNumericDatatype) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|id| id.xsd_datatype() == datatype)
    }

    /// Select a clause by its exact, case-sensitive datatype IRI.
    #[must_use]
    pub fn from_datatype_iri(iri: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|id| id.datatype_iri() == iri)
    }

    /// The selected XML Schema datatype.
    #[must_use]
    pub const fn datatype_iri(self) -> &'static str {
        self.xsd_datatype().iri()
    }

    /// The primitive XSD value space containing every value of this datatype.
    #[must_use]
    pub const fn value_space(self) -> RdfNumericValueSpace {
        match self {
            Self::Integer | Self::Decimal | Self::Int => RdfNumericValueSpace::Decimal,
            Self::Float => RdfNumericValueSpace::Float,
            Self::Double => RdfNumericValueSpace::Double,
        }
    }

    /// Whether no value belongs to both datatypes (distinct primitive value spaces).
    #[must_use]
    pub fn is_disjoint_from(self, other: Self) -> bool {
        self.value_space() != other.value_space()
    }

    /// Construct GrdfD1 over validated metadata for the selected datatype.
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

    /// Report membership in both the selected numeric and mandatory datatype.
    ///
    /// The caller supplies a dedicated unary diagnostic relation for this pair.
    /// Evaluate over the source closure and retain both premises as evidence.
    #[must_use]
    pub fn conflict_definition(self, other: Rdf12Datatype, relation: &str) -> Rule {
        crate::rdf12_datatype_conflict::datatype_conflict_definition(
            [self.datatype_iri(), other.iri()],
            relation,
        )
    }
}

/// Primitive XSD 1.1 numeric value spaces; distinct spaces share no value.
///
/// Integer values are decimal values. Float and double are separate IEEE spaces,
/// disjoint from decimal and from each other, so `"1"^^xsd:float` never equals
/// `"1"^^xsd:double` or `"1"^^xsd:decimal`.
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "kebab-case")]
pub enum RdfNumericValueSpace {
    /// The exact decimal space, including every integer.
    Decimal,
    /// The binary32 floating space.
    Float,
    /// The binary64 floating space.
    Double,
}

/// RDFS declarations of one selected datatype class.
pub(crate) const fn datatype_class_declarations(datatype_iri: &str) -> [[&str; 3]; 2] {
    [
        [datatype_iri, "rdf:type", "rdfs:Datatype"],
        [datatype_iri, "rdfs:subClassOf", "rdfs:Literal"],
    ]
}

/// Compile selected datatype class declarations into checked ground facts.
pub(crate) fn datatype_class_definitions(declarations: [[&str; 3]; 2]) -> [Rule; 2] {
    declarations.map(|[subject, predicate, object]| {
        let head = Atom {
            predicate: PredicateSymbol::new(TRIPLE_RELATION),
            terms: vec![
                Term::Constant(ConstantSymbol::new(subject)),
                Pattern::term(predicate),
                Pattern::term(object),
            ],
        };
        Rule::try_new(head, Vec::new())
            .expect("selected datatype declarations must be checked safe Datalog facts")
    })
}

pub(crate) fn literal_typing_definition(datatype_iri: &str) -> Rule {
    let literal = Pattern::term("?literal");
    let datatype = Term::Constant(ConstantSymbol::new(datatype_iri));
    // bounded: three head terms and two terms in one fixed metadata premise.
    let head = Atom {
        predicate: PredicateSymbol::new(TRIPLE_RELATION),
        terms: vec![literal.clone(), Pattern::term("rdf:type"), datatype.clone()],
    };
    let metadata = Atom {
        predicate: PredicateSymbol::new(RDF12_LITERAL_DATATYPE_RELATION),
        terms: vec![literal, datatype],
    };
    Rule::try_new(head, vec![Literal::Positive(metadata)])
        .expect("GrdfD1 definitions must be checked safe Datalog")
}
