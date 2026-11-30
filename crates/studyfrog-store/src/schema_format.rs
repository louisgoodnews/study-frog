//! Migration V38: the rehearsal format of a run (`match` mode) and its cloze-only filter (STORY-0259).

/// Rebuilds `run` (a CHECK cannot change in place; no table or view refers to it, as in V25 and V27) so its
/// mode may be `match`, and adds `filter_cloze`. Every row is kept; old rows get `filter_cloze = 0`.
pub(crate) const V38: &str = "
CREATE TABLE run_new (
    uid             TEXT PRIMARY KEY,
    mode            TEXT NOT NULL CHECK (mode IN ('flip', 'answer', 'exam', 'match')),
    state           TEXT NOT NULL CHECK (state IN ('idle', 'running', 'paused', 'finished', 'aborted')),
    started_at_ms   INTEGER,
    order_name      TEXT NOT NULL DEFAULT 'due'
        CHECK (order_name IN ('due', 'sequential', 'shuffled', 'hardest_first', 'easiest_first',
                              'stalest_first', 'lowest_retrievability', 'least_familiar')),
    effect          TEXT NOT NULL DEFAULT 'update_schedule' CHECK (effect IN ('update_schedule', 'practice_only')),
    seed            INTEGER NOT NULL DEFAULT 0,
    run_limit       INTEGER,
    requeue_again   INTEGER NOT NULL DEFAULT 1 CHECK (requeue_again IN (0, 1)),
    filter_state    TEXT NOT NULL DEFAULT 'any' CHECK (filter_state IN ('any', 'new', 'learned', 'due', 'not_due')),
    filter_diff_min REAL,
    filter_diff_max REAL,
    pacing          TEXT NOT NULL DEFAULT 'free' CHECK (pacing IN ('free', 'countdown', 'count_up')),
    countdown_secs  INTEGER CHECK (countdown_secs IS NULL OR countdown_secs BETWEEN 60 AND 10800),
    shuffle         INTEGER NOT NULL DEFAULT 0 CHECK (shuffle IN (0, 1)),
    filter_fam_below REAL CHECK (filter_fam_below IS NULL OR filter_fam_below BETWEEN 0 AND 1),
    typed_sample    INTEGER,
    filter_cloze    INTEGER NOT NULL DEFAULT 0 CHECK (filter_cloze IN (0, 1))
) WITHOUT ROWID;
INSERT INTO run_new (uid, mode, state, started_at_ms, order_name, effect, seed, run_limit, requeue_again,
       filter_state, filter_diff_min, filter_diff_max, pacing, countdown_secs, shuffle, filter_fam_below, typed_sample)
    SELECT uid, mode, state, started_at_ms, order_name, effect, seed, run_limit, requeue_again,
       filter_state, filter_diff_min, filter_diff_max, pacing, countdown_secs, shuffle, filter_fam_below, typed_sample FROM run;
DROP TABLE run;
ALTER TABLE run_new RENAME TO run;
";
