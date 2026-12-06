# ADR 0020: Positive default-map datatype conflicts

The [RDF 1.2 datatype interpretations](https://www.w3.org/TR/2026/CRD-rdf12-semantics-20260924/#D_interpretations)
assign distinct value spaces to strings, language pairs, and directional
triples. One member in two of these datatype classes makes the source
inconsistent. [The default recognition map](0016-rdf12-default-datatypes.md)
fixes which classes this decision covers.

`Rdf12DatatypeConflictId` enumerates the unordered pairs
`xsd:string`/`rdf:langString`, `xsd:string`/`rdf:dirLangString`, and
`rdf:langString`/`rdf:dirLangString`. Each checked positive clause joins
two `rdf:type` premises with fixed class IRIs and emits the exact shared
member key in a dedicated unary diagnostic relation. Its name identifies a
library diagnostic. Graph datatype declarations, different keys, and missing
premises provide no conflict evidence. The diagnostic stays outside RDF.

The executor checks selected source closure before admitting target context.
Source closure includes [source-scoped nonempty-class witnesses](0018-rdf12-existential-requirements.md)
and derived memberships. Evidence preserves both exact ground memberships,
the diagnostic ID, scope, and derivation. Lexical validity and unsupported
recognition follow their own source or target policies.

The executor reads authoritative asserted and inferred membership, including
evicted facts, through bounded asynchronous access. It reports cancellation,
read errors, and budget exhaustion explicitly. The library allocates finite
rule metadata. Checked nested JSON and Postcard reject unsafe rule heads.
