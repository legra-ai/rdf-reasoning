# ADR 0028: Exact XSD string-family values and lexical membership

`XsdStringDatatype` interprets the [XSD 1.1 string](https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#string)
family: `string`, `normalizedString`, `token`, `language`, `Name`, `NCName` and
`NMTOKEN`. The [RDF 1.1](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes)
and [RDF 1.2](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes)
compatible XSD datatype contracts use these mappings when a consumer handles
the selected datatype. XML 1.1 is the implementation's character and name
production choice, as permitted by XSD 1.1 §3.3.1 and §3.4.4–7.

The lexical mapping is identity on each datatype's raw lexical space. No XML
Schema pre-lexical whitespace processing occurs. XSD §4.1.4 distinguishes
whitespace normalization before schema validation from datatype validity.
`normalizedString` rejects tab, carriage return and line feed. `token` also
rejects leading/trailing U+0020 and consecutive U+0020 characters. Other Unicode
whitespace is preserved when admitted by XML 1.1 Char. The empty string belongs
to `string`, `normalizedString` and `token`.

`language` uses exactly `[a-zA-Z]{1,8}(-[a-zA-Z0-9]{1,8})*`, the normative
XSD pattern. BCP47 registration, subtag uniqueness and ASCII case-folded RDF
language-tag identity do not constrain this datatype. Its values are strings:
`MN` and `mn` are distinct values. XML `Name`, `NCName` and `NMTOKEN` use the
shared XML 1.1 name-character predicates. `Name` permits colons, including
multiple colons; it is not a QName. `NCName` excludes colons. `NMTOKEN` admits
any nonempty sequence of NameChar characters, including digits or combining
characters in the initial position.

The seven datatypes map into a common string-valued domain; narrower datatypes
restrict its subsets. `XsdStringValue` owns one string. Lexical access and value access borrow that
same unchanged string. Equality and hashing use its exact code-point sequence,
independent of the datatype selector admitting it. `is_member_of` tests the
selected value-space restriction. Constructors and decoders use the common
XML 1.1 Char domain validated by `Rdf12Datatype::String`; this does not select
an entailment preset or add recognition of narrower datatypes to that map.

Datatype selectors serialize as exact full IRI strings in text and binary
Serde. A common value serializes as its lexical string and validates the common
string domain on decode. It carries no narrower selector. Consumers preserving
typed literal meaning transport their datatype separately and validate the
pairing; decoding a common value alone does not prove narrower membership.

A literal has a limit of 1,048,576 original UTF-8 bytes, checked before lexical
validation. Oversized input returns a resource error distinct from lexical
invalidity. Retained allocation is one capped string; validation borrows its
input without collecting names or subtags. Consumers own transport decoding
budgets and aggregate retained-value budgets. Resource refusal does not prove
a datatype inconsistency in a graph.
