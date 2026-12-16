//! Reading a value for a field: the word choices, and the shared helpers the other readers use.

use crate::event::difficulty_from_name;
use crate::plan::item_kind_from_name;
use crate::priority::priority_from_name;
use crate::query::{Field, QueryError, Val};
use crate::query_lex::{Tok, Token};
use crate::status::status_from_name;

use super::number_date::{date, number, whole};

/// The kinds of item a query can compare with.
const KINDS: [&str; 3] = ["note", "card", "question"];
/// The statuses a query can compare with.
const STATUSES: [&str; 5] = ["new", "learning", "reviewing", "done", "paused"];
/// The priorities a query can compare with.
const PRIORITIES: [&str; 5] = ["lowest", "low", "medium", "high", "highest"];
/// The difficulties a query can compare with.
const DIFFICULTIES: [&str; 3] = ["easy", "medium", "difficult"];

/// A query error at the column of a token.
pub(super) fn error(t: &Token, message: String) -> QueryError {
    QueryError {
        column: t.col,
        message,
    }
}

/// The text of a word or string token; `None` for a symbol.
pub(super) fn text_of(t: &Token) -> Option<&str> {
    match &t.tok {
        Tok::Word(w) | Tok::Str(w) => Some(w),
        Tok::Sym(_) => None,
    }
}

/// "status" -> "statuses", "type" -> "types".
fn plural(what: &str) -> String {
    if what.ends_with('s') {
        format!("{what}es")
    } else {
        format!("{what}s")
    }
}

/// A word from a fixed list: the value it names, or an error that lists the choices.
fn choice<T>(t: &Token, what: &str, names: &[&str], found: Option<T>) -> Result<T, QueryError> {
    let word = text_of(t).unwrap_or_default();
    found.ok_or_else(|| {
        error(
            t,
            format!(
                "Unknown {what} `{word}` at column {}. The {} are {}",
                t.col,
                plural(what),
                names.join(", ")
            ),
        )
    })
}

/// Read a value for a field from a word or string token.
pub fn value_of(field: Field, t: &Token) -> Result<Val, QueryError> {
    let Some(text) = text_of(t) else {
        return Err(error(t, format!("Expected a value at column {}", t.col)));
    };
    let lower = text.to_lowercase();
    match field {
        Field::Type => choice(t, "type", &KINDS, item_kind_from_name(&lower)).map(Val::Kind),
        Field::Status => choice(t, "status", &STATUSES, status_from_name(&lower)).map(Val::Status),
        Field::Priority => {
            choice(t, "priority", &PRIORITIES, priority_from_name(&lower)).map(Val::Priority)
        }
        Field::Difficulty => choice(t, "difficulty", &DIFFICULTIES, difficulty_from_name(&lower))
            .map(Val::Difficulty),
        Field::Familiarity => number(t).map(Val::Num),
        Field::Reviews => whole(t).map(Val::Int),
        Field::Due | Field::Created | Field::Updated => date(t).map(Val::Date),
        _ => Ok(Val::Text(text.to_owned())),
    }
}
