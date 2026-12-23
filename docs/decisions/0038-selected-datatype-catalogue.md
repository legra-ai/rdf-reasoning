# ADR 0038: Selected datatype catalogue

`RdfSelectedDatatype` names every datatype a caller may add to the
[default recognition map](0016-rdf12-default-datatypes.md): each XSD 1.1
datatype that [RDF 1.2 Semantics](https://www.w3.org/TR/rdf12-semantics/#datatypes)
lists as usable in D-entailment, except the mandatory `xsd:string`, plus the
optional RDF datatypes `rdf:XMLLiteral` and `rdf:JSON`. It also has
`rdf:PlainLiteral`, which RDF 1.2 does not list, but the datatype map of OWL 2 RL
does. That is 38 XSD datatypes and three RDF datatypes. Selection is by exact IRI. Encountering an IRI
in a graph, or a graph declaring it an `rdfs:Datatype`, never selects it. Serde
transports the IRI. This catalogue replaces the per-family numeric and
XMLLiteral ids of ADRs 0036 and 0037.

## Values

`RdfSelectedDatatype::interpret` applies the lexical-to-value mapping of the
shared foundations: `xsd-datatypes` for XSD, the
[XMLLiteral](0026-rdf12-xml-literal-values.md) and
[JSON](0025-rdf-json-values.md) interpreters for the RDF datatypes.
`RdfSelectedValueError::is_ill_typed` separates a lexical form outside the
lexical space (the literal is ill-typed) from input-size, depth, node-count and
representation refusals, which never establish ill-typedness.

`RdfSelectedValue` equality and hashing are XSD 1.1 value identity:

- Primitive value spaces (`RdfValueSpace`) are pairwise disjoint, including
  float/double/decimal, `hexBinary`/`base64Binary`, `anyURI`/`string`, and the
  seven calendar primitives. XMLLiteral and JSON values are disjoint from all
  of them.
- Derived datatypes share their primitive's values: `"01"^^xsd:byte` is
  `"1"^^xsd:integer`, `"P1Y"^^xsd:yearMonthDuration` is `"P12M"^^xsd:duration`,
  `"a"^^xsd:token` is `"a"^^xsd:string` (`RdfSelectedValue::interpret_string`
  maps the mandatory `xsd:string` into the same space).
- Calendar identity keeps the timezone offset: equal instants with different
  offsets are equal but not identical, and a value without a timezone is never
  identical to one with a timezone. `24:00:00` and fractional-second spellings
  normalize.
- Float and double keep distinct signed zeros and one NaN per space; JSON
  numbers are binary64 values with signed zeros and infinities.

`RdfSelectedValue::is_member_of` tests value membership independently of the
literal's own datatype, for example `"1"^^xsd:integer` in `xsd:byte`, the zero
duration in both `yearMonthDuration` and `dayTimeDuration`, and a timezoned
`dateTime` in `dateTimeStamp`.

### rdf:PlainLiteral

The [value space](https://www.w3.org/TR/2012/REC-rdf-plain-literal-20121211/) of
`rdf:PlainLiteral` has all strings, and all pairs of a string and a language tag. So it
contains `xsd:string` and `rdf:langString`, and `RdfValueSpace::PlainLiteral` is the one
space that overlaps another, `String`.

- A lexical form ends in `@` with a language tag or nothing after it: `"a@en"` is the value
  of `"a"@en`, and `"a@"` is that of `"a"`. Without an `@`, or with a malformed tag, it is
  ill-typed. Tags are compared without case.
- `RdfSelectedValue::interpret_language_string` gives the value of a literal of the
  mandatory `rdf:langString` in the same space.
- `rdf:dirLangString` is disjoint from it. Its values are a string, a language tag and a
  base direction. The definition of `rdf:PlainLiteral` has only strings and pairs, and to
  leave out the direction would make two different values equal.

## Relations and clauses

`is_disjoint_from` is exact: distinct primitives are disjoint, integer
datatypes are disjoint exactly when their bounds do not overlap
(`negativeInteger`/`nonNegativeInteger`), and string, duration and dateTime
siblings always overlap. `is_disjoint_from_default` reports overlap only between
the string-derived datatypes and `xsd:string`, and between `rdf:PlainLiteral` and both
`xsd:string` and `rdf:langString`; every other selected datatype is disjoint from
`rdf:langString`, and every one from `rdf:dirLangString`. `is_subset_of` follows
the derivation hierarchy, integer bounds and the lexical patterns giving
`language` ⊆ `NCName` ⊆ `Name` ⊆ `NMTOKEN` ⊆ `token`. `has_finite_value_space`
marks `boolean`, the bounded integer datatypes, `float`, `double`, `gMonth`,
`gDay` and `gMonthDay`.

Each datatype supplies the clause families of the earlier ids: `definition` is
[`GrdfD1`](0017-rdf12-generalized-literal-typing.md) over validated literal
metadata, and `class_definitions` seeds the datatype as an `rdfs:Datatype` and
a subclass of `rdfs:Literal`. `RdfSelectedDatatypeConflictId` names one
disjoint pair of a selected datatype and a selected or mandatory
(`RdfMappedDatatype`) datatype, canonically ordered by the catalogue; its
`definition` reports a member typed by both into a dedicated unary witness
relation, evaluated with the discipline of
[the default conflicts](0020-rdf12-datatype-conflicts.md).

An extended map also needs the nonempty-class requirement of each selected
datatype: `Rdf12ExistentialAxiomId::SelectedRdfD1a` is `rdfD1a` for one
selected datatype, serialized as `selectedRdfD1a` and never part of the
default `ALL`. The datatype iff-condition types a literal by every datatype
whose value space contains its value; `RdfSelectedValue::is_member_of_default`
and `is_member_of_mapped` answer that for the mandatory datatypes too (only
string-space values are `xsd:string` members).

## Profile regions

Countermodels in which a resource denotes a literal value need the exact shape
of the map's value spaces. `RdfMappedDatatypeSet` is a set of mandatory and
selected datatypes: a map, the datatypes typing one resource, or the profile of
a value (`RdfSelectedValue::profile`, the mapped datatypes containing it).
`has_common_value` tests whether the members share a value. Pairwise overlap
suffices, because integer datatypes are intervals, the string-derived datatypes
form a chain, `dateTimeStamp` lies inside `dateTime`, the three duration
datatypes share the zero duration, and `rdf:PlainLiteral` contains every datatype
that it overlaps.

`regions()` partitions the values of a map by profile. Each `RdfValueRegion`
holds the values typed by exactly its profile, and its `RdfValueCapacity`
counts them by the value identities above:

| Region | Capacity |
| --- | --- |
| `boolean` | 2 |
| bounded integer interval between map bounds | its width |
| `float`, `double` (both zeros, one NaN) | `2^32 − 2^24 + 3`, `2^64 − 2^53 + 3` |
| `gMonth`, `gDay`, `gMonthDay` | 12, 31, 366 dates × 1682 timezone choices |
| zero duration (`yearMonthDuration` ∩ `dayTimeDuration`) | 1 |
| every other region | infinite |

A resource typed by the datatypes `T` can denote exactly the values of the
regions whose profile contains `T` (`lies_within`). `byte` and `unsignedByte`
split the integers into three regions of 128 values. `integer` with
`nonNegativeInteger` and `negativeInteger` leaves no value typed by `integer`
alone.

`Rdf12ExistentialAxiomId::SelectedIntersection` witnesses one common value of
an `RdfDatatypeIntersection`: a nonempty set whose members share a value. It
follows from the value spaces alone, so it is sound under any map containing
the members. `class_iris()` lists its memberships; `class_iri()` is the first.
Serde refuses an empty or disjoint set and duplicate members.
