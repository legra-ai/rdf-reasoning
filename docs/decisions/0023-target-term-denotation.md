# ADR 0023: Whole-term admission in target resource context

A triple term in an entailment target supplies a whole-term
`rdfs:Resource` premise only when source evidence or validated construction
establishes its denotation. [RDF 1.2 triple-term interpretation](https://www.w3.org/TR/2026/CRD-rdf12-semantics-20260924/)
defines the interpretation function `IT` on `IR × IP × IR`, where `IR` is
the resource domain and `IP` is the set of properties. The predicate must
denote a property.

[Occurrence traversal](0021-rdf12-occurrence-rules.md) still visits nested
components. Atomic resources and validated literals can supply contextual
resource evidence in independently scoped source and target blank namespaces.
The adapter preserves established source facts. A predicate's occurrence in
the target supplies no `rdfD2` property evidence. Quoted contents stay
unasserted. Deferred denotation is pending work, and authoritative read or
resource failures are errors.

For example, the source `rdfs:Resource rdfs:subClassOf rdfs:Class` makes
every resource a class. The target `_:x rdfs:subClassOf <<( :a :q :b )>>`
requires the triple term to denote. The source need not make `:q` a
property. Seeding whole-term resource membership from the target alone
would manufacture class membership and a reflexive subclass proof. When
an actual source assertion contains that same triple term, its established
resource membership can support the reflexive consequence.
