//! GrdfD1 and datatype-class clauses for selected datatypes.
use super::RdfSelectedDatatype;
use crate::rdf12_literal::{
    datatype_class_declarations, datatype_class_definitions, literal_typing_definition,
};
use datalog_structural_model::Rule;

impl RdfSelectedDatatype {
    /// GrdfD1 over validated literal metadata declaring exactly this datatype.
    ///
    /// Supply a premise only after [`Self::interpret`] accepted the lexical form.
    /// Typing a literal by every selected datatype containing its value (for
    /// example `"1"^^xsd:integer` by `xsd:byte`) uses
    /// [`crate::RdfSelectedValue::is_member_of`], not this clause.
    #[must_use]
    pub fn definition(self) -> Rule {
        literal_typing_definition(self.iri())
    }

    /// RDFS declarations: an `rdfs:Datatype` and a subclass of `rdfs:Literal`.
    #[must_use]
    pub const fn class_declarations(self) -> [[&'static str; 3]; 2] {
        datatype_class_declarations(self.iri())
    }

    /// Compile the datatype declarations into checked ground facts.
    #[must_use]
    pub fn class_definitions(self) -> [Rule; 2] {
        datatype_class_definitions(self.class_declarations())
    }
}
