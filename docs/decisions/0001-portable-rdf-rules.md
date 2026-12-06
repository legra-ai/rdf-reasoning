# ADR 0001: Portable RDF rules, independent of execution

`rdf-reasoning` defines RDF vocabulary semantics and named rule selections as
checked rules in the [Datalog structural model](https://github.com/legra-ai/datalog-structural-model),
which describes rules over named relations. Adapters supply term identities,
graph scope, storage, scheduling, and execution. Rules operate directly on RDF
tuples.

A [preset](https://docs.rs/rdf-reasoning/latest/rdf_reasoning/enum.Preset.html)
names an exact finite selection of rules and explicit exclusions. A complete
profile must satisfy its standard, including the applicable axioms, datatype
semantics, and inconsistency rules, with independent conformance evidence.
Adapters may compress equivalent terms into representatives only when the
observable equality generation, reflexivity, and substitution consequences
agree with the selected rules.

The shared assertion relation has three positions: subject, predicate, and object.
It allows variables in predicate position and handles schema assertions in the
same closure as data assertions. Adapters preserve generalized tuples through
reasoning and project to standard RDF at the output boundary. Term keys
distinguish RDF terms, including literal lexical forms and blank-node scope.
Extension terms are opaque unless a selected rule defines their semantics.

The library allocates finite metadata and uses checked Serde for text and binary
transport. Adapters own graph data and reject unsupported capabilities
explicitly. Datalog language admission and RDF adapter validation each check
their own contract.
