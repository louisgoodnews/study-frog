//! Migration V36: timestamped bio recording (`bio_event` table) (`EPIC-078`).

/// SQL migration creating `bio_event` and its time index.
pub const V36: &str = "
CREATE TABLE bio_event (
    uid    TEXT PRIMARY KEY,
    kind   TEXT NOT NULL CHECK (kind IN ('eat', 'drink', 'sleep')),
    at_ms  INTEGER NOT NULL,
    end_ms INTEGER,
    label  TEXT,
    amount TEXT,
    note   TEXT
) WITHOUT ROWID;
CREATE INDEX idx_bio_event_at ON bio_event(at_ms);
CREATE INDEX idx_bio_event_kind_at ON bio_event(kind, at_ms);
";
