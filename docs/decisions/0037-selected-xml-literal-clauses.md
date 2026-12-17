# ADR 0037: Selected XMLLiteral clauses

[RDF 1.2 Concepts](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-XMLLiteral)
no longer makes `rdf:XMLLiteral` part of the mandatory datatype map. A caller may
recognize it explicitly, alongside the
[default map](0016-rdf12-default-datatypes.md) and any
[selected numeric datatypes](0036-selected-numeric-literal-clauses.md).
`RdfXmlLiteralRuleId` names that opt-in. Encountering the datatype IRI in a
graph, or a graph declaring it an `rdfs:Datatype`, never selects it.

The lexical-to-value mapping is the
[XMLLiteral interpretation](0026-rdf12-xml-literal-values.md):
`RdfXmlLiteralRuleId::interpret` delegates to `RdfXmlLiteralValue::parse_lexical`.
`InvalidLexical` makes the literal ill-typed; `InputTooLarge`, `TooDeep` and
`TooManyNodes` are resource refusals and never establish ill-typedness. Values
compare by normalized DOM identity, independent of term identity or spelling.

The id supplies the same three clause families as a numeric selection.
`definition` is [`GrdfD1`](0017-rdf12-generalized-literal-typing.md) over
validated literal metadata. `class_definitions` seeds `rdf:XMLLiteral` as an
`rdfs:Datatype` and a subclass of `rdfs:Literal`. The XMLLiteral value space of
DOM fragments is disjoint from the string, language-string and
directional-language-string spaces and from every numeric space, so
`conflict_definition` (mandatory datatypes) and `numeric_conflict_definition`
(selected numeric datatypes) report a member typed by both. The caller supplies
each dedicated unary diagnostic relation and evaluates it over the source closure
with the evidence discipline of [the default conflicts](0020-rdf12-datatype-conflicts.md).
