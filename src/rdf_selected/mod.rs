//! One explicit catalogue of optional datatypes outside the mandatory RDF 1.2 map.
mod conflict;
mod datatype;
mod region;
mod relation;
mod rule;
mod serde_iri;
mod set;
mod value;
pub use conflict::{RdfMappedDatatype, RdfSelectedDatatypeConflictId};
pub use datatype::RdfSelectedDatatype;
pub use region::{RdfValueCapacity, RdfValueRegion};
pub use relation::RdfValueSpace;
pub use set::{RdfDatatypeIntersection, RdfMappedDatatypeSet};
pub use value::{RdfSelectedValue, RdfSelectedValueError};
