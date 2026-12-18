//! One explicit catalogue of optional datatypes outside the mandatory RDF 1.2 map.
mod conflict;
mod datatype;
mod relation;
mod rule;
mod serde_iri;
mod value;
pub use conflict::{RdfMappedDatatype, RdfSelectedDatatypeConflictId};
pub use datatype::RdfSelectedDatatype;
pub use relation::RdfValueSpace;
pub use value::{RdfSelectedValue, RdfSelectedValueError};
