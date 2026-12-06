# ADR 0022: Portable authored entailment regression data

The [RDF 1.2 entailment fixture manifest](https://github.com/legra-ai/rdf-reasoning/blob/main/tests/fixtures/rdf12-entailment.json)
provides independently authored regression cases for consumers of the shared
rules. The JSON manifest records format 1, a positive fixture revision,
semantic and Turtle editions, a dual license, and authored provenance. It
selects default-map RDFS at the root. Official conformance evidence has a
separate contract.

Each stable case ID carries self-contained source and target Turtle documents,
an expected Boolean entailment, and the required semantic capabilities.
Blank-node scopes are independent between documents. Within one document,
repeated labels share identity across nesting. Distinct target blanks can
map to the same denotation. Capability tags identify the operations required
to run a case. Expected results serve as assertions against observed results.

Typed Serde validates manifest identity, finite bounds, unique IDs and tags,
and rejects unknown fields or capabilities. Consumers independently parse
the Turtle and execute the cases. Unsupported capabilities, parse failures,
I/O, cancellation, and budget exhaustion are explicit outcomes outside
Boolean entailment. Consumers verify authoritative async access to evicted
asserted and inferred facts.

The crate package includes the fixture JSON byte for byte. Package checks
verify the archived payload and exercise tests against the extracted data.

## References

- [RDF 1.2 Semantics](https://www.w3.org/TR/2026/CRD-rdf12-semantics-20260924/)
- [RDF 1.2 Turtle](https://www.w3.org/TR/2026/WD-rdf12-turtle-20261111/)
