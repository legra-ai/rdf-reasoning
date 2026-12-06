# ADR 0024: Ordinary schema countermodel contract

A negative entailment answer for ordinary data under default-map RDFS requires
a justified countermodel, an interpretation that satisfies the source and
falsifies the target. This contract covers the admitted source fragment
below, under [RDF 1.2 Semantics §§5, 8 and 9](https://www.w3.org/TR/2026/CRD-rdf12-semantics-20260924/).
An ordinary predicate has an IRI outside the RDF, RDFS, and XSD namespaces.

For example, consider this source:

```turtle
@prefix : <urn:example:> .
@prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .

:a :p :b .
:p rdfs:subPropertyOf :q .
:r rdfs:domain :C .
:q rdfs:domain :C .
:q rdfs:range :D .
:C rdfs:subClassOf :D .
```

This entails `:a :q :b`, membership of `:a` and `:b` in `:D`, property typing
of `:q` and `:r`, and class typing of `:C` and `:D`. It does not entail
`:a :r :b`. Adding the single source edge `:q rdfs:subPropertyOf :r` changes
that last answer to true. The domain declaration makes `:r` a property, so
absence of property typing cannot explain the negative case.

## Source admission for the model

The source is a standard RDF graph without literals. It can contain data with
ordinary predicates, scoped blank nodes, and nested object triple terms. It can
also contain these schema statements as asserted triples:

- `p subPropertyOf q`, with ordinary named `p` and `q`.
- `C subClassOf D`, with ordinary named `C` and `D`.
- `p domain C` and `p range C`, with ordinary named property and class names.
- A normative subject's `rdf:type` membership in an ordinary named class.
- An ordinary named property's explicit `rdf:type rdf:Property` declaration.
- The fixed Resource-to-Class and Proposition-to-Property
  subclass statements, when present.

Other asserted reserved-predicate roots are outside this contract. In
particular, custom schema edges into reserved predicates or fixed datatype,
Literal, Datatype or ContainerMembershipProperty classes are not admitted.
Standard names may occur as data components or inside quoted triple terms;
quoted schema is not asserted schema. Additional datatype maps are not selected.

These guards matter. A subproperty edge into `rdf:type` can turn data pairs into
type assertions; an edge out of a reserved predicate can copy standard metadata
into an ordinary relation. A class constrained into a fixed datatype cannot
generally be assigned the universal extension used below.

## Countermodel construction

Use distinct named denotations and fresh source blank atoms, preserving the fixed
mandatory datatype objects and literal values. Close the universe under a free,
injective ternary constructor. Choose the same set for properties (`IP`), classes (`IC`), and resources
(`IR`), so every appearing triple term is defined. Distinct denotations are choices in this countermodel.

Give every ordinary class the full resource set `IR` as its extension.
Retain the exact default datatype value spaces and give `rdfs:Literal`
the set of literal values `LV` as its extension. Datatype contains the three recognized datatype
objects, ContainerMembershipProperty contains the canonical `rdf:_n`
denotations, and Proposition contains exactly the constructor image.
Resource, Class and Property have extension `IR`. Class and binary property
extensions are independent.

Form the reflexive transitive closure of the asserted ordinary subproperty
edges. For each ordinary predicate `q`, its binary extension contains exactly
the source ordinary-data endpoint pairs asserted under a predicate `p` from
which `q` is reachable. Define the standard subproperty relation with identity
on `IR`, its required reserved edges and the ordinary closure. The named ordinary
and reserved edges cannot concatenate because custom schema endpoints are
ordinary. The resulting property extensions satisfy every inclusion condition.

Define type membership from the class extensions. Include all asserted ordinary
subclass edges, any admitted fixed source subclass edges and the required
standard subclass pairs in the generators of the transitive subclass relation.
All ordinary-class inclusions hold between universal extensions. Include
the admitted ordinary domain/range pairs alongside the standard axioms; their
ordinary class extensions contain every required endpoint. The standard
meta-domain/range constraints still hold. The narrow Literal ranges of
label/comment and Proposition range of reifies apply to empty binary extensions.
Keep other reserved binary extensions empty except type, subclass, subproperty,
domain and range. The nonidentity standard subproperty edges have empty binary
extensions at their endpoints. Standard class inclusions preserve their fixed
subsets of `IR` and `LV`.
Thus this is a default-map RDFS interpretation satisfying every admitted source.

For the example, the ordinary graph has `p -> q` and no incoming
path carrying data to `r`. Choose property extensions `IEXT(p) = IEXT(q) = {(a,b)}` and
`IEXT(r) = {}`. The universal extensions of `C` and `D` satisfy their declarations
and inclusion. The source is true and `a r b` is false. Adding `q -> r` requires
the data pair in `r`, which explains the positive bridge control.

The same construction justifies a broader ordinary-target criterion: complete
consistent matching against the source data propagated along the admitted
subproperty graph. If no target instance exists there, fresh atoms and injective
triple-term decomposition provide a countermodel. A matching instance is a sound
positive proof through subproperty inference. Failure of an ordinary-predicate
projection can refute a larger target; projection success does not settle its
remaining standard constraints.

## Executor obligations

Ordinary target matching must use the complete selected ordinary property
extension. The executor computes it through justified core closure or
equivalent complete reachability, including edges inferred from source
data. A property or triple-term certificate must include the property
evidence from admitted subproperty endpoints and domain and range subjects.
A certificate with a narrower property base applies only to its own
admitted sources.

Source admission and absence proofs use authoritative selected snapshots,
including evicted asserted or inferred facts. Read failures, cancellation,
exceeded budgets, and incomplete closure are errors. Adapters stream,
spill, or explicitly bound reachability and inferred working state.
Quoted contents stay outside asserted roots. Consumers verify late failures
and persisted insert, delete, and reload transitions.

[Portable regression cases](0022-authored-entailment-fixtures.md) exercise
the negative and positive bridge outcomes. The countermodel establishes
source consistency and an ordinary-data decision criterion for this
fragment. General class-membership decisions and full RDFS conformance
require their applicable semantic evidence.
