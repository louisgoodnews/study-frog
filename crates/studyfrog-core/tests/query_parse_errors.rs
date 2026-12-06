#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The message for each query mistake: what it says and the column it points at.

use studyfrog_core::query::QueryError;
use studyfrog_core::query_parse::parse_query;

fn err(q: &str) -> QueryError {
    parse_query(q).expect_err(q)
}

#[test]
fn every_mistake_of_the_specification_gives_its_message_at_its_column() {
    let cases = [
        ("type =", 7, "Expected a value after `=` at column 7"),
        (
            "status = nope",
            10,
            "Unknown status `nope` at column 10. The statuses are new, learning, reviewing, done, paused",
        ),
        (
            "due < 7d AND",
            13,
            "Expected a condition after AND at column 13",
        ),
        ("(type = card", 1, "Missing `)` for the `(` at column 1"),
        (
            "text ~ \"open",
            8,
            "The string that starts at column 8 is not closed",
        ),
        (
            "familiarity > 1.5",
            15,
            "familiarity is between 0 and 1 (column 15)",
        ),
        (
            "type > card",
            6,
            "`>` does not apply to `type`; use `=`, `!=` or `IN` (column 6)",
        ),
        (
            "priority IS EMPTY",
            10,
            "`priority` is never empty (column 10)",
        ),
        (
            "type = card status",
            13,
            "Unexpected `status` at column 13. Expected AND, OR or ORDER BY",
        ),
        (
            "type = card)",
            12,
            "Unexpected `)` at column 12: there is no `(` to close",
        ),
        ("$ = 1", 1, "Unexpected character `$` at column 1"),
        ("type IN card", 9, "Expected `(` after IN at column 9"),
        ("type IN ()", 10, "Expected a value at column 10"),
        (
            "ORDER BY text",
            10,
            "A result cannot be sorted by `text` (column 10)",
        ),
        (
            "ORDER BY title, due, type, status",
            28,
            "ORDER BY takes at most 3 keys (column 28)",
        ),
        (
            "due = 2026-13-45",
            7,
            "`2026-13-45` is not a date at column 7. Use 2026-11-18, today, 7d or -14d",
        ),
        (
            "reviews = -1",
            11,
            "reviews needs a whole number at column 11",
        ),
    ];
    for (q, column, message) in cases {
        assert_eq!(
            err(q),
            QueryError {
                column,
                message: message.into()
            },
            "{q:?}"
        );
    }
}
