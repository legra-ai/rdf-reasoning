# ADR 0038: Selected datatype catalogue

`RdfSelectedDatatype` names every datatype a caller may add to the
[default recognition map](0016-rdf12-default-datatypes.md): each XSD 1.1
datatype that [RDF 1.2 Semantics](https://www.w3.org/TR/rdf12-semantics/#datatypes)
lists as usable in D-entailment, except the mandatory `xsd:string`, plus the
optional RDF datatypes `rdf:XMLLiteral` and `rdf:JSON`. That is 38 XSD
datatypes and two RDF datatypes. Selection is by exact IRI. Encountering an IRI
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

## Relations and clauses

`is_disjoint_from` is exact: distinct primitives are disjoint, integer
datatypes are disjoint exactly when their bounds do not overlap
(`negativeInteger`/`nonNegativeInteger`), and string, duration and dateTime
siblings always overlap. `is_disjoint_from_default` reports overlap only between
the string-derived datatypes and `xsd:string`; every selected datatype is
disjoint from `rdf:langString` and `rdf:dirLangString`. `is_subset_of` follows
the derivation hierarchy, integer bounds and the lexical patterns giving
`language` ⊆ `NCName` ⊆ `Name` ⊆ `NMTOKEN` ⊆ `token`. `has_finite_value_space`
marks `boolean` and the bounded integer datatypes.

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
