# ADR 0013: Exact RDFS subclass preset

[`Preset::RdfsSubclass`](https://docs.rs/rdf-reasoning/latest/rdf_reasoning/enum.Preset.html#variant.RdfsSubclass)
selects exactly two checked RDFS rules in deterministic order. `rdfs9`
inherits class membership along subclass edges, and `rdfs11` makes subclass
edges transitive. Parsing and serialization use the selector `rdfs-subclass`.

The preset explicitly excludes the other structural RDFS rules, OWL rules,
axioms, datatype and container rules, simple entailment, equality, lists,
cardinality, and inconsistency rules. The broader `rdfs-core` selector
defines its own fourteen-clause selection. Checked JSON and Postcard preserve
the exact selection and exclusions and reject unsupported names and malformed
selection objects.

The executor admits the required tuple domain and capabilities and owns
execution, graph scope, provenance, and storage.
