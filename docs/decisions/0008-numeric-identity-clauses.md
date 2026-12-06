# ADR 0008: Share restricted numeric dt-eq and dt-diff clauses

The [OWL 2 RL/RDF datatype rules](https://www.w3.org/TR/2012/REC-owl2-profiles-20121211/#Reasoning_in_OWL_2_RL_and_RDF_Graphs)
derive equality and difference from literal data values. The checked
`numeric/dt-eq` and `numeric/dt-diff` clauses apply to interpreted decimal,
float, and double values. Their qualified identifiers name that exact domain.

The `OWL_NUMERIC_VALUE_RELATION` auxiliary relation associates each exact
source literal key with its [interpreted OWL numeric identity](0007-numeric-domain-membership.md).
Adapters validate lexical forms, supply the full selected numeric literal
domain, and preserve key injectivity across value spaces, signed zeros,
infinities, and NaN. A hash, unknown-value sentinel, source spelling,
compatibility mathematical key, or transport byte sequence provides no
semantic identity guarantee by itself.

Equality joins two literal keys through one value identity and emits
`owl:sameAs`. Difference joins each literal to its own key and compares the
keys by structural `Ne` before emitting `owl:differentFrom`. Both rules emit
generalized triples for both pair orders. Equality includes self-pairs and
difference requires distinct values. The auxiliary relation supplies all
premises without an unrelated assertion anchor.

Adapters own graph scope, indices, and execution. Equivalent indexed kernels
can answer the same queries. Pair output can grow quadratically, so pair
materialization belongs outside the library. Adapters preserve generalized
results through inference and project to standard RDF at the output boundary.
