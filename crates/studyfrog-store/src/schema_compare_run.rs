//! Migration V40: the comparison in the run engine (STORY-0260). Each run logs the format every compared item was
//! presented in; outcomes gain their kind (first try or delayed recall), their run, the time to the first response
//! and, for a first try, the due date the scheduler set after it.

/// Adds the run's format table and the outcome columns. Existing outcome rows are first tries.
pub(crate) const V40: &str = "
CREATE TABLE format_run (
    run_uid    TEXT NOT NULL,
    item_uid   TEXT NOT NULL,
    folder     TEXT NOT NULL,
    stack_uid  TEXT NOT NULL,
    format     TEXT NOT NULL CHECK (format IN ('flip', 'type', 'cloze', 'match')),
    seed       TEXT NOT NULL,
    PRIMARY KEY (run_uid, item_uid)
) WITHOUT ROWID;
ALTER TABLE format_outcome ADD COLUMN kind TEXT NOT NULL DEFAULT 'first_try' CHECK (kind IN ('first_try', 'delayed'));
ALTER TABLE format_outcome ADD COLUMN run_uid TEXT;
ALTER TABLE format_outcome ADD COLUMN latency_ms INTEGER;
ALTER TABLE format_outcome ADD COLUMN due_ms INTEGER;
CREATE INDEX format_outcome_item ON format_outcome (item_uid, folder, kind);
";
