# ADR 0029: Exact XSD binary lexical mappings and primitive identity

`XsdHexBinaryValue` interprets [XSD 1.1 hexBinary](https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#hexBinary),
and `XsdBase64BinaryValue` interprets [XSD 1.1 base64Binary](https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#base64Binary).
The [RDF 1.1](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes)
and [RDF 1.2](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes)
compatible XSD datatype contracts use these mappings when a consumer handles
the selected datatype. Both value representations contain finite octet
sequences. The public types keep the primitive domains distinct, following
XSD §2.2.2's distinction between values from different primitive data spaces.
Octet access does not define cross-primitive semantic equality.

The hexadecimal lexical space is exactly `([0-9a-fA-F]{2})*`. Each pair denotes
one octet; the empty string denotes an empty sequence. Hexadecimal case does
not change the value. Whitespace, non-ASCII digits and odd digit counts are
invalid raw lexical forms.

The base64 interpreter follows XSD productions 27–38. It accepts the standard
ASCII alphabet with terminal padding. The number of non-space characters is a
multiple of four. A one-octet final quantum has two alphabet characters and two
padding signs; its second alphabet value has four zero low bits. A two-octet
final quantum has three alphabet characters and one padding sign; its third
alphabet value has two zero low bits. Padding terminates the input.

The grammar permits a single U+0020 between encoded characters, including
between two terminal padding signs. Leading, trailing and repeated spaces,
tab, carriage return, line feed and other Unicode whitespace are invalid.
There is no line-length restriction. XML Schema pre-lexical whitespace
processing is separate from this raw RDF lexical mapping, as specified in
XSD §2.3 and §4.1.4. No trimming, whitespace collapse, URL-safe alphabet
substitution or invalid-character skipping occurs.

Each value retains the original lexical string separately from its decoded
octets. Within a public type, equality and hashing use the octets. Serde carries
the original lexical string in text and binary formats and reapplies the same
constructor on decode. It cannot supply unchecked octets or a mismatching
cached value. This semantic API does not change RDF term identity, datatype
recognition maps, entailment presets or experimental byte-literal models.

The original UTF-8 input has a limit of 1,048,576 bytes, checked before grammar
validation. Oversized input returns a resource refusal distinct from lexical
invalidity. Decoding uses a four-character base64 quantum and a retained octet
buffer bounded by the original input. The encoded input is borrowed during
validation, and the original spelling is copied only after successful decoding.
Consumers own transport decoding and aggregate retained-value budgets.
