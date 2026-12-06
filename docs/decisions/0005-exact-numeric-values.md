# ADR 0005: Share exact finite numeric keys independently of lexical interpretation

[`ExactNumber`](https://docs.rs/rdf-reasoning/latest/rdf_reasoning/struct.ExactNumber.html)
is a mathematical equality key for finite numeric values. It lets a
Python-reference RDFS adapter compare cached numeric values across RDF
lexical forms and numeric representations without rounding them to decimal
strings or limiting them to fixed-width integers.

The key consists of a canonical reduced rational coefficient and signed powers
of two and five. Normalization removes those factors from the numerator and
denominator, canonicalizes sign and zero, and checks exponent arithmetic.
Binary64 construction uses exact bits. Large powers stay compact. Allocation
belongs to one caller-owned value. Checked Serde transports integer operands as
strings and exponents as signed fields and applies the same normalization on
decode. The adapter preserves source literal lexical identity.

[`LiteralRuleId`](https://docs.rs/rdf-reasoning/latest/rdf_reasoning/enum.LiteralRuleId.html)
defines positive object substitution over an explicit binary value-class
relation, which associates a literal with a caller-defined equality class.
Adapters supply the class semantics or reject the relation. Lexical validity,
Boolean coercion, special values, and context-dependent Python behavior belong
to their selected interpretation contracts.

[OWL 2 numeric identity](0006-finite-owl-numeric-identity.md) distinguishes the
decimal, float, and double value spaces and distinguishes floating signed zeros.
The mathematical key compares across representations and collapses signed zeros.
Each profile uses the equality policy it names.
