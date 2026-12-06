# ADR 0016: RDF 1.2 default datatype recognition and lexical validity

[RDF 1.2 datatype interpretations](https://www.w3.org/TR/2026/CRD-rdf12-semantics-20260924/#D_interpretations)
require recognition of `xsd:string`, `rdf:langString`, and
`rdf:dirLangString`. [`Rdf12Datatype`](https://docs.rs/rdf-reasoning/latest/rdf_reasoning/enum.Rdf12Datatype.html)
identifies these three mandatory datatypes and serializes their full IRIs.
The default map treats unrecognized encountered IRIs as opaque. A request to
recognize an unsupported IRI fails. A consumer validates that its map
contains all three mandatory datatypes.

The shared `validate_lexical` predicate borrows UTF-8 text or fragments.
For `xsd:string`, [XML 1.1 Char](https://www.w3.org/TR/2006/REC-xml11-20060816/#charsets)
permits nonzero C0 characters and excludes NUL, U+FFFE, and U+FFFF. Rust
strings supply Unicode scalar values. Validation preserves source spelling
and term identity.

The [RDF structural model](https://github.com/legra-ai/rdf-structural-model)
validates datatype and facet pairing, language tags, ASCII case-folded tag
identity, and direction. Structurally valid language and directional strings
admit all lexical payloads. The `xsd:string` character restriction applies
only to that datatype.

An invalid `xsd:string` reports the first invalid character and a
fragment-relative `u64` byte offset. JSON and Postcard reject diagnostics
whose character satisfies XML 1.1. Streaming adapters own UTF-8 decoding,
offset accumulation, source identity, and source or target error policy.
They establish graph evidence and consistency separately from lexical
validity.
