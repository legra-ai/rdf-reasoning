# ADR 0017: Explicit default-map generalized literal typing

[`GrdfD1`](https://www.w3.org/TR/2026/CRD-rdf12-semantics-20260924/#entailment-rules)
types a validated recognized literal by its datatype. The checked
`Rdf12LiteralRuleId::GrdfD1(Rdf12Datatype)` definition has one instance per
[default datatype](0016-rdf12-default-datatypes.md). Its identity combines
the clause name with the exact datatype. Externally tagged checked Serde
preserves the parameter as its full IRI.

Each clause reads one trusted auxiliary premise,
`RDF12_LITERAL_DATATYPE_RELATION(literal, datatype)`, and emits
`(literal, rdf:type, datatype)` in the generalized triple relation. The
selected datatype is a constant in both tuples. Graph assertions about
`rdfs:Datatype` carry no authority to configure datatype recognition.

The adapter supplies the exact literal key and declared datatype after
structural and recognized lexical validation in the selected immutable
source, target, or recursive occurrence scope. Occurrence, metadata validity,
and origin belong to the evidence. Auxiliary tuples stay outside user RDF.
Source consistency and target feasibility use independently scoped evidence.

An executor must admit the auxiliary relation and verify its binding and
execution. The library allocates three checked clauses with two premise
terms and three head terms each. Adapters supply streaming or indexed
bindings and preserve generalized consequences through output projection.
