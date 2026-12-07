use crate::{XsdStringDatatype as D, XsdStringError as E, XsdStringValue};
use std::hash::{DefaultHasher, Hash, Hasher};

fn assert_valid(datatype: D, lexical: &str) {
    let value = datatype.parse_lexical(lexical).unwrap();
    assert_eq!(value.lexical(), lexical);
    assert_eq!(value.value(), lexical);
    assert!(value.is_member_of(datatype));
}

fn assert_invalid(datatype: D, lexical: &str) {
    assert_eq!(
        datatype.parse_lexical(lexical),
        Err(E::InvalidLexical),
        "{datatype:?}: {lexical:?}"
    );
    if let Ok(value) = XsdStringValue::parse_lexical(lexical) {
        assert!(!value.is_member_of(datatype));
    }
}

/// Requirement RDF11-XSD-string: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-string: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#string>.
#[test]
fn string_maps_xml11_char_sequences_without_normalization() {
    for lexical in [
        "",
        " \t\r\n",
        "a\r\nb",
        "é",
        "e\u{301}",
        "\u{1}\u{85}\u{2028}\u{1fffe}",
        "\u{10ffff}",
    ] {
        assert_valid(D::String, lexical);
    }
    assert_ne!(
        D::String.parse_lexical("é").unwrap(),
        D::String.parse_lexical("e\u{301}").unwrap()
    );
    for lexical in ["\0", "a\u{fffe}", "\u{ffff}"] {
        assert_invalid(D::String, lexical);
    }
}

/// Requirement RDF11-XSD-normalizedString: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-normalizedString: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#normalizedString>.
#[test]
fn normalized_string_rejects_xml_newlines_and_tabs_instead_of_replacing() {
    for lexical in ["", " ", "  a  b ", "\u{85}\u{a0}\u{2028}\u{2029}", "\u{1}"] {
        assert_valid(D::NormalizedString, lexical);
    }
    for lexical in ["\t", "\n", "\r", "a\r\nb", " a\tb "] {
        assert_invalid(D::NormalizedString, lexical);
    }
}

/// Requirement RDF11-XSD-token: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-token: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#token>.
#[test]
fn token_rejects_edge_or_repeated_xml_spaces_without_collapsing() {
    for lexical in ["", "a", "a b", "\u{a0}a\u{a0}", "a\u{85}b", "\u{2028}"] {
        assert_valid(D::Token, lexical);
    }
    for lexical in [" ", " a", "a ", "a  b", "a\tb", "a\nb", "a\rb"] {
        assert_invalid(D::Token, lexical);
    }
}

/// Requirement RDF11-XSD-language: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-language: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#language>.
#[test]
fn language_uses_xsd_pattern_and_case_sensitive_string_values() {
    for lexical in [
        "en",
        "EN",
        "x",
        "abcdefgh",
        "en-12345678",
        "en-a-a",
        "en-123-abc",
        "newlang-Z9",
    ] {
        assert_valid(D::Language, lexical);
    }
    for lexical in [
        "",
        "123",
        "abcdefghi",
        "en-123456789",
        "-en",
        "en-",
        "en--US",
        " en",
        "en ",
        "é",
        "en_Us",
        "en-ä",
    ] {
        assert_invalid(D::Language, lexical);
    }
    assert_ne!(
        D::Language.parse_lexical("MN").unwrap(),
        D::Language.parse_lexical("mn").unwrap()
    );
}

/// Requirement RDF11-XSD-Name: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-Name: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#Name>.
#[test]
fn name_accepts_xml_names_including_multiple_colons() {
    for lexical in [
        "a",
        "_",
        ":",
        "::",
        "a:b:c",
        ":a:",
        "xml",
        "é",
        "a0-.\u{b7}",
    ] {
        assert_valid(D::Name, lexical);
    }
    for lexical in ["", "0a", "-a", ".a", " a", "a ", "a b", "\u{301}a"] {
        assert_invalid(D::Name, lexical);
    }
}

/// Requirement RDF11-XSD-NCName: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-NCName: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#NCName>.
#[test]
fn ncname_rejects_colons_and_accepts_noncolonized_xml_names() {
    for lexical in ["a", "_", "xml", "é", "a0-.\u{b7}", "a\u{301}"] {
        assert_valid(D::NcName, lexical);
    }
    for lexical in ["", ":", ":a", "a:", "a:b", "0a", "a b", "a\tb"] {
        assert_invalid(D::NcName, lexical);
    }
}

/// Requirement RDF11-XSD-NMTOKEN: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-NMTOKEN: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#NMTOKEN>.
#[test]
fn nmtoken_accepts_name_characters_at_any_nonempty_position() {
    for lexical in [
        "0",
        "-",
        ".",
        ":",
        "a:b:c",
        "\u{301}",
        "\u{b7}",
        "\u{203f}\u{2040}",
        "é",
    ] {
        assert_valid(D::NmToken, lexical);
    }
    for lexical in ["", " ", " a", "a b", "a\tb", "a/b", "a<b", "\u{2041}"] {
        assert_invalid(D::NmToken, lexical);
    }
}

/// Requirement RDF11-XSD-Name: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-Name: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#Name>.
/// Requirement RDF11-XSD-NCName: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-NCName: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#NCName>.
/// Requirement RDF11-XSD-NMTOKEN: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-NMTOKEN: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#NMTOKEN>.
#[test]
fn xml_name_unicode_range_boundaries_are_shared_and_exact() {
    for scalar in [
        0xc0, 0xd6, 0xd8, 0xf6, 0xf8, 0x2ff, 0x370, 0x37d, 0x37f, 0x1fff, 0x200c, 0x200d, 0x2070,
        0x218f, 0x2c00, 0x2fef, 0x3001, 0xd7ff, 0xf900, 0xfdcf, 0xfdf0, 0xfffd, 0x10000, 0xeffff,
    ] {
        let lexical = char::from_u32(scalar).unwrap().to_string();
        for datatype in [D::Name, D::NcName, D::NmToken] {
            assert_valid(datatype, &lexical);
        }
    }
    for scalar in [
        0xd7, 0xf7, 0x37e, 0x200b, 0x200e, 0x206f, 0x2190, 0x2bff, 0x2ff0, 0x3000, 0xe000, 0xf8ff,
        0xfdd0, 0xfdef, 0xf0000, 0x10ffff,
    ] {
        let lexical = char::from_u32(scalar).unwrap().to_string();
        for datatype in [D::Name, D::NcName, D::NmToken] {
            assert_invalid(datatype, &lexical);
        }
    }
    for scalar in [0xb7, 0x300, 0x36f, 0x203f, 0x2040] {
        let lexical = char::from_u32(scalar).unwrap().to_string();
        assert_invalid(D::Name, &lexical);
        assert_invalid(D::NcName, &lexical);
        assert_valid(D::NmToken, &lexical);
        assert_valid(D::Name, &format!("a{lexical}"));
    }
}

/// Requirement RDF11-XSD-string: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-string: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#string>.
/// Requirement RDF11-XSD-normalizedString: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-normalizedString: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#normalizedString>.
/// Requirement RDF11-XSD-token: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-token: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#token>.
/// Requirement RDF11-XSD-language: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-language: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#language>.
/// Requirement RDF11-XSD-Name: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-Name: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#Name>.
/// Requirement RDF11-XSD-NCName: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-NCName: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#NCName>.
/// Requirement RDF11-XSD-NMTOKEN: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-NMTOKEN: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// XSD lexical/value contract: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#NMTOKEN>.
#[test]
fn common_string_value_equality_and_hash_ignore_the_admitting_selector() {
    let expected = XsdStringValue::parse_lexical("abc").unwrap();
    let mut expected_hash = DefaultHasher::new();
    expected.hash(&mut expected_hash);
    for datatype in D::ALL {
        let value = datatype.parse_lexical("abc").unwrap();
        let mut hasher = DefaultHasher::new();
        value.hash(&mut hasher);
        assert_eq!(value, expected);
        assert_eq!(hasher.finish(), expected_hash.finish());
        assert_eq!(value.clone().value(), "abc");
        for lexical in ["\0", "\u{fffe}", "\u{ffff}"] {
            assert_invalid(datatype, lexical);
        }
    }
    assert_ne!(expected, XsdStringValue::parse_lexical("ABC").unwrap());
}
