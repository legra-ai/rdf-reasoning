# ADR 0014: Flat OWL contradiction clauses as explicit diagnostic relations

[`OwlContradictionRuleId`](https://docs.rs/rdf-reasoning/latest/rdf_reasoning/enum.OwlContradictionRuleId.html)
identifies twelve [OWL 2 RL/RDF contradiction rules](https://www.w3.org/TR/2012/REC-owl2-profiles-20121211/#Reasoning_in_OWL_2_RL_and_RDF_Graphs).
Each checked positive Datalog rule emits a diagnostic witness, a tuple of
exact bound RDF terms in a dedicated non-RDF relation under
`urn:rdf-reasoning:owl-violation:`.

| Clause | Witness operands |
| --- | --- |
| eq-diff1 | x, y |
| prp-irp | p, x |
| prp-asyp | p, x, y |
| prp-pdw | p1, p2, x, y |
| cax-dw | c1, c2, x |
| cls-com | c1, c2, x |
| cls-nothing2 | x |
| prp-npa1 | n, i1, p, i2 |
| prp-npa2 | n, i, p, lt |
| cls-maxc1 | c, p, u, y |
| cls-maxqc1 | c, p, d, u, y |
| cls-maxqc2 | c, p, u, y |

`n` is the negative property assertion and `c` the restriction, so a report can name
the statement that was violated.

The cardinality clauses have the constant `"0"^^xsd:nonNegativeInteger`. A literal
constant stands for its value, not for one spelling, so the clauses join the unary
relation `OWL_ZERO_CARDINALITY_RELATION` instead. The adapter interprets literals
and supplies those with the value 0, such as `"00"^^xsd:nonNegativeInteger` and
`"0"^^xsd:integer`.

Each premise requires positive evidence in the selected source scope.
`eq-diff1` matches asserted or derived `owl:sameAs` and
`owl:differentFrom` for the same ordered pair. Consistency checking includes
the selected equality closure. Joins preserve exact term identity and require
only the premises and guards specified by the clause.

The executor explicitly admits the diagnostic relation and controls bounded
reporting and termination. Witnesses have relation-set identity and stay
outside RDF assertion output. Ordering, multiplicity, explanations, and
provenance are caller policies. The library stores only finite rule metadata:
twelve rules with at most seven body atoms and five head operands. Checked JSON
and Postcard reject unsafe heads and unknown identities.
