# ADR 0025: Checked RDF JSON interpretation and value identity

RDF 1.2 Concepts Appendix A.3 defines rdf:JSON using RFC8259 and I-JSON
(RFC7493). Implement its lexical-to-value mapping separately from RDF literal
term identity and separately from the mandatory default datatype recognition
map. This API does not select a new entailment preset, implement graph
consistency or make a consumer recognize rdf:JSON automatically.

RdfJsonValue retains the original lexical string and an internal typed tree.
Equality and Hash use the tree: decoded strings without Unicode normalization,
booleans/null distinct from numbers, ordered arrays, and unordered objects with
exact decoded string keys. Duplicate decoded names are invalid, including
escape-equivalent names. Lone surrogates and every Unicode noncharacter are
invalid in keys and string values. Escaped NUL and valid surrogate pairs remain
legal. JSON syntax is checked without repair, comments or non-JSON whitespace.

Use serde_json raw_value for RFC8259 lexical grammar and borrowed raw child
slices, not serde_json::Value or its numeric interpretation. A custom object
visitor rejects duplicate names before BTreeMap insertion can erase them. Raw
numbers convert directly at binary64 precision using Rust's nearest ties-to-even
FromStr contract (ADR0011), retaining signed zero, subnormals and overflow to
signed infinity. No integer/decimal intermediate, decimal formatting or binary32
rounding is involved. NaN is not reachable from the admitted lexical grammar.
RFC7493's finite-number guidance is SHOULD, not MUST; the RDF definition
explicitly describes infinite overflow results. Do not reject them as ill-typed.

Transport is the original lexical string in JSON and binary Serde. Decode
reapplies the same lexical/value interpretation. This avoids exposing unchecked
AST, float bit patterns or externally supplied canonical keys. Equal values may
serialize differently, just as preserved language-tag spelling can coexist with
case-insensitive identity. This semantic equality must never replace RDF term
identity in a structural graph set.

One literal has fixed explicit resource caps: 1,048,576 UTF-8 input bytes,
65,536 value nodes including the root, and 32 child edges from root depth zero.
Object keys are names, not additional value nodes. These caps apply to both
construction and semantic deserialization. Byte/depth/node errors are distinct
from invalid lexical form; a resource refusal is not a datatype inconsistency
verdict. No partial semantic value is returned. Collections and raw slices are
bounded by the single input byte cap and semantic node/depth caps, never by a
graph. Callers still budget incoming transport decoding and retained values;
constructing one bounded key does not authorize accumulating a graph in memory.

The supported operation is an opaque comparable/hashable semantic value with
lexical access and a numeric-root accessor, not a canonical JSON serializer or
arbitrary JSON AST editor. Overflow results need not have a finite JSON numeric
serialization; lexical transport retains the source spelling. No HTML/XMLLiteral
mapping or datatype cross-equality is implied.

Requirement-specific Rust tests precede implementation. They cover recursive
map/list identity, duplicate decoded names, Unicode/grammar boundaries, exact
binary64 midpoint fixtures, signed zero/underflow/overflow, checked JSON/Postcard
transport and resource boundaries. HTML/XMLLiteral remain separate work.

Sources:
- https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-json
- https://www.rfc-editor.org/rfc/rfc8259
- https://www.rfc-editor.org/rfc/rfc7493
- https://doc.rust-lang.org/std/primitive.f64.html#impl-FromStr-for-f64
