# ADR 0042: OWL 2 RL preset

[`Preset::Owl2Rl`](https://docs.rs/rdf-reasoning/latest/rdf_reasoning/enum.Preset.html#variant.Owl2Rl),
with the selector `owl2-rl`, is the part of
[OWL 2 RL](https://www.w3.org/TR/owl2-profiles/#Reasoning_in_OWL_2_RL_and_RDF_Graphs_using_Rules),
together with the RDFS rules, that a finite Datalog program can state. Its program holds:

- the program of [`rdfs`](0039-rdfs-closure-preset.md), 57 axioms and 14 clauses;
- the four families of [ground facts of OWL 2 RL](0012-owl-rl-ground-axioms.md), of which one
  fact, about `xsd:string`, is in `rdfs` too;
- the other 46 flat clauses of `RuleId::ALL`;
- the three clauses for a maximum cardinality of 1, and the twelve that find a contradiction
  without a list. The latter conclude a witness relation and never an RDF fact.

As for `rdfs`, `Preset::exclusions()` names what an executor adds, and this crate defines it
separately:

| Exclusion | Definitions |
| --- | --- |
| `ListRules` | `OwlListRuleId`: a clause for each length of a list |
| `DatatypeSemantics` | Literal typing, value spaces, `OwlDatatypeRuleId` (`dt-eq`, `dt-diff`) and disjoint datatypes |
| `ContainerVocabularySeeding`, `SimpleEntailmentChecking`, `TripleTermTyping` | As for `rdfs` |

An executor that runs all of these implements the 78 rules of the standard. The preset alone
does not claim it.

The cardinality clauses read a relation of literals with the value 0 or 1, which the executor
supplies, so an executor of this program accepts more than triples.
