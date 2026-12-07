# ADR 0030: Exact XSD anyURI character values

`XsdAnyUriValue` interprets the [XSD 1.1 anyURI datatype](https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#anyURI)
for consumers selecting the RDF-compatible XSD datatype contracts in
[RDF 1.1 Concepts §5.1](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes)
and [RDF 1.2 Concepts §5.1](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes).
Its lexical space and value space consist of finite sequences of XML characters,
including the empty sequence, and its lexical mapping is identity. The character
production is XML 1.1 Char, using the common validator owned by
`Rdf12Datatype::String`, consistently with the shared string value domain.

XSD §3.3.17 explicitly excludes generic RFC 3986/3987 and scheme-specific syntax
constraints from this datatype. A value can serve an IRI-reference role without
being a syntactically valid IRI reference. The interpreter preserves spaces,
line endings, private-use characters and other characters admitted by XML 1.1
Char. It rejects NUL, U+FFFE and U+FFFF. UTF-8 and Serde character decoding
exclude surrogate code points.

The raw RDF lexical mapping performs no schema whitespace processing. XSD's
[whiteSpace facet](https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#rf-whiteSpace)
belongs to the preprocessing of XML infoset values during schema validation;
[XSD §4.1.4](https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#cvc-datatype-valid)
separates that transformation from datatype validity. The datatype's explicit
lexical-space definition permits spaces. The interpreter performs no trimming,
line-ending normalization, Unicode normalization, case folding, percent-decoding,
escaping, scheme validation, reference resolution, network access or filesystem
access. Applications requiring legal IRIs or scheme-specific behavior validate
those requirements separately.

The opaque value owns one string. Lexical access and value access borrow the
same unchanged character sequence. Equality and hashing compare exact character
sequences within this datatype. URI equivalences, such as host case or escaped
versus unescaped characters, do not identify values. This API does not establish
cross-primitive datatype equality, disjointness, a default datatype recognition
map, an entailment preset or a graph consistency policy.

Serde represents the value as its lexical string in JSON and binary formats.
Deserialization invokes the checked constructor; transport cannot inject a
cached semantic value or bypass XML character validation. The original UTF-8
input has a limit of 1,048,576 bytes, checked before character validation and
before the constructor retains a copy. Oversized input produces a resource
error distinct from lexical invalidity. Consumers own transport-decoder and
aggregate retained-value budgets. Resource refusal does not prove a datatype
inconsistency in a graph.
