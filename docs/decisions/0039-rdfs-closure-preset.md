# ADR 0039: RDFS closure preset

[`Preset::Rdfs`](https://docs.rs/rdf-reasoning/latest/rdf_reasoning/enum.Preset.html#variant.Rdfs),
with the selector `rdfs`, is the part of the finite RDFS closure of
[RDF 1.2 Semantics](https://www.w3.org/TR/2026/CRD-rdf12-semantics-20260924/),
Appendix A, that a positive Datalog program can state. Its program holds:

- the three finite axiom families of [ADR 0015](0015-rdf12-vocabulary-seeds.md),
  53 ground facts;
- the four axioms of `rdf:_1`, which the standard adds when no container
  property occurs;
- the fourteen clauses of `rdfs-core`.

`rdfs-core` keeps its selection. It has consumers that need the structural
clauses alone, over graphs that already hold the axioms they need.

Four parts of the closure have premises or conclusions outside positive Datalog
over RDF triples. `Preset::exclusions()` names them, and this crate defines each
one separately:

| Exclusion | Definitions |
| --- | --- |
| `DatatypeSemantics` | Literal typing clauses, selected datatypes, value spaces and conflicts |
| `ContainerVocabularySeeding` | `Rdf12ContainerProperty` for every other `rdf:_n` in the graph |
| `SimpleEntailmentChecking` | `Rdf12ExistentialAxiomId` blank witnesses; matching a target |
| `TripleTermTyping` | `Rdf12OccurrenceRuleId` for nested terms; `Rdf12PropositionRuleId` |

`Equality` is excluded as in the other presets without OWL equality clauses.

An executor that runs these definitions together computes the full finite
closure. The preset alone does not claim it.
