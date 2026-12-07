//! Raw XSD binary lexical grammars; no schema whitespace preprocessing.
use super::XsdBinaryError as Error;

pub(super) struct Lexical;
impl Lexical {
    pub fn hex(lexical: &str) -> Result<Vec<u8>, Error> {
        let (pairs, remainder) = lexical.as_bytes().as_chunks::<2>();
        if !remainder.is_empty() {
            return Err(Error::InvalidLexical);
        }
        // bounded: the constructor caps input; each two hex bytes give one octet.
        let mut decoded = Vec::with_capacity(lexical.len() / 2);
        for pair in pairs {
            let high = Self::hex_digit(pair[0]).ok_or(Error::InvalidLexical)?;
            let low = Self::hex_digit(pair[1]).ok_or(Error::InvalidLexical)?;
            decoded.push((high << 4) | low);
        }
        Ok(decoded)
    }

    fn hex_digit(byte: u8) -> Option<u8> {
        match byte {
            b'0'..=b'9' => Some(byte - b'0'),
            b'A'..=b'F' => Some(byte - b'A' + 10),
            b'a'..=b'f' => Some(byte - b'a' + 10),
            _ => None,
        }
    }

    pub fn base64(lexical: &str) -> Result<Vec<u8>, Error> {
        let bytes = lexical.as_bytes();
        // bounded: capped original input; four encoded characters give at most three octets.
        let mut decoded = Vec::with_capacity(bytes.len() / 4 * 3);
        // bounded: exactly one four-character base64 quantum, never the full input.
        let mut quartet = [0_u8; 4];
        let mut filled = 0;
        let mut padded = false;
        for (index, &byte) in bytes.iter().enumerate() {
            if padded {
                return Err(Error::InvalidLexical);
            }
            if byte == b' ' {
                if index == 0 || index + 1 == bytes.len() || bytes[index - 1] == b' ' {
                    return Err(Error::InvalidLexical);
                }
                continue;
            }
            if byte != b'=' && Self::base64_digit(byte).is_none() {
                return Err(Error::InvalidLexical);
            }
            quartet[filled] = byte;
            filled += 1;
            if filled == 4 {
                padded = Self::append_quantum(quartet, &mut decoded)?;
                filled = 0;
            }
        }
        if filled != 0 {
            return Err(Error::InvalidLexical);
        }
        Ok(decoded)
    }

    fn append_quantum(quartet: [u8; 4], decoded: &mut Vec<u8>) -> Result<bool, Error> {
        let first = Self::base64_digit(quartet[0]).ok_or(Error::InvalidLexical)?;
        let second = Self::base64_digit(quartet[1]).ok_or(Error::InvalidLexical)?;
        let octet_one = (first << 2) | (second >> 4);
        if quartet[2] == b'=' && quartet[3] == b'=' {
            if second & 0x0f != 0 {
                return Err(Error::InvalidLexical);
            }
            decoded.push(octet_one);
            return Ok(true);
        }
        let third = Self::base64_digit(quartet[2]).ok_or(Error::InvalidLexical)?;
        let octet_two = ((second & 0x0f) << 4) | (third >> 2);
        if quartet[3] == b'=' {
            if third & 0x03 != 0 {
                return Err(Error::InvalidLexical);
            }
            decoded.extend_from_slice(&[octet_one, octet_two]);
            return Ok(true);
        }
        let fourth = Self::base64_digit(quartet[3]).ok_or(Error::InvalidLexical)?;
        let octet_three = ((third & 0x03) << 6) | fourth;
        decoded.extend_from_slice(&[octet_one, octet_two, octet_three]);
        Ok(false)
    }

    fn base64_digit(byte: u8) -> Option<u8> {
        match byte {
            b'A'..=b'Z' => Some(byte - b'A'),
            b'a'..=b'z' => Some(byte - b'a' + 26),
            b'0'..=b'9' => Some(byte - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
}
