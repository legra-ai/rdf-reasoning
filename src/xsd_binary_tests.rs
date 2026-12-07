use crate::{XsdBase64BinaryValue as Base64, XsdBinaryError as E, XsdHexBinaryValue as Hex};
use std::hash::{DefaultHasher, Hash, Hasher};

fn hash(value: &impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

/// Requirement RDF11-XSD-hexBinary: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-hexBinary: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Exact XSD mapping: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#hexBinary>.
#[test]
fn hex_binary_maps_ascii_pairs_and_preserves_case_independent_value_identity() {
    for (lexical, expected) in [
        ("", &b""[..]),
        ("0FB7", &[0x0f, 0xb7]),
        ("00ffAB", &[0, 255, 171]),
        ("666F6F626172", &b"foobar"[..]),
    ] {
        let value = Hex::parse_lexical(lexical).unwrap();
        assert_eq!(value.value(), expected);
        assert_eq!(value.lexical(), lexical);
        assert_eq!(value.clone().lexical(), lexical);
    }
    let upper = Hex::parse_lexical("0FB7").unwrap();
    let lower = Hex::parse_lexical("0fb7").unwrap();
    assert_eq!(upper, lower);
    assert_eq!(hash(&upper), hash(&lower));
    assert_ne!(upper.lexical(), lower.lexical());
    assert_ne!(upper, Hex::parse_lexical("0FB8").unwrap());
}

/// Requirement RDF11-XSD-hexBinary: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-hexBinary: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Exact XSD mapping: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#hexBinary>.
#[test]
fn hex_binary_rejects_odd_digits_non_ascii_and_every_raw_space() {
    for lexical in [
        "0", "ABC", "0x00", "gg", "ＡＡ", "٠٠", "é", " 00", "00 ", "00 00", "0 0", "00\t", "00\n",
        "\r00", "\u{a0}00", "00\0",
    ] {
        assert_eq!(
            Hex::parse_lexical(lexical),
            Err(E::InvalidLexical),
            "{lexical:?}"
        );
    }
}

/// Requirement RDF11-XSD-base64Binary: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-base64Binary: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Exact XSD mapping: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#base64Binary>.
#[test]
fn base64_binary_decodes_reference_vectors_without_a_line_length_limit() {
    for (lexical, expected) in [
        ("", &b""[..]),
        ("Zg==", &b"f"[..]),
        ("Zm8=", &b"fo"[..]),
        ("Zm9v", &b"foo"[..]),
        ("Zm9vYg==", &b"foob"[..]),
        ("Zm9vYmE=", &b"fooba"[..]),
        ("Zm9vYmFy", &b"foobar"[..]),
        ("+/8=", &[251, 255]),
        ("/w==", &[255]),
        ("AA==", &[0]),
    ] {
        let value = Base64::parse_lexical(lexical).unwrap();
        assert_eq!(value.value(), expected);
        assert_eq!(value.lexical(), lexical);
    }
    let lexical = "Zm9v".repeat(40);
    assert_eq!(
        Base64::parse_lexical(&lexical).unwrap().value(),
        b"foo".repeat(40)
    );
}

/// Requirement RDF11-XSD-base64Binary: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-base64Binary: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Exact XSD mapping: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#base64Binary>.
#[test]
fn base64_binary_accepts_only_grammar_permitted_single_internal_spaces() {
    // bounded: at most 128 spacing variants for each independent short vector.
    for canonical in ["Zg==", "Zm8=", "Zm9v", "Zm9vYg=="] {
        let expected = Base64::parse_lexical(canonical).unwrap();
        for mask in 0..(1_usize << (canonical.len() - 1)) {
            let mut lexical = String::new();
            for (index, c) in canonical.chars().enumerate() {
                lexical.push(c);
                if index + 1 < canonical.len() && mask & (1 << index) != 0 {
                    lexical.push(' ');
                }
            }
            let value = Base64::parse_lexical(&lexical).unwrap();
            assert_eq!(value, expected, "{lexical:?}");
            assert_eq!(hash(&value), hash(&expected));
            assert_eq!(value.lexical(), lexical);
        }
    }
    for lexical in [
        " ",
        " Zg==",
        "Zg== ",
        "Z  g==",
        "Zg=  =",
        "Zg\t==",
        "Zg\n==",
        "Zg\r==",
        "Zg\u{a0}==",
        "Zg\u{85}==",
        "Zg\u{2028}==",
    ] {
        assert_eq!(
            Base64::parse_lexical(lexical),
            Err(E::InvalidLexical),
            "{lexical:?}"
        );
    }
}

/// Requirement RDF11-XSD-base64Binary: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-base64Binary: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Exact XSD mapping: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#base64Binary>.
#[test]
fn base64_binary_rejects_missing_misplaced_or_nonterminal_padding_and_aliases() {
    for lexical in [
        "A",
        "AA",
        "AAA",
        "Zg",
        "Zg=",
        "Zg===",
        "=AAA",
        "A=AA",
        "AA=A",
        "A===",
        "====",
        "Zg==AA==",
        "Zg== AA==",
        "Zm9v=",
        "-w==",
        "_w==",
        "Zg==!",
        "Zg==\0",
        "Ｚg==",
        "Zh==",
        "Zm9=",
    ] {
        assert_eq!(
            Base64::parse_lexical(lexical),
            Err(E::InvalidLexical),
            "{lexical:?}"
        );
    }
}

/// Requirement RDF11-XSD-base64Binary: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-base64Binary: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Exact XSD mapping: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#base64Binary>.
#[test]
fn base64_binary_padding_bit_constraints_match_b04_and_b16_productions() {
    for c in b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/" {
        let one = format!("A{}==", char::from(*c));
        let two = format!("AA{}=", char::from(*c));
        assert_eq!(
            Base64::parse_lexical(&one).is_ok(),
            b"AQgw".contains(c),
            "{one}"
        );
        assert_eq!(
            Base64::parse_lexical(&two).is_ok(),
            b"AEIMQUYcgkosw048".contains(c),
            "{two}"
        );
    }
}

/// Requirement RDF11-XSD-hexBinary: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-hexBinary: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Exact XSD mapping: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#hexBinary>.
/// Requirement RDF11-XSD-base64Binary: <https://www.w3.org/TR/2014/REC-rdf11-concepts-20140225/#xsd-datatypes>
/// Requirement RDF12-XSD-base64Binary: <https://www.w3.org/TR/2026/CRD-rdf12-concepts-20261116/#xsd-datatypes>
/// Exact XSD mapping: <https://www.w3.org/TR/2012/REC-xmlschema11-2-20120405/#base64Binary>.
#[test]
fn binary_reference_fixtures_decode_all_256_octets() {
    // Independent literals generated with Python's standard binascii/base64 codecs.
    const HEX: &str = concat!(
        "000102030405060708090A0B0C0D0E0F101112131415161718191A1B1C1D1E1F",
        "202122232425262728292A2B2C2D2E2F303132333435363738393A3B3C3D3E3F",
        "404142434445464748494A4B4C4D4E4F505152535455565758595A5B5C5D5E5F",
        "606162636465666768696A6B6C6D6E6F707172737475767778797A7B7C7D7E7F",
        "808182838485868788898A8B8C8D8E8F909192939495969798999A9B9C9D9E9F",
        "A0A1A2A3A4A5A6A7A8A9AAABACADAEAFB0B1B2B3B4B5B6B7B8B9BABBBCBDBEBF",
        "C0C1C2C3C4C5C6C7C8C9CACBCCCDCECFD0D1D2D3D4D5D6D7D8D9DADBDCDDDEDF",
        "E0E1E2E3E4E5E6E7E8E9EAEBECEDEEEFF0F1F2F3F4F5F6F7F8F9FAFBFCFDFEFF",
    );
    const BASE64: &str = concat!(
        "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8gISIjJCUmJygpKissLS4v",
        "MDEyMzQ1Njc4OTo7PD0+P0BBQkNERUZHSElKS0xNTk9QUVJTVFVWV1hZWltcXV5f",
        "YGFiY2RlZmdoaWprbG1ub3BxcnN0dXZ3eHl6e3x9fn+AgYKDhIWGh4iJiouMjY6P",
        "kJGSk5SVlpeYmZqbnJ2en6ChoqOkpaanqKmqq6ytrq+wsbKztLW2t7i5uru8vb6/",
        "wMHCw8TFxsfIycrLzM3Oz9DR0tPU1dbX2Nna29zd3t/g4eLj5OXm5+jp6uvs7e7v",
        "8PHy8/T19vf4+fr7/P3+/w==",
    );
    let expected: [u8; 256] = std::array::from_fn(|index| u8::try_from(index).unwrap());
    assert_eq!(Hex::parse_lexical(HEX).unwrap().value(), expected);
    assert_eq!(Base64::parse_lexical(BASE64).unwrap().value(), expected);
}
