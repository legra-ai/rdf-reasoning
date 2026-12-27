# ADR 0033: XML 1.0 exclusive canonical output

`Rdf11XmlCanonicalForm` computes [Exclusive XML Canonicalization 1.0](https://www.w3.org/TR/2002/REC-xml-exc-c14n-20020718/) with comments and an empty InclusiveNamespaces PrefixList for self-contained [XML 1.0 Fifth Edition](https://www.w3.org/TR/2008/REC-xml-20081126/) content. This source-to-output operation does not replace DOM equality or assert a canonical representative for every XMLLiteral DOM value. [RDF 1.1 XMLLiteral](https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#section-XMLLiteral) describes DOM interpretation and canonical mapping separately.

Balanced tokenization, namespace checks and resource limits are shared with the XML 1.1 interpreter, selecting XML 1.0 characters and line endings explicitly. Canonical writing reparses validated source to retain qualified attribute names: DOM attribute equality excludes prefixes, while canonical syntax preserves them. No prefix metadata changes XML 1.1 DOM equality/hash.

A namespace-neutral synthetic element embeds the content sequence. Its node is excluded; its children and descendants form the selected node set. Fragment text, comments and processing instructions retain order without document-root newline rules or a serialized wrapper. Exclusive namespace rendering tracks visibly used bindings and restores them at element boundaries. Relative namespace names produce an operation error required by canonicalization, rather than being classified as invalid XML. A namespace name may be an IRI; [ADR 0026](0026-rdf12-xml-literal-values.md) says why the literal value refuses that.

Canonical bytes are distinct from DOM identity. Output can remove unused namespace declarations and CDATA boundaries, while qualified attribute prefixes can produce different bytes for DOM-equal attributes. No conversion promises an identical DOM roundtrip or uses canonical bytes as an XMLLiteral value key.

Input limits are 1,048,576 UTF-8 bytes, 64 child edges and 65,536 nodes plus attributes. Output is capped at 8,388,608 UTF-8 bytes. Prefix bindings, per-tag attributes and frame undo records are bounded by input/depth limits. Errors return no partial form. Checked JSON/Postcard transport carries original lexical input and recomputes output; externally supplied cached bytes cannot enter. Equality/hash of this operation result compare output bytes only, without defining RDF datatype value equality.

The separate `canonicalize_xml10_fragment_with_namespace_context` operation
supports the XML namespace portability rule in [RDFa Core 1.1 §7.5 step 11](https://www.w3.org/TR/rdfa-core/#s_sequence).
It accepts decoded, case-sensitive inherited bindings and renders active
namespaces on every top-level element after applying that child's declarations.
Descendants use ordinary exclusive rendering. No inherited XML attributes
are imported. The same parser validates the fragment and the supplied
namespace bindings, and context names and URIs count toward the byte limit.
Each inherited binding counts as one node-limit unit. The result is a string
rather than the checked exclusive canonical value described above.
