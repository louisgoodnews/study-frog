//! Migration V39: the opt-in format comparison (STORY-0260). A deck's switch is mirrored in `stack_config`; the
//! assignment (with its seed) and the first-try outcomes are authoritative history with no foreign keys, as in V1.

/// Adds the switch column and the two history tables. `NULL` and `0` both mean off.
pub(crate) const V39: &str = "
ALTER TABLE stack_config ADD COLUMN format_comparison INTEGER CHECK (format_comparison IS NULL OR format_comparison IN (0, 1));
CREATE TABLE format_assignment (
    folder           TEXT NOT NULL,
    item_uid         TEXT NOT NULL,
    seed             TEXT NOT NULL,
    format           TEXT NOT NULL CHECK (format IN ('flip', 'type', 'cloze', 'match')),
    assigned_at_ms   INTEGER NOT NULL,
    PRIMARY KEY (folder, item_uid)
) WITHOUT ROWID;
CREATE TABLE format_outcome (
    id               INTEGER PRIMARY KEY AUTOINCREMENT,
    folder           TEXT NOT NULL,
    item_uid         TEXT NOT NULL,
    format           TEXT NOT NULL CHECK (format IN ('flip', 'type', 'cloze', 'match')),
    first_try_correct INTEGER NOT NULL CHECK (first_try_correct IN (0, 1)),
    recorded_at_ms   INTEGER NOT NULL
);
CREATE INDEX format_outcome_folder ON format_outcome (folder);
";
