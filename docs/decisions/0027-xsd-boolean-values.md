# ADR 0027: Checked XSD boolean values and lexical identity

[`XsdBooleanValue`](https://docs.rs/rdf-reasoning/latest/rdf_reasoning/struct.XsdBooleanValue.html)
interprets the [XSD 1.1 boolean datatype](https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#boolean),
whose value space contains true and false. The four lexical tokens `true`,
`false`, `1` and `0` map to those two values. The RDF-compatible XSD datatype
contracts in [RDF 1.1 Concepts §5.1](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes)
and [RDF 1.2 Concepts §5.1](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes)
use this interpretation when a consumer handles `xsd:boolean`.

The raw RDF lexical space contains exactly those four tokens. The XSD
[whiteSpace facet](https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#rf-whiteSpace)
is a pre-lexical transformation used during XML schema validation. As specified
in XSD §2.3 and §4.1.4, this preprocessing is distinct from checking membership
in the datatype's lexical space. The RDF interpreter applies the lexical
mapping directly to the supplied string and performs no trimming or whitespace
collapse. Surrounding or interior whitespace, case differences, numeric aliases
and Unicode whitespace are invalid.

The value owns the original lexical string separately from its boolean value.
Equality and hashing use only the boolean. Lexical access and serialization
retain exact original spelling. Semantic value
equality does not replace RDF literal term identity. The interpreter does not
select the default datatype recognition map, a reasoning preset or a graph
consistency policy.

Serde represents the value as its lexical string in text and binary formats.
Deserialization invokes the same checked constructor. A caller cannot supply
an unchecked semantic boolean or a mismatching cached value through transport.
The original UTF-8 input has a limit of 1,048,576 bytes, checked before lexical
validation. Oversized input produces a resource error distinct from lexical
invalidity. A resource refusal does not establish datatype inconsistency.
Retained allocation belongs to one capped literal. Consumers own incoming
transport decoding budgets and aggregate retained-value budgets.
