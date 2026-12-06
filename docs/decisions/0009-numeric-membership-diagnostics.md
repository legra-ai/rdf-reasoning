# ADR 0009: Numeric membership and explicit incompatible-type witnesses

The [OWL 2 RL/RDF datatype rules](https://www.w3.org/TR/2012/REC-owl2-profiles-20121211/#Reasoning_in_OWL_2_RL_and_RDF_Graphs)
`numeric/dt-type2` and `numeric/dt-not-type` use positive membership and
nonmembership evidence for interpreted decimal, float, and double values.
The adapter binds exact literal and datatype IRI keys in the selected graph
scope using the [shared numeric membership operation](0007-numeric-domain-membership.md)
after lexical validation. Unsupported interpretation is an error. Nonmembership
requires evidence for the same literal and datatype.

Membership emits a generalized `rdf:type` assertion. Nonmembership joined
with an asserted `rdf:type` for the same pair emits a binary diagnostic witness.
The executor treats this distinct auxiliary output as inconsistency and controls
reporting and termination. The witness is outside the RDF assertion relation.

The numeric membership contract includes decimal, integer, float, double,
real, and rational. OWL 2 RL excludes `owl:real` and `owl:rational`, so an
OWL 2 RL adapter excludes them even when using general numeric membership.

[`OwlNumericTypeViolation<L>`](https://docs.rs/rdf-reasoning/latest/rdf_reasoning/struct.OwlNumericTypeViolation.html)
owns one caller-defined literal identity, its interpreted value, and the
asserted datatype. `check_assertion` produces a violation only for
nonmembership. Checked JSON and Postcard apply the same invariant and reject
unknown fields or invalid numeric payloads. The adapter establishes lexical
mapping and graph assertion evidence. The library allocates finite rule
metadata and individual diagnostics. Adapters own indexed or streaming
execution and RDF projection.
