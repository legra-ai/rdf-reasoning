# ADR 0035: Shared XSD lexical and value foundation

The [`xsd-datatypes`](https://github.com/legra-ai/xsd-datatypes) crate owns the
checked XSD lexical mappings, their value types, generic exact-number
representation and XML 1.1 character/name predicates used by `rdf-reasoning`.
The foundation has no dependency on RDF graphs, Datalog, storage or execution.
`rdf-reasoning` re-exports the shared types directly, so an interpreted value
has one type identity across the dependency boundary.

The XSD foundation owns sixteen numeric selectors, boolean, the seven string-family selectors, binary,
anyURI, the nine calendar selectors and the three duration selectors. Original
lexical provenance, checked text/binary deserialization, per-family value
identity and typed resource refusals follow the
[shared coverage contract](https://github.com/legra-ai/xsd-datatypes/blob/v0.1.0-alpha.3/docs/coverage.md).
`ExactNumber` supplies mathematical compatibility keys, independently of OWL
primitive-space identity and RDF term identity. The RDF string validator
translates the shared character error into its RDF diagnostic while preserving
the first invalid character and fragment-relative byte offset.

`rdf-reasoning` owns RDF recognition maps and RDF-only datatypes, including
language/direction, JSON and XMLLiteral semantics. The optional
[39-selector interpreter](0034-optional-xsd-interpretation.md) owns full-IRI
selection and checked dispatch transport. It delegates nonnumeric requests to
the shared mappers and numeric requests through the OWL facade to the shared
numeric mapper. OWL-specific
real/rational membership, primitive numeric identity, numeric diagnostics and
inference rules belong to the OWL/RDF layer. `OwlNumericValue` wraps a checked
`XsdNumericValue`; its borrowed standard-value view and checked-value constructor
permit interoperation without reparsing or an independent primitive identity
codec. `OwlFiniteNumericValue` applies the finite-only OWL admission policy. The
OWL datatype selector retains its real/rational entries and transport, while
standard selector IRIs, lexical errors, derived ranges and primitive transport
are delegated to the XSD foundation. Using the shared foundation does
not extend a recognition map or activate an inference preset.

The public API and shipped regression tests must prove that the re-exported
values are the same Rust types as the foundation's values and that shared
validation preserves lexical admission, serialization and resource distinctions.
RDF map and OWL numeric controls must continue to exercise their independent
policies. The dependency uses a compatible registry requirement and a reproducible lockfile; packaging tests resolve
and execute the same published foundation without local path or Git patches.
