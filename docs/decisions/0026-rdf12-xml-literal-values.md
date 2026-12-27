# ADR 0026: RDF 1.2 XMLLiteral interpretation and DOM identity

[RDF 1.2 Concepts Appendix A.2](https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-XMLLiteral)
maps self-contained XML 1.1 content to a normalized Document Object Model
(DOM) fragment. [`RdfXmlLiteralValue`](https://docs.rs/rdf-reasoning/latest/rdf_reasoning/struct.RdfXmlLiteralValue.html)
makes that fragment comparable and hashable. RDF term identity, datatype
recognition, graph consistency, and entailment presets have separate contracts.

The parser uses `quick-xml` to tokenize UTF-8 events and validates content
against [XML 1.1](https://www.w3.org/TR/2006/REC-xml11-20060816/) and
[Namespaces in XML 1.0, Third Edition](https://www.w3.org/TR/2009/REC-xml-names-20091208/).
It checks character ranges, names and qualified names, references, required
whitespace between attributes, and namespace constraints.

Normalize literal CR/LF, CR/NEL, lone CR, NEL and LS before tokenization and
reference expansion. Numeric references retain the referenced character,
including referenced CR/LF/tab/NEL/LS. Restricted XML 1.1 characters are legal
only through references; NUL, surrogates and U+FFFE/U+FFFF are never legal.
Unlike I-JSON, XML 1.1 permits supplementary-plane noncharacters in content.
Attribute literal XML whitespace becomes spaces; referenced whitespace remains
unchanged. No DTD can occur inside self-contained XML content, so all attributes
use the undeclared/CDATA attribute normalization and only the five predefined
entities plus numeric references can expand. No declarations, DTD fetching or
external entity resolution are implemented or admitted.

Namespace declarations apply to the declaring element regardless of lexical
attribute order and are popped at both ordinary and empty-element boundaries.
The implicit `xml` prefix has its standard binding. Reject unbound prefixes, prefix
undeclaration, reserved prefix/URI misuse and duplicate expanded attributes.
Namespace declarations must contain an [RFC 3986 URI reference](https://www.rfc-editor.org/rfc/rfc3986).
The parser enforces the ASCII subset of the shared
[RFC 3987](https://www.rfc-editor.org/rfc/rfc3987) `IriRef` parser. Relative references are
admitted, although the namespace specification deprecates them. Compare exact
normalized URI strings without percent decoding, case folding or resolution.
A per-literal ordered namespace table with frame-owned undo entries makes
lookups logarithmic without cloning ancestor namespace maps. Namespace URI
strings are interned once within each literal, then privately ranked in lexical
URI order. Nodes store numeric namespace identities and the value retains the
canonical URI dictionary. This prevents a large binding from being copied,
compared or hashed for every repeated expanded name. Equal DOM trees have the
same declaration attributes and resolved namespace set, so this representation
preserves equality regardless of declaration order. Each literal owns its
namespace dictionary.

DOM identity includes element namespace, prefix, local name and children;
attributes compare unordered namespace/local/value triples, ignoring attribute
prefix. Namespace-declaration attributes participate in identity even when unused.
Text, CDATA, comments, and processing instructions are distinct node types. [DOM normalization](https://dom.spec.whatwg.org/commit-snapshots/ddfb52fde44069e2f77b839bdf114eeefc87e3f7/#dom-node-normalize)
removes empty exclusive Text nodes and merges adjacent exclusive Text
nodes. CDATA (including empty sections), comments, processing instructions,
and namespace declarations retain their identity. Textual quote/entity
spelling and attribute order do not affect the mapped value.

RDF 1.2 Concepts defines the lexical space as content that yields "a document
conforming to Namespaces in XML 1.0 (Third Edition)", and
[there](https://www.w3.org/TR/2009/REC-xml-names-20091208/#ns-decl) a namespace
name "MUST be either a URI reference — the namespace name identifying the
namespace — or an empty string". So a literal with other characters than ASCII
in a namespace name is ill-typed, and `RdfXmlLiteralValue` refuses it.
[Section 8](https://www.w3.org/TR/2009/REC-xml-names-20091208/#Conformance) of the
same standard says that a processor is "not REQUIRED to check that namespace
names are URI references [RFC3986]". So reading and writing such content is
allowed: `Rdf11XmlCanonicalForm` and
`canonicalize_xml10_fragment_with_namespace_context` take every IRI reference
that is not relative, declared or inherited, and write it without percent
encoding or normalization. The private type `NamespaceNames` tells the shared
parser which names the operation takes; the XML version does not decide it.

A synthetic unnamespaced root admits content sequences rather than just whole
XML documents, and prevents leading U+FEFF content from being consumed as an
encoding BOM. It does not contribute to the returned value. Track the completed
root and reject boundary escape or trailing events; no prefix/inherited namespace
is supplied by the wrapper. Preserve original lexical input separately from the
semantic key. JSON and binary Serde carry that lexical string and reapply all
checks; no unchecked AST or canonical key can enter through deserialization.

Resource policy is explicit and per literal: 1,048,576 original UTF-8 bytes,
64 semantic child edges below fragment depth zero, and 65,536 retained nodes
plus attributes (including namespace-declaration attributes). Synthetic root
bookkeeping does not count. Node/depth/byte errors are distinct from lexical
invalidity and do not establish an inconsistent graph. Stop on the first error
and return no partial value. Namespaces, frames and DOM children are bounded by
these caps; callers still own input transport and retained-value budgets.

## References

- [DOM node equality](https://dom.spec.whatwg.org/commit-snapshots/ddfb52fde44069e2f77b839bdf114eeefc87e3f7/#concept-node-equals)
