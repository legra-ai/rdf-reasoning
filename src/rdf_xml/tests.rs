//! RDF XMLLiteral requirements and DOM identity regressions.
use super::*;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
fn value(text: &str) -> RdfXmlLiteralValue {
    RdfXmlLiteralValue::parse_lexical(text).unwrap()
}
fn hash(v: &RdfXmlLiteralValue) -> u64 {
    let mut h = DefaultHasher::new();
    v.hash(&mut h);
    h.finish()
}

/// RDF 1.2 A.2: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-XMLLiteral> — DOM normalization merges exclusive Text, preserving comments and PI.
/// Requirement RDF12-XML-VALUES: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-XMLLiteral>.
#[test]
fn xml_value_identity_uses_normalized_nodes_and_preserves_lexical_spelling() {
    let a = value("a&amp;b<e b='2' a='1'/>");
    let b = value("a&#38;b<e a=\"1\" b=\"2\"></e>");
    assert_eq!(a, b);
    assert_eq!(hash(&a), hash(&b));
    assert_ne!(a.lexical(), b.lexical());
    assert_ne!(value("ab"), value("a<!--c-->b"));
    assert_ne!(value("<?t a?>"), value("<?t b?>"));
    assert_eq!(value("<?t   a?>"), value("<?t a?>"));
    assert_ne!(value("é"), value("e\u{301}"));
    assert_eq!(value(""), value(""));
    assert_eq!(value("\u{feff}"), value("&#xFEFF;"));
    assert_ne!(value("<![CDATA[a]]>"), value("a"));
    assert_ne!(value("<![CDATA[]]>"), value(""));
    assert_ne!(value("<![CDATA[a]]><![CDATA[b]]>"), value("<![CDATA[ab]]>"));
}

/// RDF 1.2 A.2 / DOM isEqualNode: element prefixes matter; attributes compare namespace/local/value without order or attribute prefix.
/// Requirement RDF12-XML-VALUES: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-XMLLiteral>.
#[test]
fn xml_dom_identity_preserves_namespace_declarations_and_element_prefixes() {
    let a = value("<r xmlns:p='urn:u' xmlns:q='urn:u' p:a='1'/>");
    let b = value("<r q:a='1' xmlns:q='urn:u' xmlns:p='urn:u'/>");
    assert_eq!(a, b);
    assert_eq!(hash(&a), hash(&b));
    let first = value("<r xmlns:a='urn:a' xmlns:b='urn:b'><a:x b:y='1'/></r>");
    let reordered = value("<r xmlns:b='urn:b' xmlns:a='urn:a'><a:x b:y='1'/></r>");
    assert_eq!(first, reordered);
    assert_eq!(hash(&first), hash(&reordered));
    assert_ne!(
        value("<r xmlns:p='urn:u' xmlns:q='urn:u'><p:x/></r>"),
        value("<r xmlns:p='urn:u' xmlns:q='urn:u'><q:x/></r>")
    );
    assert_ne!(value("<r/>"), value("<r xmlns=''/>"));
    assert_ne!(value("<r xmlns:p='urn:u'/>"), value("<r xmlns:p='urn:v'/>"));
    assert_ne!(
        value("<r xmlns='urn:u' xmlns:p='urn:u' a='1'/>"),
        value("<r xmlns='urn:u' xmlns:p='urn:u' p:a='1'/>")
    );
    assert_eq!(
        value("<p:r xmlns:p='urn:a&amp;b'/>"),
        value("<p:r xmlns:p='urn:a&#38;b'></p:r>")
    );
    assert!(RdfXmlLiteralValue::parse_lexical("<a xmlns='relative'/>").is_ok());
}

/// XML1.1 §§2.2,2.11,3.3.3: normalize literal line endings before expanding references; restricted characters require references.
/// Requirement RDF12-XML-VALUES: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-XMLLiteral>.
#[test]
fn xml11_characters_line_endings_and_attribute_normalization_are_explicit() {
    assert_eq!(
        value("a\r\nb\r\u{85}c\u{85}d\u{2028}e\rf"),
        value("a\nb\nc\nd\ne\nf")
    );
    assert_ne!(value("&#x85;"), value("\u{85}"));
    assert_ne!(value("&#x2028;"), value("\u{2028}"));
    assert_eq!(value("<a x='a\tb\nc'/>"), value("<a x='a b c'/>"));
    assert_ne!(value("<a x='a&#x9;b'/>"), value("<a x='a b'/>"));
    assert!(RdfXmlLiteralValue::parse_lexical("&#x1;&#x7F;&#x86;").is_ok());
    assert!(RdfXmlLiteralValue::parse_lexical("\u{1ffff}").is_ok());
    for invalid in [
        "\0",
        "&#0;",
        "\u{1}",
        "\u{7f}",
        "&#xD800;",
        "&#xFFFF;",
        "\u{fffe}",
        "&#x110000;",
    ] {
        assert_eq!(
            RdfXmlLiteralValue::parse_lexical(invalid),
            Err(RdfXmlLiteralError::InvalidLexical),
            "{invalid:?}"
        );
    }
}

/// RDF 1.2 A.2 / Namespaces1.0 third edition: balanced, self-contained content with declared prefixes and unique expanded attributes.
/// Requirement RDF12-XML-VALUES: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#section-XMLLiteral>.
#[test]
fn xml_lexical_admission_rejects_namespace_and_content_violations() {
    for invalid in [
        "<p:a/>",
        "<a xmlns:p=''/>",
        "<a xmlns:xml='urn:bad'/>",
        "<a xmlns:p='http://www.w3.org/XML/1998/namespace'/>",
        "<a xmlns='http://www.w3.org/XML/1998/namespace'/>",
        "<a xmlns:xmlns='urn:x'/>",
        "<xmlns:a/>",
        "<a xmlns:p='urn:x' xmlns:q='urn:x' p:x='1' q:x='2'/>",
        "<a x='1' x='2'/>",
        "<a x='1'y='2'/>",
        "<a xmlns='not a URI'/>",
        "<a:b:c/>",
        "<1a/>",
        "<a\u{fdd0}/>",
        "<a>",
        "<a></b>",
        "<!DOCTYPE a><a/>",
        "<?xml version='1.1'?>",
        "<?XML a?>",
        "&external;",
        "a]]>b",
        "<a x='<'/>",
        "<!--a--b-->",
        "<![CDATA[open",
        "</_rdf_literal_><evil/><_rdf_literal_>",
    ] {
        assert_eq!(
            RdfXmlLiteralValue::parse_lexical(invalid),
            Err(RdfXmlLiteralError::InvalidLexical),
            "{invalid:?}"
        );
    }
    for valid in [
        "<a/><b/>",
        "<é/>",
        "<a\u{b7}/>",
        "<\u{10000}/>",
        "<a xml:lang='en'/>",
        "<a xmlns:XMLfoo='urn:x'><XMLfoo:b/></a>",
        "<?a:b ok?>",
    ] {
        assert!(RdfXmlLiteralValue::parse_lexical(valid).is_ok(), "{valid}");
    }
}

/// Checked XMLLiteral transport repeats admission in text and non-self-describing binary formats.
#[test]
fn xml_values_round_trip_and_reject_invalid_semantic_transport() {
    let a = value("<r xmlns:p='urn:u'>a&amp;<![CDATA[b]]><?t c?><!--d--><p:e/></r>");
    let bytes = postcard::to_allocvec(&a).unwrap();
    let decoded: RdfXmlLiteralValue = postcard::from_bytes(&bytes).unwrap();
    assert_eq!(a, decoded);
    assert_eq!(a.lexical(), decoded.lexical());
    assert_eq!(
        serde_json::from_str::<RdfXmlLiteralValue>(&serde_json::to_string(&a).unwrap()).unwrap(),
        a
    );
    for invalid in ["<p:a/>", "&#0;", "<!DOCTYPE x>"] {
        assert!(
            postcard::from_bytes::<RdfXmlLiteralValue>(&postcard::to_allocvec(invalid).unwrap())
                .is_err()
        );
        assert!(
            serde_json::from_str::<RdfXmlLiteralValue>(&serde_json::to_string(invalid).unwrap())
                .is_err()
        );
    }
}

/// Resource refusals do not establish ill-typedness; exact byte/depth/node boundaries are checked.
#[test]
fn xml_resource_boundaries_are_distinct_from_invalid_lexical_forms() {
    assert!(RdfXmlLiteralValue::parse_lexical(&" ".repeat(RDF_XML_LITERAL_MAX_BYTES)).is_ok());
    assert_eq!(
        RdfXmlLiteralValue::parse_lexical(&" ".repeat(RDF_XML_LITERAL_MAX_BYTES + 1)),
        Err(RdfXmlLiteralError::InputTooLarge)
    );
    let limit = RDF_XML_LITERAL_MAX_DEPTH;
    assert!(
        RdfXmlLiteralValue::parse_lexical(&format!(
            "{}{}",
            "<a>".repeat(limit),
            "</a>".repeat(limit)
        ))
        .is_ok()
    );
    assert_eq!(
        RdfXmlLiteralValue::parse_lexical(&format!(
            "{}{}",
            "<a>".repeat(limit + 1),
            "</a>".repeat(limit + 1)
        )),
        Err(RdfXmlLiteralError::TooDeep)
    );
    assert!(
        RdfXmlLiteralValue::parse_lexical(&"<!---->".repeat(RDF_XML_LITERAL_MAX_NODES)).is_ok()
    );
    assert_eq!(
        RdfXmlLiteralValue::parse_lexical(&"<!---->".repeat(RDF_XML_LITERAL_MAX_NODES + 1)),
        Err(RdfXmlLiteralError::TooManyNodes)
    );
}

/// Per-literal storage must share a declared namespace URI across repeated expanded names.
#[test]
fn repeated_expanded_names_intern_large_namespace_bytes_once() {
    let uri = format!("urn:{}", "a".repeat(32768));
    let input = format!("<r xmlns:p='{uri}'>{}</r>", "<p:e/>".repeat(256));
    let parsed = value(&input);
    let Node::Element(root) = &parsed.nodes[0] else {
        panic!("root element")
    };
    let Node::Element(first) = &root.children[0] else {
        panic!("first child")
    };
    assert_eq!(
        parsed
            .namespaces
            .iter()
            .filter(|name| name.as_str() == uri.as_str())
            .count(),
        1
    );
    for child in &root.children {
        let Node::Element(child) = child else {
            panic!("child element")
        };
        assert_eq!(first.namespace, child.namespace);
    }
}

/// XML1.1 §2.11 and §3.3.3 apply in every literal content location, before reference expansion.
#[test]
fn line_end_and_reference_rules_apply_in_attributes_comments_pi_and_cdata() {
    assert_eq!(
        value("<r a='x\r\u{85}y'><!--x\r\u{85}y--><?t x\r\u{85}y?><![CDATA[x\r\u{85}y]]></r>"),
        value("<r a='x y'><!--x\ny--><?t x\ny?><![CDATA[x\ny]]></r>")
    );
    let parsed = value("<r a='&#x9;&#xA;&#xD;'/>");
    let Node::Element(root) = &parsed.nodes[0] else {
        panic!("element")
    };
    assert_eq!(root.attributes.values().next().unwrap(), "\t\n\r");
    assert_ne!(parsed, value("<r a='\t\n\r'/>"));
    assert_eq!(value("&#x61;&#x62;"), value("ab"));
    assert!(value("").nodes.is_empty());
    assert_ne!(value("a<![CDATA[]]>b"), value("ab"));
    assert!(RdfXmlLiteralValue::parse_lexical("<![CDATA[&#0;]]><!--&#0;--><?t &#0;?>").is_ok());
}

/// Namespaces1.0 §6 scopes declarations to their element, including empty-element and sibling boundaries.
#[test]
fn namespace_shadowing_is_popped_at_empty_and_ordinary_end_tags() {
    let parsed = value("<r xmlns:p='urn:outer'><a xmlns:p='urn:inner'><p:e/></a><p:e/></r>");
    let Node::Element(root) = &parsed.nodes[0] else {
        panic!("root")
    };
    let Node::Element(a) = &root.children[0] else {
        panic!("a")
    };
    let Node::Element(inner) = &a.children[0] else {
        panic!("inner")
    };
    let Node::Element(outer) = &root.children[1] else {
        panic!("outer")
    };
    assert_eq!(parsed.namespaces[inner.namespace.0], "urn:inner");
    assert_eq!(parsed.namespaces[outer.namespace.0], "urn:outer");
    assert!(RdfXmlLiteralValue::parse_lexical("<r><a xmlns:p='urn:inner'/><p:e/></r>").is_err());
}

/// XML1.1 §2.3 / Namespaces1.0 QName: exact NameStartChar ranges and added continuation characters.
#[test]
fn xml_name_unicode_boundary_ranges_and_ncname_positions_are_checked() {
    for code in [
        0xc0, 0xd6, 0xd8, 0xf6, 0xf8, 0x2ff, 0x370, 0x37d, 0x37f, 0x1fff, 0x200c, 0x200d, 0x2070,
        0x218f, 0x2c00, 0x2fef, 0x3001, 0xd7ff, 0xf900, 0xfdcf, 0xfdf0, 0xfffd, 0x10000, 0xeffff,
    ] {
        let c = char::from_u32(code).unwrap();
        assert!(
            RdfXmlLiteralValue::parse_lexical(&format!("<{c}/>")).is_ok(),
            "{code:x}"
        );
    }
    for code in [
        0xb7, 0xd7, 0xf7, 0x300, 0x36f, 0x37e, 0x200b, 0x200e, 0x206f, 0x2190, 0x2bff, 0x2ff0,
        0x3000, 0xe000, 0xf8ff, 0xfdd0, 0xfdef, 0xfffe, 0xf0000,
    ] {
        let c = char::from_u32(code).unwrap();
        assert_eq!(
            RdfXmlLiteralValue::parse_lexical(&format!("<{c}/>")),
            Err(RdfXmlLiteralError::InvalidLexical),
            "{code:x}"
        );
    }
    for c in [
        '0', '-', '.', '\u{b7}', '\u{300}', '\u{36f}', '\u{203f}', '\u{2040}',
    ] {
        assert!(RdfXmlLiteralValue::parse_lexical(&format!("<a{c}/>")).is_ok());
    }
}

/// Semantic transport cannot bypass resource limits after lexical UTF-8 decoding.
#[test]
fn binary_and_json_transport_reapply_xml_depth_and_node_budgets() {
    let deep = format!(
        "{}{}",
        "<a>".repeat(RDF_XML_LITERAL_MAX_DEPTH + 1),
        "</a>".repeat(RDF_XML_LITERAL_MAX_DEPTH + 1)
    );
    let nodes = "<!---->".repeat(RDF_XML_LITERAL_MAX_NODES + 1);
    for lexical in [deep, nodes] {
        assert!(
            postcard::from_bytes::<RdfXmlLiteralValue>(&postcard::to_allocvec(&lexical).unwrap())
                .is_err()
        );
        assert!(
            serde_json::from_str::<RdfXmlLiteralValue>(&serde_json::to_string(&lexical).unwrap())
                .is_err()
        );
    }
}
