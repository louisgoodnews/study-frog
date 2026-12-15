//! The table list and the table reader shared by the migration tests.

use rusqlite::Connection;

pub(super) const TABLES: [&str; 23] = [
    "file",
    "item",
    "link",
    "tag",
    "review",
    "mem_state",
    "sm2_state",
    "run",
    "run_queue",
    "run_event",
    "run_filter_kind",
    "run_filter_stack",
    "run_filter_tag",
    "stack_identity",
    "stack_config",
    "session",
    "session_cancelled",
    "board_column",
    "board_card",
    "achievement_unlock",
    "answer_score",
    "pdf_doc",
    "pdf_page",
];

pub(super) fn tables(conn: &Connection) -> Vec<String> {
    let mut stmt = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
        .unwrap();
    stmt.query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}
