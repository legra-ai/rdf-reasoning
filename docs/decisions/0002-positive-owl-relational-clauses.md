# ADR 0002: Share positive OWL relational clauses independently of backend plans

The [OWL 2 RL/RDF rules](https://www.w3.org/TR/owl2-profiles/#Reasoning_in_OWL_2_RL_and_RDF_Graphs)
define consequences over RDF graphs. The
[`RuleId` catalog](https://docs.rs/rdf-reasoning/latest/rdf_reasoning/enum.RuleId.html)
provides checked positive Datalog clauses for equality, functional and equivalent
properties, value restrictions, equivalent-class membership, and schema
consequences. Each conclusion of a multi-conclusion rule has its own single-head
clause. `RuleId::ALL` exposes the full deterministic flat inventory.

Standard relational clauses preserve reflexivity and generalized
subject and predicate replacement. [Versioned reference behavior](0003-versioned-reference-schema-clauses.md)
uses separate identities. Adapters may use indexed execution when independent
tests establish equivalent consequences and observation boundaries. The catalog
supplies metadata and leaves graph storage and execution to adapters.

The restricted relational-core selections contain sixty clauses with equality
and fifty without the ten dedicated OWL equality clauses. The latter omits both
equality generation from property characteristics and equality application.
Ordinary identity-based joins still apply. Checked Serde preserves the exact
selection and exclusions. Each profile name requires its specified semantics
and independent conformance evidence.
