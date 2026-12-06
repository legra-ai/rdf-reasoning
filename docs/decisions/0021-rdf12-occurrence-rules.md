# ADR 0021: Trusted recursive RDF 1.2 occurrence relations

[RDF 1.2 appearing triples and terms](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-rdf-terms)
include components nested in triple terms. `Rdf12OccurrenceRuleId`
supplies two checked clauses. `rdfD2` reads the trusted auxiliary tuple
`appearing-triple(subject, predicate, object)` and types the predicate
`rdf:Property`. `rdfs4` reads `appearing-term(term)` and types the term
`rdfs:Resource`. These are the exact serialized clause names, and `ALL`
selects both source rules.

Source roots are assertions and source-derived tuples from the selected
snapshot. Traversal includes the subject, predicate, object, and the
components of nested triple terms. The adapter preserves generalized term
identity. A datatype IRI within literal metadata needs its own syntactic
occurrence to qualify. Trusted auxiliary evidence records the root, recursive
path, role, snapshot, and origin. Quoted contents and assertions using an
auxiliary relation IRI supply no asserted evidence for that relation.

Under [RDF 1.2 Semantics Appendix A](https://www.w3.org/TR/2026/CRD-rdf12-semantics-20260924/),
target context selects `rdfs4` from this pair. Atomic terms and validated
literal values supply resource evidence. A whole target triple term requires
[established denotation](0023-target-term-denotation.md). The adapter still
traverses its nested components. Target context supplies neither source
assertions nor source consistency evidence. Source and target blank scopes
are distinct at every depth, and repeated target blanks share one
existential matching key.

Adapters traverse authoritative immutable snapshots asynchronously with bounded
path, work, and nesting budgets. A cache miss requires checking the
authoritative selected view. Read, cancellation, resource, and unsupported
term errors abort the operation. Occurrence and construction feedback must
be bounded. Executors own scheduling and conformance.
