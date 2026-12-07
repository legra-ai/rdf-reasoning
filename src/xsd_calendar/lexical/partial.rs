//! Partial date properties are validated without filling missing fields.
use super::{DateFields, Lexical, XsdCalendarDatatype, XsdCalendarError};
use num_bigint::BigInt;

impl Lexical {
    pub(super) fn partial(
        input: &str,
        datatype: XsdCalendarDatatype,
    ) -> Result<DateFields, XsdCalendarError> {
        let mut date = DateFields {
            year: None,
            month: None,
            day: None,
        };
        match datatype {
            XsdCalendarDatatype::GYear => date.year = Some(Self::year(input)?),
            XsdCalendarDatatype::GYearMonth => {
                let split = input
                    .len()
                    .checked_sub(3)
                    .ok_or(XsdCalendarError::InvalidLexical)?;
                let bytes = input.as_bytes();
                if bytes[split] != b'-' {
                    return Err(XsdCalendarError::InvalidLexical);
                }
                date.month = Some(Self::pair(&bytes[split + 1..])?);
                // The suffix and year grammar are ASCII; reject non-ASCII before slicing.
                if !input.is_ascii() {
                    return Err(XsdCalendarError::InvalidLexical);
                }
                date.year = Some(Self::year(&input[..split])?);
            }
            XsdCalendarDatatype::GMonth => {
                let bytes = Self::partial_prefix(input, b"--", 4)?;
                date.month = Some(Self::pair(&bytes[2..])?);
            }
            XsdCalendarDatatype::GDay => {
                let bytes = Self::partial_prefix(input, b"---", 5)?;
                date.day = Some(Self::pair(&bytes[3..])?);
            }
            XsdCalendarDatatype::GMonthDay => {
                let bytes = Self::partial_prefix(input, b"--", 7)?;
                if bytes[4] != b'-' {
                    return Err(XsdCalendarError::InvalidLexical);
                }
                date.month = Some(Self::pair(&bytes[2..4])?);
                date.day = Some(Self::pair(&bytes[5..])?);
            }
            _ => return Err(XsdCalendarError::InvalidLexical),
        }
        if date.month.is_some_and(|month| !(1..=12).contains(&month))
            || date.day.is_some_and(|day| !(1..=31).contains(&day))
        {
            return Err(XsdCalendarError::InvalidLexical);
        }
        if let (Some(month), Some(day)) = (date.month, date.day) {
            // Primitive gMonthDay explicitly admits February29 with absent year.
            let maximum = match month {
                2 => 29,
                4 | 6 | 9 | 11 => 30,
                _ => 31,
            };
            if day > maximum {
                return Err(XsdCalendarError::InvalidLexical);
            }
        }
        Ok(date)
    }

    fn partial_prefix<'a>(
        input: &'a str,
        prefix: &[u8],
        length: usize,
    ) -> Result<&'a [u8], XsdCalendarError> {
        let bytes = input.as_bytes();
        if bytes.len() != length || !bytes.starts_with(prefix) {
            return Err(XsdCalendarError::InvalidLexical);
        }
        Ok(bytes)
    }

    fn year(input: &str) -> Result<BigInt, XsdCalendarError> {
        let digits = input.strip_prefix('-').unwrap_or(input);
        if digits.len() < 4
            || (digits.len() > 4 && digits.starts_with('0'))
            || !digits.bytes().all(|byte| byte.is_ascii_digit())
        {
            return Err(XsdCalendarError::InvalidLexical);
        }
        BigInt::parse_bytes(input.as_bytes(), 10).ok_or(XsdCalendarError::InvalidLexical)
    }

    pub(super) fn next_date(date: &mut DateFields) {
        let year = date.year.as_mut().expect("complete dateTime year");
        let month = date.month.as_mut().expect("complete dateTime month");
        let day = date.day.as_mut().expect("complete dateTime day");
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
}
