# ADR 0010: Exact integer/decimal lexical mapping and derived ranges

[`OwlNumericDatatype`](https://docs.rs/rdf-reasoning/latest/rdf_reasoning/enum.OwlNumericDatatype.html)
maps lexical forms for [XML Schema decimal, integer, and the twelve built-in integer-derived datatypes](https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#decimal)
to exact normalized values in the OWL decimal space. The lexical mapping consumes
the unmodified RDF literal lexical form. Surrounding XML whitespace (space, tab,
carriage return, and line feed) is invalid. The grammar
requires an optional ASCII sign and at least one ASCII digit, and allows one
decimal point only for decimal. Internal whitespace, exponent notation,
Unicode digits, and malformed forms are invalid. The adapter retains the
source lexical identity.

[XML Schema 1.1 §2.3](https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#dt-lexical-mapping)
and [§4.1.4](https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#cvc-datatype-valid)
separate lexical mapping from schema-validation preprocessing. The `whiteSpace`
facet normalizes XML infoset values before datatype validation; it does not
extend the datatype's lexical space. RDF datatype interpretation applies the
lexical mapping to the literal's exact string and performs no schema whitespace
preprocessing.

Datatype selectors preserve exact IRIs through checked Serde. The shared
membership operation applies the same derived ranges for numeric clauses and
typed diagnostics. It checks integrality before using fixed-width temporaries
for finite bounds, rejects factors that exceed the largest bound without
expanding exponents, and checks unbounded sign restrictions against the
normalized numerator.

The mapping distinguishes malformed syntax, out-of-range values, unsupported
interpretation, and representation overflow. Exact normalization uses compact
signed exponents and rejects unrepresentable values. Allocation belongs to
one literal and callers own input budgets. [Floating lexical mapping](0011-floating-lexical-mapping.md)
has its own grammar and rounding contract. Real and rational lexical forms
are outside these selectors' lexical mapping domain.
