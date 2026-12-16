//! Reading the numbers and dates of a query: familiarity, review counts, and dates or relative dates.

use crate::civil::{date_to_days, parse_date};
use crate::query::{DateUnit, DateVal, QueryError};
use crate::query_lex::{Tok, Token};

use super::value::{error, text_of};

/// A familiarity from 0 to 1, written as a decimal or a percent.
pub(super) fn number(t: &Token) -> Result<f64, QueryError> {
    let word = text_of(t)
        .filter(|_| matches!(t.tok, Tok::Word(_)))
        .unwrap_or_default();
    let (digits, scale) = word.strip_suffix('%').map_or((word, 1.0), |d| (d, 0.01));
    let n = digits.parse::<f64>().ok().filter(|n| n.is_finite());
    let n = n.ok_or_else(|| {
        error(
            t,
            format!(
                "familiarity needs a number between 0 and 1, or a percent, at column {}",
                t.col
            ),
        )
    })?;
    let n = n * scale;
    if (0.0..=1.0).contains(&n) {
        Ok(n)
    } else {
        Err(error(
            t,
            format!("familiarity is between 0 and 1 (column {})", t.col),
        ))
    }
}

/// A relative date such as `7d`, `-14d`, `2w`, `1m` or `1y`, if the word is one.
fn relative(word: &str) -> Option<DateVal> {
    let unit = match word.chars().last()?.to_ascii_lowercase() {
        'd' => DateUnit::Day,
        'w' => DateUnit::Week,
        'm' => DateUnit::Month,
        'y' => DateUnit::Year,
        _ => return None,
    };
    let count = word[..word.len() - 1]
        .parse::<i64>()
        .ok()
        .filter(|n| n.abs() <= 100_000)?;
    Some(DateVal::Relative(count, unit))
}

/// A date: `today`, a calendar date, or a relative date.
pub(super) fn date(t: &Token) -> Result<DateVal, QueryError> {
    let word = text_of(t)
        .filter(|_| matches!(t.tok, Tok::Word(_)))
        .unwrap_or_default();
    if word.eq_ignore_ascii_case("today") {
        return Ok(DateVal::Relative(0, DateUnit::Day));
    }
    if let Some(d) = parse_date(word) {
        return Ok(DateVal::Day(date_to_days(d)));
    }
    relative(word).ok_or_else(|| {
        error(
            t,
            format!(
                "`{word}` is not a date at column {}. Use 2026-11-18, today, 7d or -14d",
                t.col
            ),
        )
    })
}

/// A whole number of reviews (zero or more).
pub(super) fn whole(t: &Token) -> Result<i64, QueryError> {
    let word = text_of(t).unwrap_or_default();
    word.parse::<i64>().ok().filter(|n| *n >= 0).ok_or_else(|| {
        error(
            t,
            format!("reviews needs a whole number at column {}", t.col),
        )
    })
}
