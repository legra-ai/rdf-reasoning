//! Raw ASCII grammar and Gregorian mapping, bounded by the caller's input cap.
use super::{Fields, XsdCalendarDatatype, XsdCalendarError};
use crate::ExactNumber;
use num_bigint::BigInt;

pub(super) struct Lexical;
impl Lexical {
    pub(super) fn parse(
        input: &str,
        datatype: XsdCalendarDatatype,
    ) -> Result<Fields, XsdCalendarError> {
        let (body, timezone) = Self::timezone(input)?;
        let (mut date, clock) = match datatype {
            XsdCalendarDatatype::Date => (Some(Self::date(body)?), None),
            XsdCalendarDatatype::Time => (None, Some(Self::time(body)?)),
            _ => {
                let (date, time) = body
                    .split_once('T')
                    .ok_or(XsdCalendarError::InvalidLexical)?;
                (Some(Self::date(date)?), Some(Self::time(time)?))
            }
        };
        if datatype == XsdCalendarDatatype::DateTimeStamp && timezone.is_none() {
            return Err(XsdCalendarError::InvalidLexical);
        }
        let time = if let Some((hour, minute, second)) = clock {
            if hour == 24 {
                if let Some((year, month, day)) = &mut date {
                    *day += 1;
                    if *day > Self::days(year, *month) {
                        *day = 1;
                        *month += 1;
                        if *month == 13 {
                            *month = 1;
                            *year += 1;
                        }
                    }
                }
                Some((0, minute, second))
            } else {
                Some((hour, minute, second))
            }
        } else {
            None
        };
        Ok(Fields {
            date,
            time,
            timezone,
        })
    }

    fn timezone(input: &str) -> Result<(&str, Option<i16>), XsdCalendarError> {
        if let Some(body) = input.strip_suffix('Z') {
            return Ok((body, Some(0)));
        }
        if input.len() >= 6 {
            let start = input.len() - 6;
            let suffix = &input.as_bytes()[start..];
            if matches!(suffix[0], b'+' | b'-') && suffix[3] == b':' {
                let hour = Self::pair(&suffix[1..3])?;
                let minute = Self::pair(&suffix[4..6])?;
                if suffix[3] != b':' || hour > 14 || minute > 59 || (hour == 14 && minute != 0) {
                    return Err(XsdCalendarError::InvalidLexical);
                }
                let offset = i16::from(hour) * 60 + i16::from(minute);
                // All six suffix bytes are ASCII, so start is a UTF-8 boundary.
                return Ok((
                    &input[..start],
                    Some(if suffix[0] == b'-' { -offset } else { offset }),
                ));
            }
        }
        Ok((input, None))
    }

    fn date(input: &str) -> Result<(BigInt, u8, u8), XsdCalendarError> {
        let digits = input.strip_prefix('-').unwrap_or(input);
        let year_len = digits.bytes().take_while(u8::is_ascii_digit).count();
        if year_len < 4 || (year_len > 4 && digits.starts_with('0')) {
            return Err(XsdCalendarError::InvalidLexical);
        }
        let tail = digits
            .as_bytes()
            .get(year_len..)
            .ok_or(XsdCalendarError::InvalidLexical)?;
        if tail.len() != 6 || tail[0] != b'-' || tail[3] != b'-' {
            return Err(XsdCalendarError::InvalidLexical);
        }
        let year_end = year_len + usize::from(input.starts_with('-'));
        let year = BigInt::parse_bytes(&input.as_bytes()[..year_end], 10)
            .ok_or(XsdCalendarError::InvalidLexical)?;
        let month = Self::pair(&tail[1..3])?;
        let day = Self::pair(&tail[4..6])?;
        if !(1..=12).contains(&month) || day == 0 || day > Self::days(&year, month) {
            return Err(XsdCalendarError::InvalidLexical);
        }
        Ok((year, month, day))
    }

    fn time(input: &str) -> Result<(u8, u8, ExactNumber), XsdCalendarError> {
        let bytes = input.as_bytes();
        if bytes.len() < 8 || bytes[2] != b':' || bytes[5] != b':' {
            return Err(XsdCalendarError::InvalidLexical);
        }
        let hour = Self::pair(&bytes[..2])?;
        let minute = Self::pair(&bytes[3..5])?;
        let second = Self::pair(&bytes[6..8])?;
        let fraction = if bytes.len() == 8 {
            &bytes[8..]
        } else {
            if bytes[8] != b'.' || bytes.len() == 9 || !bytes[9..].iter().all(u8::is_ascii_digit) {
                return Err(XsdCalendarError::InvalidLexical);
            }
            &bytes[9..]
        };
        if hour > 24
            || minute > 59
            || second > 59
            || (hour == 24
                && (minute != 0 || second != 0 || fraction.iter().any(|byte| *byte != b'0')))
        {
            return Err(XsdCalendarError::InvalidLexical);
        }
        // bounded: at most one capped lexical value's second digits.
        let mut coefficient = input[6..8].to_owned();
        coefficient
            .push_str(std::str::from_utf8(fraction).map_err(|_| XsdCalendarError::InvalidLexical)?);
        let second = ExactNumber::try_from_decimal(&coefficient, -(fraction.len() as i64))
            .map_err(|_| XsdCalendarError::RepresentationLimit)?;
        Ok((hour, minute, second))
    }

    fn pair(input: &[u8]) -> Result<u8, XsdCalendarError> {
        if input.len() != 2 || !input.iter().all(u8::is_ascii_digit) {
            return Err(XsdCalendarError::InvalidLexical);
        }
        Ok((input[0] - b'0') * 10 + input[1] - b'0')
    }

    pub(super) fn days(year: &BigInt, month: u8) -> u8 {
        match month {
            4 | 6 | 9 | 11 => 30,
            2 => {
                28 + u8::from(
                    year % 4 == BigInt::from(0)
                        && (year % 100 != BigInt::from(0) || year % 400 == BigInt::from(0)),
                )
            }
            _ => 31,
        }
    }
}
