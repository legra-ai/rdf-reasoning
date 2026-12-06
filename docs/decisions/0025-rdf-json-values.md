# ADR 0025: Checked RDF JSON interpretation and value identity

[RDF 1.2 Concepts Appendix A.3](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-json)
defines `rdf:JSON` using [RFC 8259](https://www.rfc-editor.org/rfc/rfc8259)
and [I-JSON](https://www.rfc-editor.org/rfc/rfc7493).
[`RdfJsonValue`](https://docs.rs/rdf-reasoning/latest/rdf_reasoning/struct.RdfJsonValue.html)
maps literal text to a semantic JSON identity. RDF term identity and
selection of the datatype recognition map are separate contracts.

The value retains the original lexical string and an internal typed tree.
Equality and Hash use the tree: decoded strings without Unicode normalization,
booleans/null distinct from numbers, ordered arrays, and unordered objects with
exact decoded string keys. Duplicate decoded names are invalid, including
escape-equivalent names. Lone surrogates and every Unicode noncharacter are
invalid in keys and string values. Escaped NUL and valid surrogate pairs remain
legal. JSON syntax is checked without repair, comments or non-JSON whitespace.

The parser uses `serde_json` raw values for RFC 8259 grammar and borrows
raw child slices for independent numeric interpretation. A custom object
visitor rejects duplicate names before BTreeMap insertion can erase them. Raw
numbers convert directly at binary64 precision using Rust's nearest ties-to-even
`FromStr` contract ([ADR 0011](0011-floating-lexical-mapping.md)). Conversion
retains signed zero and subnormals and overflows to signed infinity. No integer/decimal intermediate, decimal formatting or binary32
rounding is involved. NaN is not reachable from the admitted lexical grammar.
RFC 7493 gives finite-number guidance, and the RDF mapping admits infinite
overflow results.

Transport is the original lexical string in JSON and binary Serde. Decode
reapplies the same lexical/value interpretation. This avoids exposing unchecked
AST, float bit patterns or externally supplied canonical keys. Equal values may
serialize differently, just as preserved language-tag spelling can coexist with
case-insensitive identity. This semantic equality must never replace RDF term
identity in a structural graph set.

Each literal has explicit resource caps of 1,048,576 UTF-8 input bytes,
65,536 value nodes including the root, and 32 child edges from root depth zero.
Object keys are names, not additional value nodes. These caps apply to both
construction and semantic deserialization. Byte/depth/node errors are distinct
from invalid lexical form; a resource refusal is not a datatype inconsistency
verdict. No partial semantic value is returned. Collections and raw slices are
bounded by the single input byte cap and semantic node/depth caps, never by a
graph. Callers still budget incoming transport decoding and retained values;
constructing one bounded key does not authorize accumulating a graph in memory.

The value supplies equality, hashing, lexical access, and a numeric-root
accessor. Lexical transport preserves the source spelling even when the
semantic number overflows to infinity.

## References

- [Rust binary64 parsing](https://doc.rust-lang.org/std/primitive.f64.html#impl-FromStr-for-f64)
