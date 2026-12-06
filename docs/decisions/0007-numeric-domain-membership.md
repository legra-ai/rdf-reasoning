# ADR 0007: Explicit non-finite identity and restricted numeric membership

[`OwlNumericValue`](https://docs.rs/rdf-reasoning/latest/rdf_reasoning/struct.OwlNumericValue.html)
represents interpreted decimal, float, and double values. It uses exact decimal
normalization and retains the distinct OWL value spaces, signed zeros, finite
floating bit patterns, and both signs of infinity. Each floating space has one
NaN identity, so construction canonicalizes payload, sign, and signaling
variants. Identity is reflexive, including for NaN.

Checked JSON and Postcard use fixed NaN bits. They reject other NaN encodings,
non-decimal rational payloads, unknown variants, and unknown fields. These
formats transport interpreted values. RDF term encoding and arithmetic
comparison have separate contracts.

[`OwlNumericDatatype`](https://docs.rs/rdf-reasoning/latest/rdf_reasoning/enum.OwlNumericDatatype.html)
identifies the datatype whose value space membership is being tested. Every
represented decimal belongs to decimal, rational, and real. Integer membership
uses normalized denominator and powers without expanding the exponents.
Float and double are disjoint from each other and from real, including zeros,
integral magnitudes, infinities, and NaN. The identity domain represents
decimal-derived rationals only. Unknown datatype selectors fail decoding.
[Derived integer constraints](0010-integer-decimal-lexical-mapping.md) use the
same numeric membership operation.

## References

- [OWL 2 Syntax §§4.1–4.2](https://www.w3.org/TR/2012/REC-owl2-syntax-20121211/#Datatype_Maps)
- [XML Schema 1.1 Datatypes §§3.3.4–3.3.5](https://www.w3.org/TR/xmlschema11-2/#float)
