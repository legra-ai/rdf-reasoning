//! XML 1.0 canonical output is separate from DOM value identity.
use crate::{
    Rdf11XmlCanonicalForm as Canonical, RdfXmlCanonicalError as Error, RdfXmlLiteralValue,
};

/// Requirement XML10-CHARACTERS: <https://www.w3.org/TR/2008/REC-xml-20081126/#charsets>
/// Requirement XML10-LINE-ENDINGS: <https://www.w3.org/TR/2008/REC-xml-20081126/#sec-line-ends>
#[test]
fn canonical_xml10_preserves_nel_and_ls_and_rejects_xml11_only_references() {
    let input = "<a>\u{85}\u{2028}\r\u{85}&#xD;</a>";
    assert_eq!(
        Canonical::canonicalize(input).unwrap().as_str(),
        "<a>\u{85}\u{2028}\n\u{85}&#xD;</a>"
    );
    assert_eq!(
        Canonical::canonicalize("<a>&#x1;</a>"),
        Err(Error::InvalidXml10)
    );
    assert!(RdfXmlLiteralValue::parse_lexical("<a>&#x1;</a>").is_ok());
}

/// Requirement XMLC14N-ATTRIBUTE-ORDER-AND-ESCAPING: <https://www.w3.org/TR/2002/REC-xml-exc-c14n-20020718/#sec-Specification>
#[test]
fn canonical_output_sorts_attributes_expands_empty_tags_and_escapes_exactly() {
    let input = "<p:r xmlns:p='urn:r' xmlns:z='urn:unused' b='&#x9;&#xA;&#xD;&quot;&amp;&lt;>' a='v'><![CDATA[<&>\r]]>&#xD;</p:r>";
    assert_eq!(
        Canonical::canonicalize(input).unwrap().as_str(),
        "<p:r xmlns:p=\"urn:r\" a=\"v\" b=\"&#x9;&#xA;&#xD;&quot;&amp;&lt;>\">&lt;&amp;&gt;\n&#xD;</p:r>"
    );
}

/// Requirement XMLC14N-VISIBLE-NAMESPACES: <https://www.w3.org/TR/2002/REC-xml-exc-c14n-20020718/#sec-Specification>
#[test]
fn exclusive_bindings_follow_visible_prefixes_and_restore_default_namespaces() {
    let input = "<r xmlns:p='urn:p' xmlns:unused='urn:u'><p:a p:k='v'/><q:b xmlns:q='urn:p' q:k='v'/><c xmlns='urn:def'><d xmlns=''/></c></r>";
    assert_eq!(
        Canonical::canonicalize(input).unwrap().as_str(),
        "<r><p:a xmlns:p=\"urn:p\" p:k=\"v\"></p:a><q:b xmlns:q=\"urn:p\" q:k=\"v\"></q:b><c xmlns=\"urn:def\"><d xmlns=\"\"></d></c></r>"
    );
    assert_eq!(
        Canonical::canonicalize("<a xmlns:p='relative'/>"),
        Err(Error::RelativeNamespace)
    );
}

/// Requirement XMLC14N-SELECTED-FRAGMENT-NODES: <https://www.w3.org/TR/2002/REC-xml-exc-c14n-20020718/#sec-Specification>
#[test]
fn fragment_comments_processing_instructions_and_text_have_no_wrapper() {
    assert_eq!(Canonical::canonicalize("").unwrap().as_str(), "");
    assert_eq!(
        Canonical::canonicalize("before<!--c--><?pi  data?><a/>between<![CDATA[x]]><b/>after")
            .unwrap()
            .as_str(),
        "before<!--c--><?pi data?><a></a>betweenx<b></b>after"
    );
    assert!(Canonical::canonicalize("<?xml version='1.0'?><a/>").is_err());
}

/// Requirement XMLC14N-ATTRIBUTE-QNAMES: <https://www.w3.org/TR/2002/REC-xml-exc-c14n-20020718/#sec-Specification>
#[test]
fn canonical_bytes_are_not_dom_equality_keys_and_transport_retains_source() {
    let left = "<a xmlns:p='urn:u' xmlns:q='urn:u' p:x='v'/>";
    let right = "<a xmlns:p='urn:u' xmlns:q='urn:u' q:x='v'/>";
    assert_eq!(
        RdfXmlLiteralValue::parse_lexical(left).unwrap(),
        RdfXmlLiteralValue::parse_lexical(right).unwrap()
    );
    assert_ne!(
        Canonical::canonicalize(left).unwrap(),
        Canonical::canonicalize(right).unwrap()
    );
    let canonical = Canonical::canonicalize(left).unwrap();
    assert_eq!(canonical.lexical(), left);
    assert_eq!(
        serde_json::from_str::<Canonical>(&serde_json::to_string(&canonical).unwrap()).unwrap(),
        canonical
    );
    assert_eq!(
        postcard::from_bytes::<Canonical>(&postcard::to_allocvec(&canonical).unwrap()).unwrap(),
        canonical
    );
    assert!(serde_json::from_str::<Canonical>("{\"canonical\":\"<a></a>\"}").is_err());
    assert_eq!(
        Canonical::canonicalize("<a xmlns:u='urn:u'/>").unwrap(),
        Canonical::canonicalize("<a/>").unwrap()
    );
    assert_ne!(
        RdfXmlLiteralValue::parse_lexical("<a xmlns:u='urn:u'/>").unwrap(),
        RdfXmlLiteralValue::parse_lexical("<a/>").unwrap()
    );
}

/// Requirement XMLC14N-NAMESPACE-SCOPE: <https://www.w3.org/TR/2002/REC-xml-exc-c14n-20020718/#sec-Specification>
#[test]
fn namespace_shadowing_is_restored_and_xml_prefix_is_implicit() {
    let input = "<p:r xmlns:p='urn:one' xmlns:xml='http://www.w3.org/XML/1998/namespace' xml:lang='en'><x xmlns:p='urn:two'><p:a/></x><p:b/></p:r>";
    let expected = "<p:r xmlns:p=\"urn:one\" xml:lang=\"en\"><x><p:a xmlns:p=\"urn:two\"></p:a></x><p:b></p:b></p:r>";
    assert_eq!(Canonical::canonicalize(input).unwrap().as_str(), expected);
    assert_eq!(
        Canonical::canonicalize(expected).unwrap().as_str(),
        expected
    );
    let input = "<a xmlns='urn:one'><b xmlns=''><c/></b><d/></a>";
    assert_eq!(
        Canonical::canonicalize(input).unwrap().as_str(),
        "<a xmlns=\"urn:one\"><b xmlns=\"\"><c></c></b><d></d></a>"
    );
    // QName-looking values do not visibly utilize a prefix.
    assert_eq!(
        Canonical::canonicalize("<a xmlns:p='urn:p' value='p:name'/>")
            .unwrap()
            .as_str(),
        "<a value=\"p:name\"></a>"
    );
}

#[test]
fn canonical_admission_and_expansion_caps_return_no_partial_form() {
    let input_limit = crate::RDF_XML_LITERAL_MAX_BYTES;
    assert_eq!(
        Canonical::canonicalize(&"x".repeat(input_limit + 1)),
        Err(Error::InputTooLarge)
    );
    assert_eq!(
        Canonical::canonicalize(&"x".repeat(input_limit))
            .unwrap()
            .as_str()
            .len(),
        input_limit
    );
    let deep = format!("{}x{}", "<a>".repeat(70), "</a>".repeat(70));
    assert_eq!(Canonical::canonicalize(&deep), Err(Error::TooDeep));
    assert_eq!(
        Canonical::canonicalize(&"<a/>".repeat(crate::RDF_XML_LITERAL_MAX_NODES + 1)),
        Err(Error::TooManyNodes)
    );
    let uri = format!("urn:long:{}", "a".repeat(1024));
    let expanded = format!("<r xmlns:p='{uri}'>{}</r>", "<p:a/>".repeat(1500));
    let value = Canonical::canonicalize(&expanded).unwrap();
    assert!(value.as_str().len() > input_limit);
    // Transport retains bounded source, not an expanded string that would fail
    // the original input cap when checked again.
    assert_eq!(
        serde_json::from_str::<Canonical>(&serde_json::to_string(&value).unwrap()).unwrap(),
        value
    );
    assert_eq!(
        postcard::from_bytes::<Canonical>(&postcard::to_allocvec(&value).unwrap()).unwrap(),
        value
    );
    let refused = format!("<r xmlns:p='{uri}'>{}</r>", "<p:a/>".repeat(10000));
    assert_eq!(
        Canonical::canonicalize(&refused),
        Err(Error::OutputTooLarge)
    );
}

/// Requirement XMLC14N-EXCLUSIVE-SCOPING: <https://www.w3.org/TR/2002/REC-xml-exc-c14n-20020718/#sec-Specification>
#[test]
fn canonical_namespace_cases_match_independently_checked_outputs() {
    // bounded: six fixed cases independently compared with libxml2 exclusive C14N.
    for (input, expected) in [
        (
            "<p:r xmlns='urn:default' xmlns:p='urn:p'><a/></p:r>",
            "<p:r xmlns:p=\"urn:p\"><a xmlns=\"urn:default\"></a></p:r>",
        ),
        (
            "<r xmlns='urn:a'><p:x xmlns:p='urn:p' xmlns=''><r/></p:x><r/></r>",
            "<r xmlns=\"urn:a\"><p:x xmlns:p=\"urn:p\"><r xmlns=\"\"></r></p:x><r></r></r>",
        ),
        (
            "<p:x xmlns:p='urn:a'><p:y xmlns:p='urn:b'/><p:z/></p:x>",
            "<p:x xmlns:p=\"urn:a\"><p:y xmlns:p=\"urn:b\"></p:y><p:z></p:z></p:x>",
        ),
        (
            "<r xmlns:q='urn:z' xmlns:p='urn:a' q:z='z' p:a='a' z='0'/>",
            "<r xmlns:p=\"urn:a\" xmlns:q=\"urn:z\" z=\"0\" p:a=\"a\" q:z=\"z\"></r>",
        ),
        (
            "<r xml:lang='EN' xmlns:xml='http://www.w3.org/XML/1998/namespace' a='&#xD;&#xA;&#x9;'>&#xD;<![CDATA[<>]]></r>",
            "<r a=\"&#xD;&#xA;&#x9;\" xml:lang=\"EN\">&#xD;&lt;&gt;</r>",
        ),
        (
            "<r xmlns:p='urn:a' xmlns:q='urn:a' q:x='v'><p:x/></r>",
            "<r xmlns:q=\"urn:a\" q:x=\"v\"><p:x xmlns:p=\"urn:a\"></p:x></r>",
        ),
    ] {
        assert_eq!(Canonical::canonicalize(input).unwrap().as_str(), expected);
    }
}

#[test]
fn inherited_namespaces_render_at_each_apex_after_local_rebindings() {
    let input = concat!(
        "start<![CDATA[<&]]>",
        r#"<plain Q:z="1" value="Q:T"/>"#,
        r#"<Q:child xmlns:Q="urn:rebound" xmlns:extra="urn:extra" value="Q:T"><nested xmlns=""/></Q:child>"#,
        r#"<Q:last/>"#,
        "<!--last--><?end clean?>",
    );
    let context = [
        ("unused", "urn:unused"),
        ("Q", "urn:outer"),
        ("", "urn:default"),
    ];
    let result =
        crate::canonicalize_xml10_fragment_with_namespace_context(input, &context).unwrap();
    assert_eq!(
        result,
        concat!(
            "start&lt;&amp;",
            r#"<plain xmlns="urn:default" xmlns:Q="urn:outer" xmlns:unused="urn:unused" value="Q:T" Q:z="1"></plain>"#,
            r#"<Q:child xmlns="urn:default" xmlns:Q="urn:rebound" xmlns:extra="urn:extra" xmlns:unused="urn:unused" value="Q:T"><nested xmlns=""></nested></Q:child>"#,
            r#"<Q:last xmlns="urn:default" xmlns:Q="urn:outer" xmlns:unused="urn:unused"></Q:last>"#,
            "<!--last--><?end clean?>",
        )
    );

    // Ordinary exclusive mode remains empty-list and requires self-contained input.
    assert!(Canonical::canonicalize(input).is_err());
    assert_eq!(
        Canonical::canonicalize(r#"<x xmlns:Q="urn:outer" value="Q:T"/>"#)
            .unwrap()
            .as_str(),
        r#"<x value="Q:T"></x>"#,
    );
}

#[test]
fn namespace_context_is_validated_and_counts_against_limits() {
    use crate::canonicalize_xml10_fragment_with_namespace_context as canonicalize;
    assert_eq!(
        canonicalize("<q:x/>", &[("Q", "urn:q")]),
        Err(Error::InvalidXml10)
    );
    for context in [
        &[("Q", "urn:q"), ("Q", "urn:other")][..],
        &[("bad:prefix", "urn:test")],
        &[("xml", "urn:test")],
        &[("p", "http://www.w3.org/XML/1998/namespace")],
        &[("xmlns", "urn:test")],
        &[("p", "")],
    ] {
        assert_eq!(canonicalize("<x/>", context), Err(Error::InvalidXml10));
    }
    assert_eq!(
        canonicalize("<x/>", &[("p", "relative")]),
        Err(Error::RelativeNamespace)
    );
    assert_eq!(
        canonicalize(r#"<x xmlns=""/>"#, &[("", "urn:inherited")]).unwrap(),
        "<x></x>"
    );
    assert_eq!(
        canonicalize(
            "<x xml:lang='en'/>",
            &[("xml", "http://www.w3.org/XML/1998/namespace")]
        )
        .unwrap(),
        "<x xml:lang=\"en\"></x>"
    );

    let byte_bound = super::RDF_XML_LITERAL_MAX_BYTES;
    let uri = format!("urn:{}", "x".repeat(byte_bound));
    assert_eq!(
        canonicalize("<x/>", &[("p", &uri)]),
        Err(Error::InputTooLarge)
    );
    let contexts = vec![("p", "urn:test"); super::RDF_XML_LITERAL_MAX_NODES + 1];
    assert_eq!(canonicalize("<x/>", &contexts), Err(Error::TooManyNodes));
}

#[test]
fn inherited_namespace_output_expansion_is_bounded() {
    let uri = format!("urn:{}", "a".repeat(65_536));
    let fragment = "<x/>".repeat(128);
    assert_eq!(
        crate::canonicalize_xml10_fragment_with_namespace_context(&fragment, &[("p", &uri)]),
        Err(Error::OutputTooLarge),
    );
}

/// Requirement XMLNS-NAME-CHECK: <https://www.w3.org/TR/2009/REC-xml-names-20091208/#Conformance>
#[test]
fn canonical_output_copies_iri_namespaces_that_the_value_space_refuses() {
    use crate::{RdfXmlLiteralError, canonicalize_xml10_fragment_with_namespace_context};
    // No normalization: neither escapes nor composed characters change.
    for name in [
        "http://example.org/größe#",
        "http://example.org/gro\u{308}%c3%9fe#",
        "urn:例",
    ] {
        let input = format!("<p:a xmlns:p='{name}' xmlns='{name}' p:b='1'/>");
        assert_eq!(
            Canonical::canonicalize(&input).unwrap().as_str(),
            format!("<p:a xmlns:p=\"{name}\" p:b=\"1\"></p:a>")
        );
        assert_eq!(
            canonicalize_xml10_fragment_with_namespace_context(
                "<p:a/><b/>",
                &[("p", name), ("", name)]
            )
            .unwrap(),
            format!(
                "<p:a xmlns=\"{name}\" xmlns:p=\"{name}\"></p:a><b xmlns=\"{name}\" xmlns:p=\"{name}\"></b>"
            )
        );
        assert_eq!(
            RdfXmlLiteralValue::parse_lexical(&input),
            Err(RdfXmlLiteralError::InvalidLexical)
        );
    }
    for name in ["http://example.org/größe name", "urn:größe<", "größe:x"] {
        let input = format!("<p:a xmlns:p='{}'/>", name.replace('<', "&lt;"));
        assert_eq!(Canonical::canonicalize(&input), Err(Error::InvalidXml10));
        assert_eq!(
            canonicalize_xml10_fragment_with_namespace_context("<p:a/>", &[("p", name)]),
            Err(Error::InvalidXml10)
        );
        assert_eq!(
            RdfXmlLiteralValue::parse_lexical(&input),
            Err(RdfXmlLiteralError::InvalidLexical)
        );
    }
    assert_eq!(
        Canonical::canonicalize("<p:a xmlns:p='größe'/>"),
        Err(Error::RelativeNamespace)
    );
}
