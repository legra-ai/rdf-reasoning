# ADR 0024: Ordinary schema regression cases and a countermodel contract

Accepted for authored regression data and the explicitly bounded semantic
contract below. No executor, new rule, selector or public Rust API is added.

## The measured gap

Revision 4 appends four cases to revision 3's unchanged twenty cases. The source
of three cases is:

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

An unchanged `inference-engine` executor at
`6fee17d210582804db794a2dc11afab9605eb5dc` executed the proposed data in an
isolated source export. Only test manifest identity/count checks were adapted.
The original twenty and the three new positive controls passed; the new negative
returned `Unsupported(CompleteEntailmentDecision)`. A regression requiring its
actual negative verdict failed. This is a missing decision certificate, not a
demonstrated false engine verdict. Expected fixture values only grade observed
results; they never select execution steps.

## Source admission for the model

The source is literal-free normative RDF. An ordinary IRI is outside the RDF,
RDFS and XSD namespaces. This contract admits ordinary-predicate data, including
scoped blanks and nested object triple terms, and these asserted schema roots:

- `p subPropertyOf q`, with ordinary named `p` and `q`.
- `C subClassOf D`, with ordinary named `C` and `D`.
- `p domain C` and `p range C`, with ordinary named property and class names.
- A normative subject's `rdf:type` membership in an ordinary named class.
- An ordinary named property's explicit `rdf:type rdf:Property` declaration.
- The previously defined fixed Resource-to-Class and Proposition-to-Property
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
injective ternary constructor. Choose `IP = IC = IR`, so every appearing triple
term is defined. This is one allowed model, not a unique-name requirement.

Give every ordinary class extension `IR`. Retain the exact default datatype
value spaces and `Literal = LV`. Datatype contains the three recognized datatype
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
All new ordinary-class inclusions hold between universal extensions. Include
the admitted ordinary domain/range pairs alongside the standard axioms; their
ordinary class extensions contain every required endpoint. The standard
meta-domain/range constraints still hold. The narrow Literal ranges of
label/comment and Proposition range of reifies apply to empty binary extensions.
Keep other reserved binary extensions empty except type, subclass, subproperty,
domain and range. The nonidentity standard subproperty edges have empty binary
extensions at their endpoints. Standard class inclusions preserve their fixed
subsets of `IR` and `LV`.
Thus this is a default-map RDFS interpretation satisfying every admitted source.

For the concrete negative case, the ordinary graph has `p -> q` and no incoming
path carrying data to `r`. Choose `IEXT(p) = IEXT(q) = {(a,b)}` and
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

## Implementation obligations

Do not merely broaden the old source whitelist. Its asserted-only projection
would incorrectly refute a derived edge such as `a q b`. Matching must use the
appropriate complete ordinary property extension, through a justified core
closure or equivalent complete reachability procedure.

Selective property and triple-term certificates also need a broader
required-property base: subproperty endpoints and domain/range property subjects
are properties even when they never appear as data predicates or explicit
property declarations. Alternatively keep those certificates gated to their
narrower admitted sources. The metamodel positive control protects this boundary.

All source admission and absence proofs use authoritative selected snapshots,
including evicted asserted/inferred facts where relevant to that selected view.
Read failures, cancellation, exceeded budgets and incomplete closure are errors,
not negative decisions. Reachability and inferred working state must be streamed,
spilled or explicitly bounded with errors; the shared crate collects no graph.
Quoted contents are never promoted to asserted roots. Consumers must separately
test late failures and persisted insert/delete/reload transitions.

The shared metadata tests validate identity, the negative/bridge pairing and
JSON/Postcard transport. They do not parse Turtle or execute these proofs. This
is a source-consistency model and ordinary-data criterion for the admitted
fragment, not a complete consistency classifier, general class-membership
decision procedure or full RDFS certification. Official conformance remains
separate from these independently authored cases.

Sources:
- [RDF 1.2 Semantics, pinned 24 September 2026 draft, sections 5, 8 and 9](https://www.w3.org/TR/2026/CRD-rdf12-semantics-20260924/).
- [ADR 0001: portable rules and adapter responsibilities](0001-portable-rdf-rules.md).
- [ADR 0022: authored fixture data and consumer execution](0022-authored-entailment-fixtures.md).
