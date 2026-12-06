# ADR 0019: Explicit generalized proposition constructor

[`Grdfs14`](https://www.w3.org/TR/2026/CRD-rdf12-semantics-20260924/#entailment-rules)
constructs a proposition from a property, a subject resource, and an object
resource. `Rdf12PropositionRuleId::Grdfs14` supplies one checked rule
identified as `grdfs14`. Three positive premises bind the operands. The head
types a triple term as `rdfs:Proposition`. The triple term's inner atom uses
`TRIPLE_RELATION` as its relation symbol and holds subject, predicate, and
object in that order.

The executor preserves generalized operand identities through binding.
For example, a literal that acquires `rdf:Property` membership can occupy
the predicate position in a generalized term. Nested triple terms retain
their identities and their contents stay outside the assertion relation.
The standard RDF projection applies at the output boundary.

The runtime explicitly admits triple-term construction and bounds
construction over a selected immutable snapshot. It supplies the required
typing and source, target, and substitution vocabulary, including prerequisites
from [recursive occurrences](0021-rdf12-occurrence-rules.md) and core rules.
Occurrence and construction must have bounded feedback. The clause specifies
the construction consequence. The executor owns scheduling and conformance.

Evidence retains the exact rule ID, three ground premises, semantic phase,
snapshot, and input origin. Runtime checks the [Datalog model](https://github.com/legra-ai/datalog-structural-model)
nesting limit after substitution. Wrapping a term can exceed the limit even
when the rule template passes validation. A nesting error aborts the operation.
Checked JSON and Postcard reject unbound nested variables.
