# rdf-reasoning

[![Crates.io](https://img.shields.io/crates/v/rdf-reasoning.svg)](https://crates.io/crates/rdf-reasoning)
[![Documentation](https://docs.rs/rdf-reasoning/badge.svg)](https://docs.rs/rdf-reasoning)
[![Downloads](https://img.shields.io/crates/d/rdf-reasoning.svg)](https://crates.io/crates/rdf-reasoning)
[![CI](https://github.com/legra-ai/rdf-reasoning/actions/workflows/ci.yml/badge.svg)](https://github.com/legra-ai/rdf-reasoning/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](LICENSE-MIT)

Portable RDF entailment rule definitions, compiled to
[`datalog-structural-model`](https://github.com/legra-ai/datalog-structural-model).

The name means **reasoning over RDF graphs**. RDF supplies the shared data model
and baseline semantics; RDFS and OWL add schema and ontology semantics. This
repository groups reusable RDFS and RDF-based OWL entailment rules and presets
under that common graph foundation, including the planned Horst variants.

Each preset identifies its own rules and exclusions. Keeping them together
allows consumers to reuse one catalogue while selecting the semantics they
support. RDF data types live in
[`rdf-structural-model`](https://github.com/legra-ai/rdf-structural-model), and
the generic rule representation lives in `datalog-structural-model`.

## Intended scope and current support

The goal is a shared semantic foundation for RDF/RDFS 1.2 and the practically
useful, rule-based OWL 2 reasoning variants: OWL 2 RL/RDF, precisely specified
Horst variants, and other explicitly defined rule profiles where they serve
real applications. SHACL 1.2 reasoning is also an intended part of this shared
semantic foundation, with its supported inference and rule semantics to be
specified explicitly alongside the RDF/OWL profiles. This does not imply that
SHACL validation alone provides reasoning or that SHACL 1.2 reasoning is already
implemented here. Complete OWL 2 DL reasoning is outside the current goal.
This is the intended direction, not a claim that these profiles are complete
today. The table below lists the exact presets currently implemented; separate
axiom, datatype and diagnostic APIs do not automatically expand those presets.
Full profile names become available only when their semantic contract is
implemented and tested.

Custom Datalog rules are also part of the intended reasoning foundation, but
they differ from the predefined RDF/OWL profiles. A profile selects standard
entailment rules; a custom Datalog program expresses application-defined rules
over named relations, which may include the RDF triple relation. It does not
need an RDF/OWL selector name.

[`datalog-structural-model`](https://github.com/legra-ai/datalog-structural-model)
provides typed facts, rules and programs, safety validation, stratification, and
checked Serde serialization. Its `DatalogProfile::positive()` and
`DatalogProfile::stratified()` describe language capabilities, including whether
stratified negation is admitted; they are distinct from this crate's RDF/OWL
entailment presets. Consumers can combine custom rules with a preset's generated
`Program` and validate the combined program against the executor's capabilities.

These crates provide shared rule definitions and representation. They do not
provide a textual Datalog parser or an execution runtime. Each consuming
reasoner must implement the selected semantics and reject unsupported
capabilities before execution. A construct being representable in the model
does not establish execution support in every reasoner.

Custom programs may represent ordered `BindExpr::Coalesce` operands using the
exact `BindingKind::Coalesce` capability. An implementing evaluator selects the
first operand that succeeds and skips later operands; no successful operand
means the expression is undefined. Static checks still inspect every operand
for variable safety, nested requirements, structural limits, and termination.
The new exhaustive enum variant requires explicit handling when adopting the
shared model. This does not change any RDF/OWL preset or establish execution
support in a consuming reasoner.

Custom expressions can retain scalar computations inside Boolean predicates,
select branches with `BindExpr::If`, and compare exact term identity with
`BuiltinFilter::SameTerm`. Each operation and nested operand requires its exact
capability. `Eq` support does not admit `SameTerm`. Static validation inspects
both conditional branches even when an evaluator would select only one.
Boolean predicate operands use `BuiltinFilter<BindExpr>`; body filters retain
the default `BuiltinFilter<Term>` type. Consumers matching binding or filter
enums exhaustively must handle the new variants or reject them explicitly.
These representation changes do not implement evaluation or expand a preset.

A complete scalar filter condition can use `BindExpr::If` to select the
adapter's actual Boolean true/false terms into a fresh variable, followed by a
`BuiltinFilter::SameTerm` guard against that true term. Schedule the new
binding after any derived bindings or aggregate exports it references. Keep
fallible operands
inside the complete `Boolean`/`If` expression until it is materialized; an
enclosing `Or` may handle a language-level undefined operand. The evaluator
supplies [effective Boolean value](https://www.w3.org/TR/sparql11-query/#ebv)
and logical error semantics. The packaged `datalog_filter_conditions` tests
check this representation against every preset without changing its rules.

`BindExpr::IriWithBase(value, base)` retains an explicit base as a separate
expression. Its exact capability is independent of unary context-based `Iri`.
Both operands contribute to scope, limits, invocation controls and identity.
Adapters must preserve them inside lazy expression contexts; selected evaluators
retain IRI resolution, validation and undefined-result semantics.

`TermString`, `IriToUri` and `EscapeHtmlUri` are distinct unary operations with
independent capabilities. General term stringification retains evaluator-owned
term formatting and blank-node scope. URI conversions differ from component
encoding and HTML entity escaping; character conversion does not certify valid
IRI syntax. Operands retain scope, limits, lazy undefined context and invocation
controls. These representations implement no value conversion or escaping.

The unary cast vocabulary includes nineteen distinct targets, covering numeric,
Boolean, string, anyURI, date/time, duration and partial Gregorian datatypes.
Each target requires its exact capability. Operand context, static scope and
invocation controls remain visible; value conversion and admissible source-target
pairs belong to the selected evaluator. These nodes implement no parsers or
value-casting matrix.

The model's weak-acyclicity analysis uses termination law 6, accounting for
per-invocation value invention and the selected equality regime. `validate_for`
uses the profile's equality mode; direct callers can select it with
`check_weak_acyclicity_with_equality_mode`. Equality may merge constant tags that
otherwise separate recursive generators. Failing this sufficient criterion is
not proof that every evaluation diverges. Positive atom sources are visible
throughout each body scope, including before their literal position: an earlier
`BIND` still carries invention edges from a later positive source. Derived
bindings remain ordered and aggregate inner scopes remain independent. This
corrects certificates that previously omitted those sources. Volatile dependence
also flows through existential witnesses over the entire frontier, including
variables that occur in other head atoms.

`Rand`, `Uuid`, `StrUuid`, and `FreshBNode` represent nullary per-call value
generators. `FreshBNode` selects zero-argument `BNODE()`; the existing `BNode`
retains its operand. Every form needs its own capability. Law 6 conservatively
retains invocation-control edges through nested expressions and aliases;
representing a generator supplies no random source, allocation or execution.

Certificates and violations require
both the current `law_version` and their producing `equality_mode` in JSON/Postcard;
missing or unsupported evidence is rejected, including law-5 reports with valid modes. Read the stored identity through
its getters and recompute cached contracts for the matching program/profile.

Aggregate operators explicitly select input multiplicity, for example
`CountDistinct`, `CountAll`, `SumAll`, and `SumDistinct`. `AggregateBody` owns
one `grouping`, one `inner_body` and an ordered `bindings` list. Each
`AggregateBinding` supplies its own `result_var`, `computation` and `mode`.
A computation can fold a scalar expression or select paired value/key inputs.
Modes are per result: a single shared group can retain Stable and Relaxed
bindings independently. All computations read only the inner scope, never
another result. Targets must be distinct and fresh against outer exports and
keys; only targets and keys leave the group.

Zero bindings projects the grouping keys without inserting a dummy count. A
global group projects an empty tuple and retains its explicit Omit/Emit policy.
Use `Global { empty: Omit }`, `Global { empty: Emit }` or checked nonempty `Keys`;
the borrowed `group_by()` getter returns those keys. Source adapters resolve
language defaults before constructing a group. Replace former body-level
`result_var`, `computation` and `mode` fields; the old shape is rejected.
Profiles need `AggregateGroups`, including zero-result contexts, and every
per-binding operation/mode capability. Existing exact operator tags retain
their meanings. Aggregation remains rejected in `SameAs` mode.

Program identities use the `program-digest/v4` domain: every program digest and
its derived contract identity changes, including programs without aggregates.
Ground-term digest identities are unchanged. Contract digests continue to bind
the selected termination law. These model changes do not expand this crate's
RDF/OWL presets or establish aggregate execution support in a consuming reasoner.

```rust
use rdf_reasoning::Preset;
use datalog_structural_model::DatalogProfile;

let preset: Preset = "rdfs-plus-core".parse()?;
let program = preset.program();
program.validate_for(&DatalogProfile::positive())?;
assert_eq!(program.rules.len(), 18);
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Exact implemented presets

| Selector | Rules |
| --- | --- |
| `none` | No rules or axioms |
| `rdfs-subclass` | Exactly `rdfs9` and `rdfs11`: membership inheritance and subclass transitivity |
| `rdfs-core` | `rdf1`, `rdfs2`, `rdfs3`, `rdfs4a`, `rdfs4b`, `rdfs5`–`rdfs13` |
| `rdfs` | The `rdfs-core` clauses with the 53 finite RDF, RDFS and default-datatype axioms and the four axioms of `rdf:_1` |
| `rdfs-plus-core` | `rdfs-core` plus `prp-symp`, `prp-trp`, `prp-inv1`, `prp-inv2` |
| `rdfs-owl2-rl-relational-core` | All 60 positive flat clauses in `RuleId::ALL` |
| `rdfs-owl2-rl-relational-core-without-owl-equality-rules` | The relational core without its ten dedicated OWL equality clauses |
| `owl2-rl` | `rdfs`, the four families of ground facts of OWL 2 RL, all 60 flat clauses, 3 cardinality clauses and 12 that find a contradiction |

These are explicitly restricted rule presets. The `rdfs-core` and `rdfs-plus-core`
presets omit axiomatic
triples, datatype recognition/value reasoning/ill-typed literal checks, automatic
`rdf:_n` classification, existential simple-entailment checking and all equality
rules. `Preset::rules()` and `Preset::exclusions()` expose the exact contract.
`RuleId::definition()` returns each actual checked clause, rather than a label
that an engine must independently implement.

`rdfs` is the part of the finite RDFS closure that positive Datalog can state.
Its exclusions name what an executor adds for the full closure: datatype
semantics, the axioms of other `rdf:_n` in the graph, blank witnesses for
nonempty classes and typing inside triple terms. The clauses for these are
elsewhere in this crate; see
[ADR 0039](docs/decisions/0039-rdfs-closure-preset.md).

`owl2-rl` is the part of OWL 2 RL, with RDFS, that a finite program can state. Its
exclusions name what an executor adds: the clauses about lists, which depend on the length
of the list, datatype semantics, and what `rdfs` leaves out. This crate defines these too;
see [ADR 0042](docs/decisions/0042-owl2-rl-preset.md).

`rdfs-subclass` is the deliberately narrower contract requested by the initial
inference-engine consumer. It selects only the two shared definitions above,
excluding all other RDF/RDFS clauses and OWL-specific rules as well as axioms,
datatype semantics, automatic container-vocabulary classification and existential
entailment checking. It adds no executor or graph adapter and is not full RDFS.
Existing presets retain their exact selections.

The complete `RuleId::ALL` catalogue has 60 positive relational clauses. Beyond
the initial presets, it includes equality reflexivity/symmetry/transitivity and
replacement, functional/inverse-functional and equivalent properties,
someValuesFrom/allValuesFrom/hasValue restrictions, equivalent-class membership
and flat schema consequences. Multi-conclusion standard rules have individually
identified clauses. Every entry has an independent consequence fixture and
JSON/Postcard round-trip coverage. These additional entries do not change the
initial presets. Lists, cardinalities, datatype semantics, axioms and
inconsistency checks have catalogues of their own.

The relational presets also omit automatic container-vocabulary seeding and
simple-entailment checking. The equality-free flavour excludes reflexivity,
symmetry, transitivity, subject/predicate/object replacement and equality
generation from functional/inverse-functional properties. It retains ordinary
term-identity joins and equivalent-class/property schema rules. This is a rule
selection, not a filter that deletes input owl:sameAs statements or prevents
arbitrary user schema from deriving that predicate through subproperty rules.
`Preset::exclusions()` records each flavour's omissions.

`Owlrl762RuleId` separately identifies eight flat schema clauses from Python
owlrl 7.6.2: guarded class/property equivalence and transitivity, plus its
additional rdf:Property self-equivalence consequence. Their serialized identities
include the exact reference version. They reuse the standard definitions and add
explicit exact-term inequality guards; standard presets never select them
implicitly. This is partial reference-clause coverage, not a full Python
compatibility preset or a promise about callback/witness order.

`owl-horst` and vendor names are rejected. Precisely defined Horst variants and
Python reference closure options remain further work. Neither core preset is a GraphDB compatibility claim;
`rdfs-plus-core` specifies just the listed property rules. `rdfs` and
`owl2-rl` are the names of standards, and their exclusions say what the program
alone does not do.

The RDFS structural clauses follow the entailment patterns in
[RDF 1.1 Semantics](https://www.w3.org/TR/rdf11-mt/#patterns-of-rdfs-entailment).
`rdf1` is the conventional historical identifier for predicate/property typing.
The four additional property clauses follow
[OWL 2 Profiles, second edition, Table 5](https://www.w3.org/TR/owl2-profiles/#Reasoning_in_OWL_2_RL_and_RDF_Graphs).
The implementations and tiny entailment fixtures were independently authored;
no private engine, vendor rule files or third-party implementation was copied.

## Adapter contract

### Shared authored regression cases

[`tests/fixtures/rdf12-entailment.json`](tests/fixtures/rdf12-entailment.json)
contains twenty-four authored source/target cases for RDF 1.2 Turtle under default-map
RDFS entailment. It pins the semantic and syntax editions, format/revision,
license, provenance, independent source/target blank scopes, stable case IDs,
expected Boolean entailment and explicit requirements. The cases cover nested
and repeated triple terms, consistent and noninjective blank mappings, quoted
contents remaining unasserted, source/target container vocabulary and nonempty
datatype witnesses. These are project regression cases, not official W3C tests
or a full conformance suite.

Fixture revision 2 adds a legal target-construction pair whose outer blank
binding determines a quoted object's subject. The positive case needs proposition
construction followed by core class/property rules; the negative case uses a
predicate not established as a property by the source. Both keep triple terms
in Turtle object positions. A chained positive case additionally requires core
closure between two requested constructions: the first constructed proposition
must acquire Resource membership before it can supply the next subject.
This exposes an interleaving obligation, not permission for an unrestricted
recursive constructor fixed point. The explicit `core-rule-closure` requirement is a
new manifest requirement value, so strict adapters must recognize it before
consuming this revision. No new runtime rule or complete controller schedule is
provided. Individually validated phase composition does not certify a complete
RDFS controller for arbitrary goals.

Fixture revision 3 adds a false-proof regression for unestablished whole target
triple terms and a positive case preserving source-established terms. Occurrence
alone cannot supply a triple term's missing property/denotation premise. The
existing requirement vocabulary and format 1 are unchanged.

Fixture revision 4 adds an ordinary-schema negative case and three positive
controls. Domain membership does not invent a data edge; adding the missing
subproperty bridge does entail that edge. Separate controls check subclass,
domain/range and property/class typing consequences. The original twenty cases,
format and requirement vocabulary are unchanged. The unchanged consumer executor
proved the three controls but reported the new negative as unsupported; publishing
these cases does not claim that gap is implemented. The countermodel contract and
its admission limits are recorded in
[the ordinary-schema decision](docs/decisions/0024-ordinary-schema-countermodel.md).

Adapters parse the two documents with distinct blank scopes, preserving repeated
and nested identities within each document, then run their own bounded reasoning
and matching. Reject unknown fields or requirements. Unmet requirements must be
reported as unsupported, never skipped and counted as passing. Read, parse,
cancellation and resource errors remain distinct from an expected `false` result.
No shared parser, controller, runtime or store is provided by this fixture data.

The crate's tests check typed manifest validation and nested JSON/Postcard round
trips, not Turtle parsing or engine execution. Packaging verifies fixture bytes
against the checkout, and extracted-package tests read the packaged JSON directly.
Consumer adapters must independently execute supported cases, including separate
eviction/reload and error-path tests. See [the fixture decision](docs/decisions/0022-authored-entailment-fixtures.md).

### Semantic building blocks

`Rdf12AxiomId` supplies the fixed seed families from RDF 1.2 Semantics CRD
(2026-09-24) independently: nine RDF facts, forty-one RDFS facts, and the three
default datatype declarations (`xsd:string`, `rdf:langString`, `rdf:dirLangString`).
The inventories include `rdf:reifies` and `rdfs:Proposition`. `definitions()` returns checked
ground Datalog facts. Existing presets remain unchanged.

`Rdf12ContainerProperty::try_new` checks one absolute `rdf:_n` IRI, requiring
positive ASCII decimal digits without leading zeros. It preserves borrowed or
owned text and imposes no machine-integer suffix limit. `rdf_definition()` emits
its property declaration; `rdfs_definitions()` emits its membership-property
declaration, domain and range. Invalid inputs fail rather than become `_1`.

These helpers do not collect source/target vocabulary or choose graph scope.
Appendix A entailment closure must include target-relevant container vocabulary
and the explicit `_1` witness when that target selection is empty. Target-only
selection is insufficient: also supply seeds for relevant canonical container
IRIs appearing in selected source assertions and source-derived tuples. For
example, source `:a rdf:_937 :b` entails `:a rdfs:member :b` even when the target
contains no `rdf:_937`, through its membership-property axiom, `rdfs12` and
`rdfs7`. Discover such vocabulary with bounded async traversal or indexed probes,
including persisted facts reloaded on demand; do not enumerate the infinite
container vocabulary or treat cache contents as the whole source. A finite
observed-input closure is a separate materialization contract. Literal lexical
validation, generalized literal typing, consistency and existential target
checking, target-context rules, and triple-term/proposition semantics are still
required before claiming full RDFS 1.2. The pinned draft describes its Appendix A
completeness result as postulated. See [the RDF 1.2 seed
decision](docs/decisions/0015-rdf12-vocabulary-seeds.md).

`Rdf12Datatype` supplies the three mandatory default datatype identities and pure
lexical validation. `recognize_iri()` leaves unknown encountered datatypes opaque;
strict IRI parsing/Serde rejects unsupported requested recognition. Consumers
must include all three default datatypes and validate structural facets first.
`validate_lexical()` applies XML **1.1** Char to `xsd:string`; legal language and
directional lexical payloads have no ill-typed forms. It borrows a UTF-8 string or
fragment and returns a checked `Rdf12LexicalError` with a fragment-relative byte
offset and invalid character. UTF-8 decoding, global offsets, source identity and
facet validation remain caller-owned. This does not certify graph consistency
or complete datatype entailment. See [the default datatype
decision](docs/decisions/0016-rdf12-default-datatypes.md).

`Rdf12DatatypeConflictId` supplies three implementation diagnostics for the
pairwise disjoint default datatype classes: string/language string,
string/directional language string, and language/directional language string.
Each checked definition joins two positive `rdf:type` memberships for the same
exact member key and emits a unary non-RDF witness relation. These diagnostic
names are not W3C entailment rule identifiers. Graph datatype declarations do
not extend recognition, and missing memberships never imply nonmembership.

Evaluate these against source closure and scoped nonempty-class witnesses
**before target-context augmentation**, retaining both exact premises, diagnostic
ID and source scope. A contradictory subclass constraint can therefore be
detected without literal data once its nonempty datatype witness is supplied.
Executors must support on-demand async access to persisted asserted and inferred
memberships: eviction is not logical deletion, and read/cancellation/resource
errors cannot become a consistency verdict. Existing presets are unchanged;
these definitions alone do not certify complete consistency checking. See
[the default datatype conflict decision](docs/decisions/0020-rdf12-datatype-conflicts.md).

`Rdf12LiteralRuleId::GrdfD1(datatype)` provides three checked default-map literal
typing clauses. Each fixes its datatype IRI as a constant and consumes the
auxiliary `RDF12_LITERAL_DATATYPE_RELATION(literal_key, declared_datatype)`.
Adapters must validate standard metadata and recognized lexical payloads before
binding that relation, preserving source/target/recursive occurrence context as
separate semantic evidence. These premises are not user RDF triples. Input
`rdf:type rdfs:Datatype` declarations do not enable extra recognition. No existing
preset selects these clauses implicitly, and syntax admission alone does not
certify metadata inspection or execution. See [the literal-typing
decision](docs/decisions/0017-rdf12-generalized-literal-typing.md).

`RdfSelectedDatatype` adds opt-in recognition of every XSD 1.1 datatype usable
in RDF 1.2 D-entailment (except the mandatory `xsd:string`), `rdf:XMLLiteral`
and `rdf:JSON`, and the `rdf:PlainLiteral` of OWL 2 RL, on top of the default map. Each supplies GrdfD1 typing, datatype
class axioms and its lexical-to-value mapping; `RdfSelectedValue` compares
values by XSD 1.1 identity (derived datatypes share their primitive's values,
primitive spaces are disjoint, calendar identity keeps timezone offsets) and
tests value membership in any selected datatype. `RdfSelectedDatatypeConflictId`
reports one member typed by two datatypes with disjoint value spaces, including
disjoint integer ranges. See [the selected datatype catalogue
decision](docs/decisions/0038-selected-datatype-catalogue.md).

`NumericIdentityPolicy` selects which numbers are the same number: `xsd-strict` (same value
and written datatype), `xsd-value-spaces` (the identity of XSD 1.1) or `exact-number` (same
exact value in any datatype). `RdfSelectedValue::into_identity` applies one:

```rust
use rdf_reasoning::{NumericIdentityPolicy as Policy, RdfSelectedDatatype as Datatype};

let same = |policy: Policy| {
    let [left, right] = [("integer", "1"), ("double", "1.0")].map(|(name, lexical)| {
        let iri = format!("http://www.w3.org/2001/XMLSchema#{name}");
        let datatype = Datatype::from_iri(&iri).expect("a datatype of the catalogue");
        let value = datatype.interpret(lexical).expect("a valid number");
        value.into_identity(datatype, policy)
    });
    left == right
};
assert_eq!(Policy::ALL.map(same), [false, false, true]);
```

The policy is only about numbers, and there is no default. `NumericIdentityCase::ALL` has
pairs of numbers with the answer of each policy, for products that compare numbers with
code of their own. See [the decision on equal
numbers](docs/decisions/0041-numeric-identity-policies.md).

`Rdf12OccurrenceRuleId` supplies the RDF 1.2 occurrence-based `rdfD2` and `rdfs4`
definitions independently of the restricted presets. The trusted auxiliary
`RDF12_APPEARING_TRIPLE_RELATION(s, p, o)` includes selected source triples and
recursively appearing triple terms; `rdfD2` derives property membership for `p`.
`RDF12_APPEARING_TERM_RELATION(term)` includes each appearing subject, predicate,
object and nested component; `rdfs4` derives resource membership. A literal's
internal datatype IRI is not a separately appearing term merely as metadata.
Occurrence premises must never become asserted quoted contents or user RDF.

Source processing selects both rules. Appendix A target-context processing
selects **only `rdfs4`**, including scoped target blanks: it must not derive
arbitrary target predicates as properties or promote target assertions. Keep
source and target blank scopes distinct while preserving repeated/nested target
identity; final matching still treats target blanks existentially. Retain the
root occurrence, path, role and immutable snapshot as semantic evidence.
Whole target triple terms require an additional admission check: their denotation
must follow from source evidence or validated construction with an established
property in the middle slot. Otherwise defer whole-term Resource typing while
still traversing atomic components. Preserve source-established Resource facts.
Unconditionally typing a target term can manufacture a false reflexive-schema
proof; this is not licensed by the draft's postulated closure procedure. See
[the target denotation correction](docs/decisions/0023-target-term-denotation.md).
Adapters own bounded async traversal and reload evicted asserted and inferred
facts; unsupported terms, read failures, cancellation and budget exhaustion must
fail explicitly. The definitions do not implement traversal, target matching or
a complete closure schedule. See [the occurrence decision](docs/decisions/0021-rdf12-occurrence-rules.md).

`Rdf12ExistentialAxiomId` describes four nonempty-class requirements: `rdfD1a`
for each mandatory default datatype and `rdfs14a` for `rdfs:Proposition`.
`SelectedRdfD1a` is `rdfD1a` for one explicitly selected datatype of an
extended map; it is not part of `ALL`. `SelectedIntersection` witnesses a
common value of a nonempty `RdfDatatypeIntersection`, with one membership per
member (`class_iris()`); `RdfMappedDatatypeSet::regions()` partitions a map's
values by exact datatype membership with exact capacities.
`name()` and `class_iri()` identify the requirement; checked nested Serde retains
the exact datatype parameter. These are semantic descriptors rather than safe
Datalog `Rule` definitions: the executor must allocate a fresh scoped blank
witness once per descriptor and entailment attempt/snapshot, persist the binding
in caller-owned storage, and reuse it within that scope. Distinct keys do not
assert unequal denotations. A fixed user IRI, Skolem IRI or selected lexical
representative would change the contract. Preserve descriptor, ground membership,
scope and input origin as semantic evidence, even for an empty source. RDF
selects the three datatype requirements; RDFS additionally selects the proposition
requirement. No preset or generic Datalog syntax is expanded. Actual witness
execution and source-to-target matching require separate consumer tests. See
[the existential requirement decision](docs/decisions/0018-rdf12-existential-requirements.md).

`Rdf12PropositionRuleId::Grdfs14` supplies the separate proposition-constructor
clause. Given `(p, rdf:type, rdf:Property)`, `(s, rdf:type, rdfs:Resource)` and
`(o, rdf:type, rdfs:Resource)`, it derives the membership of `<<(s p o)>>` in
`rdfs:Proposition`. The nested `Term::TripleTerm` holds an atom whose relation is
`TRIPLE_RELATION` and whose three ordered terms are subject, predicate and object.
Dynamic predicates, generalized literal keys and nested terms retain identity;
quoted contents do not become asserted triples.

Consumers must explicitly admit triple terms and a bounded construction phase
over a selected immutable snapshot, with the three premise tuples and phase
identity retained as evidence. Check nesting after substitution and report
resource limits explicitly. Unrestricted recursive constructor closure can grow
without bound. Adequate typing, recursive occurrence and target/substitution
context, occurrence rule `rdfs14`, and complete controller scheduling remain
separate obligations. The pinned draft postulates Appendix A completeness;
this constructor alone does not certify it or enable a full RDFS preset. See
[the proposition construction decision](docs/decisions/0019-rdf12-proposition-construction.md).

`OwlContradictionRuleId` separately supplies twelve OWL 2 RL/RDF contradiction
definitions: `eq-diff1`, `prp-irp`, `prp-asyp`, `prp-pdw`, `cax-dw`, `cls-com`,
`cls-nothing2`, `prp-npa1`, `prp-npa2`, `cls-maxc1`, `cls-maxqc1` and `cls-maxqc2`.
Each checked clause emits an identified non-RDF witness relation with documented
ordered operands. Witnesses must never enter RDF output. The three cardinality
clauses also read `OWL_ZERO_CARDINALITY_RELATION`: the literals with the value 0,
which the adapter supplies. Consumers must explicitly opt into diagnostic semantics
and bounded reporting; positive Datalog capability support alone does not certify
inconsistency detection. Existing presets do not select these clauses. The clauses
over lists (`eq-diff2`, `eq-diff3`, `prp-adp`, `cax-adc`) are in `OwlListRuleId`. The
datatype check `dt-not-type` is separate work.

`OwlListRuleId` has the twelve clauses with a `LIST` premise: `prp-spo2`, `prp-key`,
`cls-int1`, `cls-int2`, `cls-uni`, `cls-oo`, `scm-int`, `scm-uni` and the four above. The
number of premises depends on the list, so `rules(length)` constructs the rules of a
clause for lists of one length. `OwlCardinalityRuleId` has `cls-maxc2`, `cls-maxqc3` and
`cls-maxqc4`, which read `OWL_ONE_CARDINALITY_RELATION`: the literals with the value 1.
Presets select neither. See
[the decision](docs/decisions/0040-owl-list-clauses-for-a-length.md).

`eq-diff1` joins matching explicit `owl:sameAs` and `owl:differentFrom` tuples.
It assumes neither a unique-name policy nor host-value comparison. Equality
generation/substitution is a separate selected rule contract; consumers claiming
consistency for that contract must account for its complete selected closure.
See [the contradiction decision](docs/decisions/0014-flat-owl-contradiction-witnesses.md).

`OwlRlAxiomId` separately exposes the four finite ground-axiom families from
OWL 2 RL/RDF (2012): `prp-ap`, `cls-thing`, `cls-nothing1`, and `dt-type1`.
`definitions()` returns checked empty-body Datalog facts: nine annotation
property declarations, two class declarations, and 32 datatype declarations.
Datatype declarations do not imply implemented lexical/value interpretation.
These facts do not include optional RDF/RDFS axiomatic triples or change any
existing preset. Real/rational extensions and newer RDF datatype vocabulary are
outside the pinned RL inventory. See [the ground-axiom decision](docs/decisions/0012-owl-rl-ground-axioms.md).

Every clause uses the three-place `TRIPLE_RELATION` relation in subject,
predicate, object order. Rule constants contain full RDF/RDFS/OWL vocabulary
IRIs. An adapter must bind those constants as IRIs and preserve exact identity
for all other terms, including lexical literals and scoped blank nodes. These
clauses do not inspect literal values or the contents of RDF 1.2 triple terms;
loading a newer RDF syntax does not enable extra entailment rules.

Intermediate tuples are generalized: literal subjects and non-IRI predicates
can participate in derivations. Filtering them out before closure can remove
valid consequences. Standard RDF output projection is a separate adapter step.
The initial presets contain no dedicated OWL equality rules. Selecting the
additional equality clauses requires their exact generalized tuple semantics;
representative compression is not implied by the model.

Forward and backward execution, graph selection, named-graph scope, result
destination and consistency policy belong to the caller. The crate neither
reads a graph nor owns storage or an evaluator. A caller must explicitly bind
its selected graph scope to the triple relation and independently establish
that its engine implements the required Datalog operations and RDF term domain.
The generated program's `required_capabilities()` describes language syntax;
it does not certify those adapter semantics.

Only finite rule metadata is allocated: at most 75 clauses and 99 axioms per built-in preset
and eight separately identified reference clauses. There is no
graph-sized collection, filesystem access, backend dependency or mutable global.
The catalogue can serve an asynchronous streaming or disk-backed executor
without collecting its dataset.

## Serialization and validation

All exported semantic identifiers, exclusions and diagnostics support Serde.
Exact kebab-case preset names are shared by string parsing and Serde. Unknown
names, variants and diagnostic fields fail; there is no disabled/empty fallback.
JSON and Postcard round trips exercise the portable representation, including
compiled Datalog programs. Derived rule content is reconstructed from the
selected preset, so a serialized preset cannot silently change its clauses.

Program and rule constructors use the Datalog model's checked construction.
Invalid built-in definitions are programming errors and panic during assembly.
Allocation and decoder budgets for caller-supplied data remain caller-owned.
Serde bytes are not an RDF syntax or a canonical identity encoding.

## Development

Rust 1.99.1; formatting uses the separate pin in `rustfmt-toolchain`.

```sh
cargo test --locked
python3 scripts/test-package-toolchain.py
python3 scripts/test-package.py
python3 scripts/test-commit-policy.py
./scripts/fmt.sh --check
cargo clippy --all-targets --all-features -- -D warnings
```

The shared main CI pipeline is the only publisher. Automated releases are always patch releases, features and breaking changes included: release planning and preparation both use `release-bump: patch`, which caps each releasable change at a patch, so releases publish automatically without a release-approval review. Keep breaking-change markers accurate. Whether a minor or major release is needed is a manual decision the owner makes; automation and agents never make or request it. PRs validate the checkout
and packaged tests; Linux and Windows gate publication from the tested source.
Repository protection, publication credentials and automatic-release evidence
must be verified separately during bootstrap.

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.

### Positive list clauses

`ListRuleId::ALL` supplies two recursive auxiliary clauses defining
`RDF_LIST_MEMBER_RELATION(list_cell, member)` and five positive OWL consequences:
`cls-int2`, `cls-uni`, `cls-oo`, `scm-int` and `scm-uni`. Membership follows zero
or more `rdf:rest` edges then one `rdf:first` edge. It is a reachable-member
relation, not a well-formed-list validator; dangling, branching and cyclic
structures retain exactly that relational meaning. Adapters may separately
reject malformed lists under an explicit execution contract.

Callers must implement both membership clauses or provide the same indexed
relation. The crate does not store facts or execute a fixed point. Intersection
recognition, property chains, keys, and all other list conditions remain outside
this catalogue. Existing presets retain their exact selections and exclusions;
these entries do not enable a complete OWL or Python compatibility profile.
Identifiers and checked rules support format-neutral Serde, including JSON and
Postcard.

### Shared XSD implementation

The 39 XSD mappings (numeric, boolean, string-derived, binary, anyURI,
calendar and duration) and `ExactNumber` come from
[`xsd-datatypes`](https://github.com/legra-ai/xsd-datatypes).
The public names here re-export those same checked types; there is no parallel
implementation. XML 1.1 character/name checks use that foundation as well.
The [coverage record](https://github.com/legra-ai/xsd-datatypes/blob/v0.1.0-alpha.3/docs/coverage.md)
states the shared operations and resource limits.

`rdf-reasoning` owns the RDF recognition maps, 39-selector optional dispatcher,
RDF-only datatype semantics, inference rules and OWL numeric policy. The OWL
value facade wraps checked standard numeric values, adding real/rational
membership and finite-only policy without another parser or identity codec.
`standard_value()` borrows that shared value; `from_standard()` applies OWL
policy to an already checked value without reparsing. Extracting
a mapping does not add a datatype to the mandatory RDF map or change RDF term
identity. See [the shared ownership decision](docs/decisions/0035-shared-xsd-foundation.md).

### Exact finite numeric values

`ExactNumber` supplies canonical value-equality keys for finite integer,
decimal, binary64 and rational values. It separates mathematical value from RDF
term identity and datatype lexical parsing. For example, integer `1`, decimal
`1.0` and binary64 `1.0` share a key; decimal `0.1` and binary64 `0.1` do not.

A reduced rational coefficient and separate powers of two and five preserve
exact values without expanding huge decimal exponents. Construction and checked
JSON/Postcard decoding reject zero denominators, invalid integer operands,
non-finite binary64 inputs and normalized exponent overflow. Source RDF literal
spellings remain in the structural model; these keys never replace them.

This is a reusable value primitive. Datatype membership, lexical conversion,
NaN/infinity behavior, conversion-context effects and versioned Python literal
semantics remain caller-owned. It adds no rules to existing presets and does not
establish complete datatype or owlrl compatibility.

`LiteralRuleId::RdfsValueSubstitution` shares the positive substitution clause
itself. Its binary `LITERAL_VALUE_RELATION(literal, value_class)` is supplied by
the adapter under an explicit interpretation contract. The clause preserves
subject, predicate and exact replacement-term identities. Supplying keys does
not establish datatype completeness, cached Python-value fidelity, non-finite
comparison behavior or arbitrary custom Python equality support.

OWL 2's [floating-point datatype map](https://www.w3.org/TR/owl2-syntax/#Floating-Point_Numbers)
keeps `xsd:float`, `xsd:double` and `xsd:decimal` value spaces disjoint. A standard
OWL consumer must include that value-space identity in its keys. A versioned
Python-reference consumer may intentionally use different comparison semantics;
`ExactNumber` alone does not choose between these contracts.

Signed zeros also share this mathematical key. OWL 2 floating-point value
identity can distinguish them; consumers must preserve that distinction in
addition to the datatype value-space tag. Mathematical comparison, datatype
value identity and exact RDF term identity are separate operations.

## Finite standard numeric identity

`OwlFiniteNumericValue` separates decimal, float and double identities and retains
floating signed zeros. `ExactNumber` remains a mathematical compatibility key.
The new primitive supports checked JSON/Postcard transport and explicitly rejects
non-finite inputs; it does not enable datatype rules or complete presets.
See [the finite identity decision](docs/decisions/0006-finite-owl-numeric-identity.md).

## Numeric identity and restricted membership

`OwlNumericValue` represents decimal, float and double identities, including
floating infinities and one NaN identity per floating space. Constructors
canonicalize NaN payload/sign/signaling variations. Signed zeros remain distinct;
`Eq` and `Hash` describe identity, not arithmetic equality or facet comparison.
Checked JSON/Postcard decoding rejects noncanonical NaN payloads and non-decimal
rational payloads. `OwlFiniteNumericValue` retains its finite-only contract.

`is_member_of(OwlNumericDatatype)` supports decimal, integer, all twelve XML Schema integer-derived types,
rational, real, float and double membership for those represented values. Decimal values
are rational and real; integer membership requires an integral decimal. Float
and double are disjoint from each other and from real, including their special
values. There is no numeric coercion. Huge decimal exponents stay compact.

This is not the complete OWL datatype map: non-decimal rationals and irrational
reals are not constructed, and other datatype domains and general facets remain separate work. Integer/decimal lexical interpretation
and fixed derived integer ranges are supported below. Existing presets and Python compatibility keys are unaffected.
See [the numeric domain decision](docs/decisions/0007-numeric-domain-membership.md).

## The dt-eq and dt-diff clauses

`OwlDatatypeRuleId` has `dt-eq` and `dt-diff` of OWL 2 RL for literals of every datatype.
Supply `OWL_LITERAL_VALUE_RELATION(literal, value)` with one value for literals that have
the same `RdfValueIdentity`, and leave out those without a known value. See [the decision on
equal numbers](docs/decisions/0041-numeric-identity-policies.md).

## Numeric dt-eq and dt-diff clauses

`OwlNumericRuleId` provides checked `numeric/dt-eq` and `numeric/dt-diff`
clauses. These explicitly restrict the OWL-RL datatype rules to interpreted
`OwlNumericValue` decimal/float/double values, including infinities and NaN.
They do not select new rules in any existing preset.

Adapters supply `OWL_NUMERIC_VALUE_RELATION(literal, numeric_value_key)` with
one collision-free key for each interpreted numeric literal in the selected
scope. Key identity agrees exactly with `OwlNumericValue`; source literal
identity remains exact and separate. Python mathematical compatibility keys
must not be bound here. Lexical validation precedes interpretation, and unknown
values or unsupported operations must fail rather than receive guessed keys.

`numeric/dt-eq` joins a shared key to emit `owl:sameAs`. `numeric/dt-diff`
joins two keys and uses structural `Ne` on those keys to emit
`owl:differentFrom`. Both produce ordered pairs; equal-value self-pairs remain
present, including NaN. Distinct lexical forms can share a value, while signed
floating zeros and disjoint numeric spaces denote different values.

Literal-subject heads are generalized tuples: preserve them during reasoning,
then apply standard RDF projection separately. Forward/backward execution,
indexed relation binding and graph scope remain caller-owned. An executor can
stream or probe the relation; the library never collects graph data or builds
a graph-sized pair table. Consequences can still be quadratic in the selected
literal domain; resource policy must not silently truncate them.

This is a restricted catalogue, not complete datatype conformance. Lexical
interpretation for other literal domains, general facets and consumer adoption
remain separate work. Numeric membership/violation clauses are described below. Complete profile names remain
rejected. See [the numeric clause decision](docs/decisions/0008-numeric-identity-clauses.md).

## Numeric membership and incompatible-type diagnostics

`OwlNumericMembershipRuleId` supplies `numeric/dt-type2` and
`numeric/dt-not-type` independently of existing presets. Adapters bind
`OWL_NUMERIC_MEMBER_RELATION(literal, datatype_iri)` and
`OWL_NUMERIC_NONMEMBER_RELATION(literal, datatype_iri)` from interpreted
`OwlNumericValue::is_member_of` results. `OwlNumericDatatype::iri()` supplies
the exact supported datatype IRIs. Select these datatypes explicitly: real/rational
are general OWL extensions that must be excluded from an OWL-RL selection.
The twelve built-in derived integer ranges are supported; other datatype
domains remain separate work.

Membership evidence produces generalized `rdf:type` triples. An asserted type
joined to matching nonmembership produces
`OWL_NUMERIC_TYPE_VIOLATION_RELATION(literal, datatype_iri)` witnesses. This
separate diagnostic relation represents the contradiction; it is not RDF data.
Missing membership evidence never implies nonmembership. Invalid lexical forms
and unsupported interpretation must raise errors before binding either relation.

`OwlNumericTypeViolation<L>::check_assertion` checks one observed assertion and
returns a typed violation on a value-space mismatch. It preserves caller-owned
literal identity, the interpreted value and the asserted datatype. Checked
JSON/Postcard deserialization rejects reports whose value actually belongs to
the asserted datatype, unknown fields and invalid nested values. Callers remain
responsible for the lexical mapping and existence of the graph assertion.

These are shared clauses and diagnostics, not a production executor or complete
OWL-RL datatype map. Adapters own graph scope, streaming execution, reporting and
termination policy. No graph is collected and no preset implicitly changes.
See [the membership decision](docs/decisions/0009-numeric-membership-diagnostics.md).

## Integer and decimal literal interpretation

`OwlNumericDatatype::parse_lexical` interprets XML Schema decimal, integer and
all twelve integer-derived datatypes exactly. It consumes the unmodified RDF
lexical form, accepts ASCII signs/digits and decimal notation, and rejects
exponent notation, surrounding/internal whitespace, Unicode digits and invalid
spellings. XML Schema whitespace normalization belongs to document validation,
not this datatype lexical mapping. Integer datatypes
require integer lexical grammar even when a decimal spelling denotes an integer.

Derived sign restrictions and signed/unsigned 8/16/32/64-bit bounds are enforced
through the shared membership operation. Negative zero belongs to unsigned and
nonnegative spaces but not strictly positive or negative spaces. Arbitrarily
large integer literals remain supported; fixed-range checks never truncate them.
Compact extreme powers are checked without expanding the powers.

Typed errors distinguish invalid grammar, datatype range errors, unsupported
selectors and representation overflow. Real/rational lexical parsing remains explicitly unsupported. Float/double
interpretation is described below. Interpreted values feed the shared identity,
membership and typed violation contracts; callers retain exact source literal
identity and apply their input-size budgets. No consumer adapter or complete
OWL-RL profile is introduced. See [the lexical mapping decision](docs/decisions/0010-integer-decimal-lexical-mapping.md).

## Float and double literal interpretation

`OwlNumericDatatype::parse_lexical` accepts XML Schema float/double decimal and
scientific notation, plus exact `INF`, `+INF`, `-INF` and `NaN` spellings.
Surrounding XML whitespace is invalid. Case variants, signed NaN, host-specific
infinity spellings, hexadecimal input, Unicode digits and internal whitespace
produce `InvalidLexicalForm`.

After grammar validation, the pinned Rust parser converts directly to binary32
or binary64 using nearest, ties-to-even rounding. Binary32 never passes through
binary64. Overflow maps to signed infinity; underflow maps to a subnormal or
signed zero. Large exponent strings do not expand powers. Existing constructors
preserve disjoint value spaces and signed zeros and canonicalize NaN identity.
No floating bit payload is inferred from NaN spelling.

Independent bit fixtures cover normal/subnormal boundaries, exact underflow and
overflow midpoints, ties-to-even and a binary32 double-rounding counterexample.
This supplies shared numeric interpretation; consumer execution, general facets
and complete OWL-RL conformance remain separate work. See
[the floating lexical decision](docs/decisions/0011-floating-lexical-mapping.md).

## RDF JSON value interpretation

`RdfJsonValue` implements RDF 1.2 Concepts Appendix A.3's `rdf:JSON`
lexical-to-value mapping. It compares decoded semantic values while preserving
original lexical spelling separately. Objects are unordered, arrays ordered,
and numbers map directly to binary64, including signed zero and overflow to
infinity. Invalid JSON/I-JSON input is rejected rather than repaired.

```rust
use rdf_reasoning::RdfJsonValue;

let first = RdfJsonValue::parse_lexical(r#"{"a":1,"b":[true,null]}"#)?;
let second = RdfJsonValue::parse_lexical(r#" {"b":[true,null],"a":1.0} "#)?;
assert_eq!(first, second);
assert_ne!(first.lexical(), second.lexical());
assert!(RdfJsonValue::parse_lexical(r#"{"a":1,"\u0061":2}"#).is_err());
# Ok::<(), rdf_reasoning::RdfJsonError>(())
```

Checked JSON/Postcard transport carries the lexical string and reinterprets it.
The public `RDF_JSON_MAX_BYTES`, `RDF_JSON_MAX_DEPTH` and `RDF_JSON_MAX_NODES`
limits apply to constructors and deserialization. Resource errors are distinct
from invalid lexical forms; they do not prove an inconsistent graph. Memory is
bounded per literal, and callers own transport/retained-key budgets.

This is a separate semantic value API. It does not alter RDF term equality,
expand the default `Rdf12Datatype` map or presets, add a graph consistency
checker, or implement HTML/XMLLiteral semantics. See
[ADR 0025](docs/decisions/0025-rdf-json-values.md) for the exact contract.

## RDF 1.2 XMLLiteral interpretation

`RdfXmlLiteralValue` maps self-contained XML 1.1 content to normalized DOM value
identity under Namespaces in XML 1.0 Third Edition. It retains original lexical
spelling separately. Namespace declarations and element prefixes matter;
attribute order and attribute prefix do not. CDATA, comments and processing
instructions retain their distinct node identities.

```rust
use rdf_reasoning::RdfXmlLiteralValue;

let first = RdfXmlLiteralValue::parse_lexical("a&amp;b<e b='2' a='1'/>")?;
let second = RdfXmlLiteralValue::parse_lexical("a&#38;b<e a=\"1\" b=\"2\"></e>")?;
assert_eq!(first, second);
assert_ne!(first.lexical(), second.lexical());
assert!(RdfXmlLiteralValue::parse_lexical("<p:e/>").is_err());
assert_ne!(RdfXmlLiteralValue::parse_lexical("<![CDATA[a]]>")?,
           RdfXmlLiteralValue::parse_lexical("a")?);
# Ok::<(), rdf_reasoning::RdfXmlLiteralError>(())
```

Constructor and JSON/Postcard decoding apply the same lexical and resource
checks. Literal XML 1.1 line endings are normalized before references expand;
attribute literal whitespace becomes spaces while referenced whitespace is
retained. Declarations, DTDs and external entities are outside self-contained
content and are rejected.

The public `RDF_XML_LITERAL_MAX_BYTES`, `RDF_XML_LITERAL_MAX_DEPTH` and
`RDF_XML_LITERAL_MAX_NODES` limits bound each value. Resource refusal is distinct
from lexical invalidity. This implements the RDF 1.2 mapping, independently of
RDF term identity, datatype-map recognition, presets and graph consistency. It
does not claim the RDF 1.1 XML 1.0 mapping or HTML semantics. See
[ADR 0026](docs/decisions/0026-rdf12-xml-literal-values.md) for the exact contract.

## XML 1.0 exclusive canonical output

`Rdf11XmlCanonicalForm::canonicalize` produces Exclusive XML Canonicalization
1.0 output with comments and an empty InclusiveNamespaces PrefixList. It
accepts self-contained XML 1.0 Fifth Edition content, preserving fragment order
without a synthetic wrapper in the output.

```rust
use rdf_reasoning::Rdf11XmlCanonicalForm;

let form = Rdf11XmlCanonicalForm::canonicalize("<a xmlns:u='urn:unused'/>")?;
assert_eq!(form.as_str(), "<a></a>");
assert_eq!(form.lexical(), "<a xmlns:u='urn:unused'/>");
# Ok::<(), rdf_reasoning::RdfXmlCanonicalError>(())
```

The result retains source spelling for checked JSON/Postcard reconstruction;
`as_str()` supplies canonical XML. Its equality/hash compare output bytes.
DOM value identity uses the separate XMLLiteral API: unused declarations and
CDATA boundaries can disappear from canonical output, while attribute prefixes
ignored by DOM equality can produce different canonical bytes. Consequently,
this operation supplies canonical syntax without claiming a canonical key for
XMLLiteral DOM values or the full historical RDF 1.1 datatype mapping.

Input uses the XML byte, depth and node limits; output has a separate
`RDF_XML_CANONICAL_MAX_BYTES` cap. A relative namespace URI produces a distinct
canonicalization error, even when XML admission succeeds. A namespace name may
be an IRI and is written as it is, although `RdfXmlLiteralValue` refuses other
characters than ASCII there. No partial output is returned on failure. See [ADR 0033](https://github.com/legra-ai/rdf-reasoning/blob/main/docs/decisions/0033-xml10-exclusive-canonicalization.md).

`canonicalize_xml10_fragment_with_namespace_context` is a separate operation
for consumers such as RDFa. It accepts inherited XML namespace bindings as
decoded prefix and URI pairs and emits every effective binding on each
top-level element after applying its own declarations. Context bindings count
towards the canonicalization input byte and node limits. The existing
`Rdf11XmlCanonicalForm` API continues to use an empty inclusive prefix list.

## XSD boolean value interpretation

`XsdBooleanValue` maps `true` and `1` to true, and `false` and `0` to false.
The raw RDF lexical mapping admits exactly those four tokens. XML Schema's
pre-lexical whitespace processing is separate: surrounding or interior
whitespace, case differences and numeric aliases are invalid. Equality and hashing use the interpreted boolean while
`lexical()` retains the exact input spelling.

```rust
use rdf_reasoning::XsdBooleanValue;

let first = XsdBooleanValue::parse_lexical("true")?;
let second = XsdBooleanValue::parse_lexical("1")?;
assert!(first.value());
assert_eq!(first, second);
assert_ne!(first.lexical(), second.lexical());
assert!(XsdBooleanValue::parse_lexical(" true ").is_err());
# Ok::<(), rdf_reasoning::XsdBooleanError>(())
```

Checked JSON/Postcard transport carries the original lexical string and
reinterprets it on decode. `XSD_BOOLEAN_MAX_BYTES` limits the original input to
1 MiB before lexical validation. Resource refusal is distinct from lexical
invalidity. Consumers own transport and retained-value budgets. This explicit
interpreter does not change RDF term identity, the default datatype map or
reasoning presets. See [ADR 0027](docs/decisions/0027-xsd-boolean-values.md).

## XSD string-family interpretation

`XsdStringDatatype` checks raw lexical membership for `string`,
`normalizedString`, `token`, `language`, `Name`, `NCName` and `NMTOKEN`.
The datatypes map into a common string-valued domain, with narrower datatypes
restricting its subsets. `XsdStringValue` retains the unchanged string; equality
and hashing use exact string identity, regardless of the admitting selector. XML Schema pre-lexical
whitespace processing is separate: invalid whitespace is rejected, never
trimmed, replaced or collapsed.

```rust
use rdf_reasoning::{XsdStringDatatype, XsdStringValue};

let name = XsdStringDatatype::NcName.parse_lexical("example")?;
assert_eq!(name, XsdStringValue::parse_lexical("example")?);
assert!(name.is_member_of(XsdStringDatatype::Token));
assert!(XsdStringDatatype::Token.parse_lexical(" example ").is_err());
assert!(XsdStringDatatype::Name.parse_lexical("a:b:c").is_ok());
assert!(XsdStringDatatype::NcName.parse_lexical("a:b:c").is_err());
# Ok::<(), rdf_reasoning::XsdStringError>(())
```

The XML 1.1 Char and name productions define character admission. `language`
uses XSD's exact pattern and case-sensitive string identity, independently of
BCP47 tag validation and RDF language-tag equality. `XSD_STRING_MAX_BYTES` caps
each original input at 1 MiB with a distinct resource error. Checked JSON and
Postcard carry datatype selectors as full IRI strings and common values as
lexical strings. Common-value decoding checks the `string` domain; consumers
transport narrower selectors separately and check membership explicitly.
See [ADR 0028](docs/decisions/0028-xsd-string-values.md).

## XSD anyURI character values

`XsdAnyUriValue` interprets the raw XSD 1.1 `anyURI` lexical space as an unchanged
XML 1.1 character sequence. The datatype explicitly excludes generic IRI/URI
and scheme-specific syntax constraints. It admits the empty string, relative
references, spaces and even strings which are not syntactically valid IRIs.
It does not trim whitespace, resolve references, normalize Unicode or URL case,
or decode percent-escapes. Equality and hashing compare exact characters within
this datatype.

```rust
use rdf_reasoning::XsdAnyUriValue;

let value = XsdAnyUriValue::parse_lexical(" not an IRI \t")?;
assert_eq!(value.value(), " not an IRI \t");
assert_eq!(value.lexical(), value.value());
assert_ne!(XsdAnyUriValue::parse_lexical("a%7e")?,
           XsdAnyUriValue::parse_lexical("a~")?);
# Ok::<(), rdf_reasoning::XsdAnyUriError>(())
```

`XSD_ANY_URI_MAX_BYTES` caps each original UTF-8 input at 1 MiB, with a resource
error distinct from lexical invalidity. Checked nested JSON and Postcard encode
the value as its lexical string and apply the same constructor on decode.
Applications requiring legal IRIs or scheme semantics validate those contracts
separately. This explicit interpreter does not expand the default datatype map,
select a preset, or claim cross-primitive datatype relationships.
See [ADR 0030](docs/decisions/0030-xsd-any-uri-values.md).

## XSD binary value interpretation

`XsdHexBinaryValue` and `XsdBase64BinaryValue` implement the exact XSD lexical
grammars as separate primitive value types. Within each type, equality and
hashing compare decoded octets while `lexical()` retains original spelling.
Hexadecimal letters accept either ASCII case. Base64 permits only the single
internal ASCII spaces allowed by its grammar; edge/repeated spaces, other
whitespace, URL-safe aliases, malformed padding and nonzero pad bits are invalid.
XML Schema whitespace preprocessing is separate and is not applied here.

```rust
use rdf_reasoning::{XsdBase64BinaryValue, XsdHexBinaryValue};

let upper = XsdHexBinaryValue::parse_lexical("0FB7")?;
let lower = XsdHexBinaryValue::parse_lexical("0fb7")?;
assert_eq!(upper, lower);
assert_ne!(upper.lexical(), lower.lexical());
let base64 = XsdBase64BinaryValue::parse_lexical("Z g = =")?;
assert_eq!(base64.value(), b"f");
assert!(XsdBase64BinaryValue::parse_lexical("Zh==").is_err());
# Ok::<(), rdf_reasoning::XsdBinaryError>(())
```

Checked JSON/Postcard transport carries the original lexical string and decodes
it again. `XSD_BINARY_MAX_BYTES` caps each original UTF-8 input at 1 MiB before
grammar validation. Decoded storage is bounded by that input; resource refusal
is distinct from lexical invalidity. These are XSD datatype values, independent
of RDF term identity, datatype-map selection, presets and experimental byte
literals. See [ADR 0029](docs/decisions/0029-xsd-binary-values.md).

### Exact calendar lexical values

`XsdCalendarDatatype::{DateTime, DateTimeStamp, Date, Time, GYear, GYearMonth,
GMonth, GDay, GMonthDay}` interprets raw XSD calendar lexical forms into opaque `XsdCalendarValue` identities. Parsing checks
ASCII grammar, Gregorian month/leap boundaries, astronomical year zero, exact
fractional seconds, end-of-day normalization and timezone bounds of ±14:00.
Whitespace preprocessing and machine timezone defaults are not applied.

```rust
use rdf_reasoning::XsdCalendarDatatype;
let end = XsdCalendarDatatype::DateTime.parse_lexical("2000-02-29T24:00:00Z")?;
let next = XsdCalendarDatatype::DateTimeStamp.parse_lexical("2000-03-01T00:00:00+00:00")?;
assert_eq!(end, next);
# Ok::<(), rdf_reasoning::XsdCalendarError>(())
```

Equality and hashing use normalized local fields and optional timezone, excluding
source spelling. The derived dateTimeStamp selector shares dateTime identity. Partial-calendar
values retain absent properties; gMonthDay admits February 29 without inventing
a year, and gMonth uses the XSD 1.1 `--MM` grammar without trailing hyphens.
Equal instants with different offsets can have different identities; timeline
equality and ordering are outside this API. Checked JSON/Postcard transport
retains the selector and original spelling and repeats validation. Inputs above
`XSD_CALENDAR_MAX_BYTES` produce a resource refusal distinct from lexical
invalidity. This does not select a default datatype map or entailment preset.

## Exact duration lexical values

`XsdDurationDatatype` selects `duration`, `yearMonthDuration` or `dayTimeDuration`.
`parse_lexical` retains the original lexical string and selector while exposing
arbitrary-precision months and exact decimal seconds. Eq/Hash compares this pair
across selectors; a month is not converted into days. Checked JSON and Postcard
transport reapplies the selected lexical grammar. No trimming or schema
whitespace preprocessing occurs.

The pinned XSD 1.1 defining productions admit `PT.5S` and `PT1.S`, despite a
conflicting later regex. [ADR 0032](docs/decisions/0032-xsd-duration-values.md)
records that choice and the unresolved specification discrepancy. Input is
limited to 1 MiB and 4,096 total numeric digits, with typed resource refusals
separate from malformed syntax. This API supplies no canonicalization, ordering,
addition, datatype-map registration or entailment preset.

## Optional full-IRI XSD interpretation

`XsdDatatype` explicitly selects one of the 39 RDF-compatible XSD datatypes by
its exact full IRI and delegates interpretation to the shared typed mapper.
This optional operation does not extend the default datatype map, a preset or
a graph adapter's recognized datatypes. Unknown requested IRIs fail.

```rust
use rdf_reasoning::{OwlNumericValue, XsdDatatype, XsdValue};
let datatype = XsdDatatype::try_from_iri("http://www.w3.org/2001/XMLSchema#integer")?;
let interpreted = datatype.interpret("01")?;
assert_eq!(interpreted.datatype(), XsdDatatype::Integer);
assert_eq!(interpreted.lexical(), "01");
let XsdValue::Numeric(number) = interpreted.value() else { panic!("numeric mapping") };
assert_eq!(number.value(), &OwlNumericValue::try_from_decimal("1", 0)?);
# Ok::<(), Box<dyn std::error::Error>>(())
```

The result retains selected-IRI and original-lexical provenance with one of
eight typed value families. It supplies no blanket Eq/Hash or universal semantic
comparison. Calendar values retain local fields and timezone identity; normalized
equality, timeline ordering and canonical serialization are separate contracts.

`XSD_INTERPRETATION_MAX_BYTES` caps original UTF-8 input at 1 MiB before copying or
delegation, including the numeric path. Typed errors preserve lexical, range and
resource distinctions; a resource refusal does not prove ill-typedness. Checked
JSON/Postcard carries only selected IRI and original lexical input and recomputes
the result. Outer decoders own pre-callback allocation limits and strict frame/EOF
consumption; generic Serde cannot detect arbitrary trailing bytes in a
non-self-describing stream.

`XsdValue` and its numeric provenance are borrowed views of the checked owned interpretation. They cannot outlive it and have no independent owned transport.


The shared model distinguishes integer-family and exact-decimal term predicates
from `IsNumeric`. Each requires its own filter capability, including when its
operand is a nested scalar expression. Structural support does not add preset
rules or implement predicate execution in a consuming reasoner.


`FilterKind::Bound` declares expression definedness independently of term
classification or Boolean truthiness. Undefined expression results are false;
operational failures propagate. Static rule scope remains strict, so this
operation does not permit references to unsourced rule variables. Structural
admission does not implement definedness evaluation in a consuming reasoner.

Geographic distance migration: exhaustive scalar and capability matches must
handle or explicitly reject `GeoDistance` with four ordered coordinate roles.
Transport and capability admission do not calculate distance or select an Earth
radius, numeric range, precision or undefined-result policy.

Temporal component migration: exhaustive scalar matches must handle or reject
`ConstructTemporal`, its twelve typed targets and their exact construction
capabilities. A date-time-stamp offset is required; absent optional offsets are
unzoned values and never request an implicit timezone. Value algorithms and
unary datatype casts remain separate contracts.
