//! Migration V41: the card and question conversion (STORY-0329). Each conversion is logged with its item, the formats
//! on each side and the run; a first-try outcome records the format its item had when it was rated.

/// Adds the conversion log and the item format of an outcome. Existing outcomes have no item format and are left out
/// of the format-fit report.
pub(crate) const V41: &str = "
CREATE TABLE format_conversion (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    folder       TEXT NOT NULL,
    item_uid     TEXT NOT NULL,
    from_format  TEXT NOT NULL CHECK (from_format IN ('card', 'question')),
    to_format    TEXT NOT NULL CHECK (to_format IN ('card', 'question')),
    run_uid      TEXT,
    converted_at_ms INTEGER NOT NULL
);
CREATE INDEX format_conversion_item ON format_conversion (item_uid, folder);
ALTER TABLE format_outcome ADD COLUMN item_format TEXT CHECK (item_format IN ('card', 'question'));
";
