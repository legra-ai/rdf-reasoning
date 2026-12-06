# ADR 0014: Flat OWL contradiction clauses as explicit diagnostic relations

[`OwlContradictionRuleId`](https://docs.rs/rdf-reasoning/latest/rdf_reasoning/enum.OwlContradictionRuleId.html)
identifies seven [OWL 2 RL/RDF contradiction rules](https://www.w3.org/TR/2012/REC-owl2-profiles-20121211/#Reasoning_in_OWL_2_RL_and_RDF_Graphs).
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

Each premise requires positive evidence in the selected source scope.
`eq-diff1` matches asserted or derived `owl:sameAs` and
`owl:differentFrom` for the same ordered pair. Consistency checking includes
the selected equality closure. Joins preserve exact term identity and require
only the premises and guards specified by the clause.

The executor explicitly admits the diagnostic relation and controls bounded
reporting and termination. Witnesses have relation-set identity and stay
outside RDF assertion output. Ordering, multiplicity, explanations, and
provenance are caller policies. The library stores only finite rule metadata:
seven rules with at most three body atoms and four head operands. Checked JSON
and Postcard reject unsafe heads and unknown identities.
