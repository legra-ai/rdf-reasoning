# ADR 0018: Finite RDF 1.2 nonempty-class descriptors

[`Rdf12ExistentialAxiomId`](https://docs.rs/rdf-reasoning/latest/rdf_reasoning/enum.Rdf12ExistentialAxiomId.html)
describes the classes that must have a member under
[RDF 1.2 Semantics §§8.1.1 and 9.2.1](https://www.w3.org/TR/2026/CRD-rdf12-semantics-20260924/).
RDF selects three `rdfD1a` requirements, one per
[default datatype](0016-rdf12-default-datatypes.md). RDFS also selects
`rdfs14a` for `rdfs:Proposition`. The requirements apply even to an empty
source. Graph declarations and opaque datatype IRIs cannot extend the map.

Each descriptor identifies the clause and class through `name()` and
`class_iri()`. Checked nested JSON and Postcard preserve the datatype
parameter and reject unsupported identities. Descriptors express existential
requirements outside ordinary Datalog rules, whose head variables require
bindings.

The executor allocates a fresh scoped blank witness once per descriptor and
immutable attempt or snapshot. Caller storage preserves the binding for
idempotent reuse across fixed-point iterations. A witness expresses
existence without choosing a fixed user IRI, a Skolem IRI, or a canonical
literal. Distinct witness keys imply no distinct denotations.

Evidence identifies the descriptor, ground membership tuple, semantic scope,
and input origin. The unconditional semantic requirement supplies the
justification. The executor verifies scoped existential matching with bounded
resources and surfaces read and resource errors explicitly.
