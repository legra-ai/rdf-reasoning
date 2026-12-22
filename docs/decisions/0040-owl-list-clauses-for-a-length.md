# ADR 0040: OWL list clauses as rules for one list length

Twelve clauses of
[OWL 2 RL/RDF](https://www.w3.org/TR/2012/REC-owl2-profiles-20121211/#Reasoning_in_OWL_2_RL_and_RDF_Graphs)
have a premise `LIST[?l, ?m1, ..., ?mn]`, which stands for the `2n` triples of a list. How
many premises such a clause has depends on the data, so it is not one Datalog rule.
[ADR 0004](0004-positive-list-clauses.md) covers five of them with a membership relation.
That cannot express a clause that needs every member at once: `cls-int1`, `prp-spo2` and
`prp-key`.

`OwlListRuleId::rules(n)` constructs the rules of a clause for lists of length `n`, with
the list triples written out as the recommendation does:

| Clauses | Rules for a length `n` |
| --- | --- |
| `prp-spo2`, `prp-key`, `cls-int1` | 1 |
| `cls-int2`, `cls-uni`, `cls-oo`, `scm-int`, `scm-uni` | `n` |
| `prp-adp`, `cax-adc`, `eq-diff2`, `eq-diff3` | `n(n - 1) / 2` |

- The rules are plain positive Datalog over triples. An executor finds the lists of a
  graph, and applies the rules for the lengths that occur. It can also use them as the
  definition that a faster method has to agree with.
- Every match has the triples of the list among its premises, so a proof is complete.
- The variables have fixed names, so a caller can bind the cells and members of a list.
- An empty list matches nothing, as in the recommendation, which numbers members from 1.
- The last four conclude `false`. Their heads are diagnostic relations, as in
  [ADR 0014](0014-flat-owl-contradiction-witnesses.md).
- The iterator makes one rule at a time.
- The shared model allows 1,024 premises in a rule. `longest()` is the number of members
  that this leaves for a clause, and a longer list gives a typed error. An executor needs
  a method of its own for such a list.

`OwlCardinalityRuleId` adds the three clauses for a maximum cardinality of 1. They need no
list. The literal 1 is a relation that the adapter supplies, as the literal 0 is in ADR
0014.
