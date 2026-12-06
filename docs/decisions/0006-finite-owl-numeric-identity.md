# ADR 0006: Separate finite OWL numeric identity from mathematical equality

[`OwlFiniteNumericValue`](https://docs.rs/rdf-reasoning/latest/rdf_reasoning/struct.OwlFiniteNumericValue.html)
is an identity key for finite OWL decimal, binary32 float, and binary64 double
values. [OWL 2 Syntax §4.2](https://www.w3.org/TR/2012/REC-owl2-syntax-20121211/#Floating-Point_Numbers)
defines distinct numeric value spaces and distinguishes floating signed zero.
Value-space tags preserve those distinctions. Decimal construction uses
[exact numeric normalization](0005-exact-numeric-values.md) and checked
exponents. Floating construction retains exact bits, including subnormals and
signed zeros.

Equality and hashing use value identity. Facet ordering, IEEE arithmetic
comparison, and structural RDF term identity are separate operations.
Constructors and checked JSON and Postcard decoders reject infinity, NaN,
non-decimal rational payloads, unknown variants, and unknown fields. Equivalent
decimal wire forms normalize to the same finite decimal identity. Consumers
choose the finite OWL key or the reference mathematical key according to the
selected profile.
