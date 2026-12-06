//! Scanning helpers for FrogScript string and number literals.

use crate::error::{LexError, SourcePos};
use crate::token::Token;

/// Scan a quoted string literal starting at `i`, decoding escapes, and return the text with the next index and column.
pub(crate) fn scan_string(
    bytes: &[u8],
    mut i: usize,
    len: usize,
    mut col: usize,
    quote: u8,
    pos: SourcePos,
) -> Result<(String, usize, usize), LexError> {
    i += 1;
    col += 1;
    let mut out = String::new();
    while i < len && bytes[i] != quote {
        if bytes[i] == b'\n' {
            return Err(LexError::UnclosedString { pos });
        }
        if bytes[i] == b'\\' && i + 1 < len {
            i += 1;
            col += 1;
            match bytes[i] {
                b'n' => out.push('\n'),
                b't' => out.push('\t'),
                b'r' => out.push('\r'),
                b'\\' => out.push('\\'),
                b'"' => out.push('"'),
                b'\'' => out.push('\''),
                c => {
                    out.push('\\');
                    out.push(c as char);
                }
            }
        } else {
            out.push(bytes[i] as char);
        }
        i += 1;
        col += 1;
    }
    if i >= len {
        return Err(LexError::UnclosedString { pos });
    }
    i += 1;
    col += 1;
    Ok((out, i, col))
}

/// Scan an integer, float or duration literal (such as `30s`, `5m`, `2h`, `1d`) starting at `i`.
pub(crate) fn scan_number(
    bytes: &[u8],
    mut i: usize,
    len: usize,
    mut col: usize,
    pos: SourcePos,
) -> Result<(Token, usize, usize), LexError> {
    let start = i;
    let mut is_float = false;

    while i < len && (bytes[i] as char).is_ascii_digit() {
        i += 1;
        col += 1;
    }
    if i < len && bytes[i] == b'.' && i + 1 < len && (bytes[i + 1] as char).is_ascii_digit() {
        is_float = true;
        i += 1;
        col += 1;
        while i < len && (bytes[i] as char).is_ascii_digit() {
            i += 1;
            col += 1;
        }
    }

    if !is_float && i < len {
        let mult = match bytes[i] {
            b's' => Some(1),
            b'm' => Some(60),
            b'h' => Some(3600),
            b'd' => Some(86400),
            _ => None,
        };
        if let Some(m) = mult {
            let s = String::from_utf8_lossy(&bytes[start..i]);
            let n: i64 = s.parse().map_err(|_| LexError::InvalidNumber {
                text: s.into_owned(),
                pos,
            })?;
            return Ok((Token::DurationSecs(n * m), i + 1, col + 1));
        }
    }

    let raw = String::from_utf8_lossy(&bytes[start..i]);
    if is_float {
        let f: f64 = raw.parse().map_err(|_| LexError::InvalidNumber {
            text: raw.into_owned(),
            pos,
        })?;
        Ok((Token::Float(f), i, col))
    } else {
        let n: i64 = raw.parse().map_err(|_| LexError::InvalidNumber {
            text: raw.into_owned(),
            pos,
        })?;
        Ok((Token::Int(n), i, col))
    }
}
