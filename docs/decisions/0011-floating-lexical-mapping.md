# ADR 0011: Checked floating lexical grammar and direct IEEE conversion

The `OwlNumericDatatype::parse_lexical` entry point maps
[XML Schema float and double](https://www.w3.org/TR/xmlschema11-2/#float)
to [OWL numeric identity keys](0007-numeric-domain-membership.md).
It trims outer XML whitespace and checks the ASCII decimal or scientific
grammar, accepting the exact special spellings `INF`, `+INF`, `-INF`,
and `NaN`. The grammar scan rejects host-parser extensions.

The [Rust floating parser](https://doc.rust-lang.org/std/primitive.f32.html#impl-FromStr-for-f32)
rounds directly to the selected binary32 or binary64 precision, nearest with
ties to even. Direct target-width conversion avoids double rounding. Overflow
produces signed infinity. Underflow rounds to a subnormal or signed zero.
Exact zero preserves the lexical sign regardless of exponent size. Conversion
requires no explicit power expansion. The caller owns input and decoder budgets.

The resulting value retains the target space, signed zero, and one canonical
NaN per floating space. Numeric membership, diagnostics, and checked transport
use that identity.
