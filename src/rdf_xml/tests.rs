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
#[test]
fn xml_value_identity_uses_normalized_nodes_and_preserves_lexical_spelling() {
    let a = value("a&amp;b<e b='2' a='1'/>");
    let b = value("a&#38;b<e a=\"1\" b=\"2\"></e>");
    assert_eq!(a, b);
    assert_eq!(hash(&a), hash(&b));
    assert_ne!(a.lexical(), b.lexical());
    assert_ne!(value("ab"), value("a<!--c-->b"));
    assert_ne!(value("<?t a?>"), value("<?t b?>"));
    assert_ne!(value("é"), value("e\u{301}"));
    assert_eq!(value(""), value(""));
    assert_eq!(value("\u{feff}"), value("&#xFEFF;"));
    assert_ne!(value("<![CDATA[a]]>"), value("a"));
    assert_ne!(value("<![CDATA[]]>"), value(""));
    assert_ne!(value("<![CDATA[a]]><![CDATA[b]]>"), value("<![CDATA[ab]]>"));
}

/// RDF 1.2 A.2 / DOM isEqualNode: element prefixes matter; attributes compare namespace/local/value without order or attribute prefix.
#[test]
fn xml_dom_identity_preserves_namespace_declarations_and_element_prefixes() {
    let a = value("<r xmlns:p='urn:u' xmlns:q='urn:u' p:a='1'/>");
    let b = value("<r q:a='1' xmlns:q='urn:u' xmlns:p='urn:u'/>");
    assert_eq!(a, b);
    assert_eq!(hash(&a), hash(&b));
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
