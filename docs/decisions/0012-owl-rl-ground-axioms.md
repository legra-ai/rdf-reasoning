# ADR 0012: Explicit finite OWL-RL ground axioms

[`OwlRlAxiomId`](https://docs.rs/rdf-reasoning/latest/rdf_reasoning/enum.OwlRlAxiomId.html)
selects unconditional facts for the four empty-body rule families in
[OWL 2 Profiles §4.3](https://www.w3.org/TR/2012/REC-owl2-profiles-20121211/#Reasoning_in_OWL_2_RL_and_RDF_Graphs):
`prp-ap`, `cls-thing`, `cls-nothing1`, and `dt-type1`.
The facts use the shared generalized triple relation and contain up to 32
ground clauses per family, independent of the input graph.

The facts declare the nine
[built-in annotation properties](https://www.w3.org/TR/2012/REC-owl2-syntax-20121211/#Annotation_Properties),
type `owl:Thing` and `owl:Nothing` as classes, and declare the 32 datatypes
in the [OWL 2 RL datatype map](https://www.w3.org/TR/2012/REC-owl2-profiles-20121211/#Entities_3).
The map includes `rdf:PlainLiteral` and excludes `owl:real` and
`owl:rational`. A class declaration states class identity. Individual
membership and datatype interpretation require their own rules. RDF and RDFS
axioms have separate selection.

Adapters select these facts explicitly and own capability admission, graph
scope, execution, and atomic publication. JSON and Postcard preserve checked
identifiers and ground clauses and reject unknown IDs and malformed shapes.
