//! XML lexical checks independent of the tokenizer's character policy.
use super::RdfXmlLiteralError as Error;

pub(crate) struct Lexical;
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum XmlVersion {
    Xml10,
    Xml11,
}
impl Lexical {
    pub fn normalize_lines(text: &str, version: XmlVersion) -> String {
        let mut result = String::with_capacity(text.len());
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '\r' => {
                    if chars.peek() == Some(&'\n')
                        || (version == XmlVersion::Xml11 && chars.peek() == Some(&'\u{85}'))
                    {
                        chars.next();
                    }
                    result.push('\n');
                }
                '\u{85}' | '\u{2028}' if version == XmlVersion::Xml11 => result.push('\n'),
                _ => result.push(c),
            }
        }
        result
    }
    pub fn char_allowed(c: char, version: XmlVersion) -> bool {
        match version {
            XmlVersion::Xml10 => {
                matches!(u32::from(c), 9 | 10 | 13 | 0x20..=0xd7ff | 0xe000..=0xfffd | 0x10000..=0x10ffff)
            }
            XmlVersion::Xml11 => xsd_datatypes::Xml11Characters::contains(c),
        }
    }
    pub fn literal_allowed(c: char, version: XmlVersion) -> bool {
        Self::char_allowed(c, version)
            && (version == XmlVersion::Xml10
                || !matches!(u32::from(c), 1..=8 | 0xb..=0xc | 0xe..=0x1f | 0x7f..=0x84 | 0x86..=0x9f))
    }
    pub fn validate_literals(text: &str, version: XmlVersion) -> Result<(), Error> {
        if !text.chars().all(|c| Self::literal_allowed(c, version)) {
            return Err(Error::InvalidLexical);
        }
        Ok(())
    }
    pub fn space(c: char) -> bool {
        matches!(c, ' ' | '\t' | '\n' | '\r')
    }
    pub fn attribute_syntax(mut raw: &str) -> Result<(), Error> {
        while !raw.is_empty() {
            if !raw.chars().next().is_some_and(Self::space) {
                return Err(Error::InvalidLexical);
            }
            raw = raw.trim_start_matches(Self::space);
            if raw.is_empty() {
                break;
            }
            let name_end = raw
                .find(|c| c == '=' || Self::space(c))
                .ok_or(Error::InvalidLexical)?;
            Self::qname(&raw[..name_end])?;
            raw = raw[name_end..].trim_start_matches(Self::space);
            raw = raw
                .strip_prefix('=')
                .ok_or(Error::InvalidLexical)?
                .trim_start_matches(Self::space);
            let quote = raw.chars().next().ok_or(Error::InvalidLexical)?;
            if !matches!(quote, '\'' | '"') {
                return Err(Error::InvalidLexical);
            }
            raw = &raw[1..];
            let end = raw.find(quote).ok_or(Error::InvalidLexical)?;
            raw = &raw[end + 1..];
        }
        Ok(())
    }
    pub fn decode(text: &str, attribute: bool, version: XmlVersion) -> Result<String, Error> {
        let mut output = String::with_capacity(text.len());
        let mut remaining = text;
        while !remaining.is_empty() {
            if let Some(reference) = remaining.strip_prefix('&') {
                let (reference, rest) = reference.split_once(';').ok_or(Error::InvalidLexical)?;
                output.push(Self::reference(reference, version)?);
                remaining = rest;
            } else {
                let c = remaining.chars().next().expect("nonempty UTF-8 input");
                if !Self::literal_allowed(c, version) || (attribute && c == '<') {
                    return Err(Error::InvalidLexical);
                }
                output.push(if attribute && Self::space(c) { ' ' } else { c });
                remaining = &remaining[c.len_utf8()..];
            }
        }
        Ok(output)
    }
    pub fn reference(reference: &str, version: XmlVersion) -> Result<char, Error> {
        match reference {
            "amp" => return Ok('&'),
            "lt" => return Ok('<'),
            "gt" => return Ok('>'),
            "apos" => return Ok('\''),
            "quot" => return Ok('"'),
            _ => {}
        }
        let (digits, radix) = if let Some(hex) = reference.strip_prefix("#x") {
            (hex, 16)
        } else if let Some(decimal) = reference.strip_prefix('#') {
            (decimal, 10)
        } else {
            return Err(Error::InvalidLexical);
        };
        if digits.is_empty()
            || !digits.bytes().all(|b| {
                if radix == 16 {
                    b.is_ascii_hexdigit()
                } else {
                    b.is_ascii_digit()
                }
            })
        {
            return Err(Error::InvalidLexical);
        }
        let code = u32::from_str_radix(digits, radix).map_err(|_| Error::InvalidLexical)?;
        let c = char::from_u32(code).ok_or(Error::InvalidLexical)?;
        if !Self::char_allowed(c, version) {
            return Err(Error::InvalidLexical);
        }
        Ok(c)
    }
    pub(crate) fn name_start(c: char) -> bool {
        xsd_datatypes::Xml11Name::name_start(c)
    }
    pub(crate) fn name_char(c: char) -> bool {
        xsd_datatypes::Xml11Name::name_char(c)
    }
    pub(crate) fn ncname(text: &str) -> bool {
        xsd_datatypes::Xml11Name::ncname(text)
    }
    pub fn qname(text: &str) -> Result<(Option<&str>, &str), Error> {
        if let Some((prefix, local)) = text.split_once(':') {
            if Self::ncname(prefix) && Self::ncname(local) {
                return Ok((Some(prefix), local));
            }
        } else if Self::ncname(text) {
            return Ok((None, text));
        }
        Err(Error::InvalidLexical)
    }
    pub fn pi(text: &str, version: XmlVersion) -> Result<(String, String), Error> {
        let split = text.find(Self::space).unwrap_or(text.len());
        let target = &text[..split];
        let mut chars = target.chars();
        if target.eq_ignore_ascii_case("xml")
            || !chars
                .next()
                .is_some_and(|c| c == ':' || Self::name_start(c))
            || !chars.all(|c| c == ':' || Self::name_char(c))
        {
            return Err(Error::InvalidLexical);
        }
        let data = text[split..].trim_start_matches(Self::space);
        Self::validate_literals(data, version)?;
        Ok((target.to_owned(), data.to_owned()))
    }
}
