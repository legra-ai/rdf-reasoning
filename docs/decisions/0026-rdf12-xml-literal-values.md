# ADR 0026: RDF 1.2 XMLLiteral interpretation and DOM identity

RDF 1.2 Concepts Appendix A.2 defines self-contained XML 1.1 content conforming
to Namespaces in XML 1.0 (Third Edition), mapped to a normalized DOM fragment.
Implement a comparable/hashable semantic value independently of RDF term
identity, datatype-map selection, graph consistency and entailment presets.
This is the selected RDF 1.2 mapping; it does not claim the historical RDF 1.1
XML 1.0 mapping or XML canonicalization.

Use quick-xml 0.42.0 as a UTF-8 event tokenizer, not as the character, QName or
namespace authority. Own XML 1.1 Char/RestrictedChar and Name/NCName ranges,
reference admission, start-tag attribute separation and namespace constraints.
A retained red-to-green regression demonstrates the tokenizer accepting adjacent
attributes without the mandatory separating whitespace; the semantic boundary
rejects that input. Tokenizer recovery cannot authorize malformed XML content.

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
The implicit xml prefix remains fixed. Reject unbound prefixes, prefix
undeclaration, reserved prefix/URI misuse and duplicate expanded attributes.
Namespace declarations must contain a URI reference under RFC3986; enforce the
ASCII subset of the shared RFC3987 IriRef parser. Relative references are
admitted, although the namespace specification deprecates them. Compare exact
normalized URI strings without percent decoding, case folding or resolution.
A per-literal ordered namespace table with frame-owned undo entries makes
lookups logarithmic without cloning ancestor namespace maps. Namespace URI
strings are interned once within each literal, then privately ranked in lexical
URI order. Nodes store numeric namespace identities and the value retains the
canonical URI dictionary. This prevents a large binding from being copied,
compared or hashed for every repeated expanded name. Equal DOM trees have the
same declaration attributes and resolved namespace set, so this representation
does not add an equality constraint or depend on declaration order. No global interner
or graph-sized identity map is added.

DOM identity includes element namespace, prefix, local name and children;
attributes compare unordered namespace/local/value triples, ignoring attribute
prefix. Namespace-declaration attributes remain attributes and can change
identity even when unused. Preserve Text, CDATASection, Comment and
ProcessingInstruction node distinctions. Normalize removes empty exclusive Text
and merges adjacent exclusive Text; it does not merge across CDATA, comment or
PI, remove empty CDATA, or erase namespace declarations. Textual quote/entity
spelling and attribute order do not affect the mapped value.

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

Eleven requirement-specific Rust unit tests cover normalized identity, namespace
and attribute behavior, XML 1.1 character/EOL/reference distinctions, QName
Unicode boundaries, balanced/self-contained admission, checked JSON/Postcard,
exact resource boundaries and interned large namespace bytes. This adds no HTML
mapping; its no-context parsing/DOM contract remains separate work.

Pinned normative sources:
- RDF 1.2 Concepts CRD 16 November 2026, Appendix A.2:
  https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-XMLLiteral
- XML 1.1 Second Edition, 16 August 2006, §§2.2,2.3,2.11,3.3.3:
  https://www.w3.org/TR/2006/REC-xml11-20060816/
- Namespaces in XML 1.0 Third Edition, 8 December 2009, §§3–6:
  https://www.w3.org/TR/2009/REC-xml-names-20091208/
- DOM Standard commit ddfb52fde44069e2f77b839bdf114eeefc87e3f7
  (25 November 2026), reviewed 3 December 2026:
  https://dom.spec.whatwg.org/commit-snapshots/ddfb52fde44069e2f77b839bdf114eeefc87e3f7/#dom-node-normalize
  https://dom.spec.whatwg.org/commit-snapshots/ddfb52fde44069e2f77b839bdf114eeefc87e3f7/#concept-node-equals
