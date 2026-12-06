# ADR 0004: Model reachable list membership as an auxiliary relation

The [OWL 2 RL/RDF list rules](https://www.w3.org/TR/owl2-profiles/#Reasoning_in_OWL_2_RL_and_RDF_Graphs)
`cls-int2`, `cls-uni`, `cls-oo`, `scm-int`, and `scm-uni` join a list
declaration to members reachable from its own list. A binary auxiliary relation
associates a list node with each member reached directly by an `rdf:first` edge
or recursively by following `rdf:rest`.

[`ListRuleId::ALL`](https://docs.rs/rdf-reasoning/latest/rdf_reasoning/enum.ListRuleId.html)
identifies these checked clauses separately from the flat triple-only
`RuleId::ALL` inventory. Adapters must implement the declared auxiliary
relation exactly or reject it. Indexed traversal or an equivalent native
property path can supply the relation. Adapters own storage, indexing, and
fixed-point evaluation.

Reachability follows the declared edges through dangling or branching
structures. Cycles have a finite least fixed point on finite input. The caller
checks list well-formedness and applies profile-specific errors.
