//! XML 1.0 canonical output is separate from DOM value identity.
use crate::{
    Rdf11XmlCanonicalForm as Canonical, RdfXmlCanonicalError as Error, RdfXmlLiteralValue,
};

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

#[test]
fn canonical_output_sorts_attributes_expands_empty_tags_and_escapes_exactly() {
    let input = "<p:r xmlns:p='urn:r' xmlns:z='urn:unused' b='&#x9;&#xA;&#xD;&quot;&amp;&lt;>' a='v'><![CDATA[<&>\r]]>&#xD;</p:r>";
    assert_eq!(
        Canonical::canonicalize(input).unwrap().as_str(),
        "<p:r xmlns:p=\"urn:r\" a=\"v\" b=\"&#x9;&#xA;&#xD;&quot;&amp;&lt;>\">&lt;&amp;&gt;\n&#xD;</p:r>"
    );
}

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
