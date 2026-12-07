# ADR 0011: Checked floating lexical grammar and direct IEEE conversion

The `OwlNumericDatatype::parse_lexical` entry point maps
[XML Schema float and double](https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#float)
to [OWL numeric identity keys](0007-numeric-domain-membership.md).
It checks the unmodified RDF lexical form against the ASCII decimal or
scientific grammar, accepting the exact special spellings `INF`, `+INF`, `-INF`,
and `NaN`. Surrounding and internal whitespace are invalid. The grammar scan
rejects host-parser extensions. XML Schema's `whiteSpace` facet belongs to
schema-validation preprocessing, separate from the raw lexical mapping under
[§2.3](https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#dt-lexical-mapping)
and [§4.1.4](https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#cvc-datatype-valid).

The [Rust floating parser](https://doc.rust-lang.org/std/primitive.f32.html#impl-FromStr-for-f32)
rounds directly to the selected binary32 or binary64 precision, nearest with
ties to even. Direct target-width conversion avoids double rounding. Overflow
produces signed infinity. Underflow rounds to a subnormal or signed zero.
Exact zero preserves the lexical sign regardless of exponent size. Conversion
requires no explicit power expansion. The caller owns input and decoder budgets.

The resulting value retains the target space, signed zero, and one canonical
NaN per floating space. Numeric membership, diagnostics, and checked transport
use that identity.
