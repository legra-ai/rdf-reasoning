# ADR 0015: Explicit finite RDF 1.2 vocabulary seeds

RDF and RDFS reasoning must conform to
[RDF 1.2 Semantics](https://www.w3.org/TR/2026/CRD-rdf12-semantics-20260924/)
and [RDF Schema 1.2](https://www.w3.org/TR/2026/WD-rdf12-schema-20261112/).
The [RDF 1.2 vocabulary seed catalog](https://docs.rs/rdf-reasoning/latest/rdf_reasoning/enum.Rdf12AxiomId.html)
supplies ground axioms as checked Datalog facts. Ground axioms contain no
variables and supply vocabulary facts independent of the input graph. The
catalog stores the fixed axioms and derives container membership axioms from
individual IRIs to keep materialization bounded.

## Fixed vocabulary

The catalog defines nine RDF declarations and forty-one RDFS declarations
for non-container vocabulary, including the property, domain, and range of
`rdf:reifies` and the subclass axiom for `rdfs:Proposition`. A third family
declares `xsd:string`, `rdf:langString`, and `rdf:dirLangString` as
instances of `rdfs:Datatype`, supplying the `rdfs1` instances for the
[default datatype map](0016-rdf12-default-datatypes.md). Datatype recognition
and literal interpretation have their own contracts.

`Rdf12AxiomId` identifies each family. Proof identity consists of the
family and exact ground triple. Restricted reasoning presets select explicit
subsets of rules.

## Container membership vocabulary

[`Rdf12ContainerProperty`](https://docs.rs/rdf-reasoning/latest/rdf_reasoning/struct.Rdf12ContainerProperty.html)
validates an owned or borrowed absolute IRI. The IRI consists of the exact
RDF namespace followed by an underscore and the ASCII decimal representation
of a positive integer without leading zeros. Lexical validation permits
arbitrarily long suffixes without converting them to machine integers.
Checked nested JSON and Postcard use the same constructor and reject invalid
names and unknown fields.

The catalog holds at most forty-one fixed clauses per family. Each selected
container IRI yields four clauses: one RDF property declaration and three
RDFS declarations for membership property type, domain, and range.

## Executor responsibilities

Appendix A closure uses container IRIs relevant to the entailment target
and uses `rdf:_1` as a witness when that selection is empty. The executor
accounts for recursively occurring terms and applies the target's literal,
type, and resource rules, including
[the denotation condition for target triple terms](0023-target-term-denotation.md).

Finite materialization supplies vocabulary facts. Source-to-target entailment
also requires all applicable semantic conditions, including existential
target matching. Adapters own source traversal, deduplication, bounded
working storage, blank-node and graph scope, target matching, and atomic
publication. Conformance requires the normative conditions and independent
official tests.
