# ADR 0003: Version reference quirks separately from standard semantics

[`Owlrl762RuleId`](https://docs.rs/rdf-reasoning/latest/rdf_reasoning/enum.Owlrl762RuleId.html)
identifies eight flat schema clauses from
[`owlrl` 7.6.2's schema routine](https://owl-rl.readthedocs.io/en/stable/_modules/owlrl/OWLRL.html#OWLRL_Semantics).
They suppress selected reflexive conclusions and give `rdf:Property`
self-equivalence alongside object and datatype properties. Standard rule
identities denote their full generalized consequences.

Each compatibility clause derives from a standard clause with an exact-term
`Ne` guard or an additional property-equivalence conclusion. The shared Datalog
constructor checks each rule. `Ne` compares structural term identity.
JSON and Postcard use checked versioned identities and reject unknown or
unversioned forms.

An adapter selects the reference clauses explicitly and implements their exact
filters. The clauses specify relational consequences. The adapter owns
witness multiplicity, callback ordering, storage, round scheduling, and Python
API lifecycle. Standard presets select standard clauses.
