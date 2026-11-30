//! Migration V37: a deck's presentation choice (`text` or `text-diagram`) in `stack_config` (STORY-0258).

/// Adds the column and makes the `stack_setting` view join it. `NULL` is the default (text first).
pub const V37: &str = "
ALTER TABLE stack_config ADD COLUMN presentation TEXT CHECK (presentation IS NULL OR presentation IN ('text', 'text-diagram'));
DROP VIEW stack_setting;
CREATE VIEW stack_setting AS
    SELECT i.uid AS uid, i.folder AS folder, c.scheduler AS scheduler,
           c.request_retention AS request_retention, c.daily_new_limit AS daily_new_limit,
           c.daily_review_limit AS daily_review_limit, c.familiarity AS familiarity,
           c.presentation AS presentation
    FROM stack_identity i LEFT JOIN stack_config c ON c.folder = i.folder;
";
