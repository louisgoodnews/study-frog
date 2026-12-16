//! Schema versions 10 to 14, kept apart from the others so that each file stays under 150 lines.

/// How typed answers compared with the reference (history, no foreign keys). `engine` names the
/// runtime that compared them, because scores of different runtimes are not interchangeable.
/// Shuffling is a switch of its own: it can go with any order. Runs stored with the old order
/// `shuffled` become sequential runs with the switch on.
/// Calendar entries get a kind and reminders; `reminder_fired` remembers which reminder was shown
/// for which occurrence so it shows once.
/// PDF files anywhere in the vault and the text of each page (derived index: the files stay
/// authoritative). `hash` decides whether the text is extracted again.
pub(crate) const V11: &str = "
CREATE TABLE pdf_doc (
    path     TEXT PRIMARY KEY,
    size     INTEGER NOT NULL,
    mtime_ns INTEGER NOT NULL,
    hash     INTEGER NOT NULL,
    pages    INTEGER NOT NULL,
    title    TEXT NOT NULL,
    error    TEXT,
    marks_size  INTEGER NOT NULL DEFAULT -1,
    marks_mtime INTEGER NOT NULL DEFAULT 0
) WITHOUT ROWID;
ALTER TABLE item ADD COLUMN source TEXT;
CREATE TABLE pdf_mark (
    path TEXT NOT NULL REFERENCES pdf_doc(path) ON DELETE CASCADE,
    id   INTEGER NOT NULL,
    page INTEGER NOT NULL,
    text TEXT NOT NULL,
    note TEXT NOT NULL,
    PRIMARY KEY (path, id)
) WITHOUT ROWID;
CREATE TABLE pdf_page (
    path       TEXT NOT NULL REFERENCES pdf_doc(path) ON DELETE CASCADE,
    page       INTEGER NOT NULL,
    text       TEXT NOT NULL,
    image_only INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (path, page)
) WITHOUT ROWID;
";

/// Each item's own priority and difficulty word from its front matter (`NULL`: inherit from the stack).
/// A stack's subjects, as the comma-separated list in its front matter (`NULL`: none).
pub(crate) const V10: &str = "
ALTER TABLE item ADD COLUMN subjects TEXT;
";

/// Each item's own status word from its front matter (`NULL`: derived from its history).
pub(crate) const V12: &str = "
ALTER TABLE item ADD COLUMN status TEXT CHECK (status IS NULL OR status IN ('new', 'learning', 'reviewing', 'done', 'paused'));
";

/// How long the item page was open and active, per visit.
pub(crate) const V13: &str = "
CREATE TABLE item_view (
    id        INTEGER PRIMARY KEY,
    item_uid  TEXT NOT NULL,
    kind      TEXT NOT NULL CHECK (kind IN ('view', 'edit')),
    at_ms     INTEGER NOT NULL,
    active_ms INTEGER NOT NULL CHECK (active_ms >= 0)
);
CREATE INDEX item_view_item ON item_view(item_uid, at_ms);
";

/// A stack's own switch for familiarity (`NULL`: follow the vault); the view that joins it is made again.
pub(crate) const V14: &str = "
ALTER TABLE stack_config ADD COLUMN familiarity INTEGER CHECK (familiarity IS NULL OR familiarity IN (0, 1));
DROP VIEW stack_setting;
CREATE VIEW stack_setting AS
    SELECT i.uid AS uid, i.folder AS folder, c.scheduler AS scheduler,
           c.request_retention AS request_retention, c.daily_new_limit AS daily_new_limit,
           c.daily_review_limit AS daily_review_limit, c.familiarity AS familiarity
    FROM stack_identity i LEFT JOIN stack_config c ON c.folder = i.folder;
";
