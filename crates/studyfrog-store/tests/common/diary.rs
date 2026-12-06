//! Shared diary fixtures: two diary entries written into a vault and indexed.

use studyfrog_store::db::open_memory;
use studyfrog_store::migrate::migrate;
use studyfrog_store::reindex::reindex;
use studyfrog_store::schema::MIGRATIONS;

use super::vault::write;
use super::{TempDir, temp_dir};

pub const DIARY_ENTRY_1: &str = r#"---
id: 01K2V9B7M1N3P5R7T9W0XY1234
kind: diary
date: 2026-11-04
title: Evening Biochemistry Rehearsal
study_minutes: 35
tags: [biochem, enzymes]
performance: 4
focus: 5
caffeine: 2
runs: [01K2V8X3Y4Z5A6B7C8D9E01234]
stacks: [biochem/metabolism]
items: [01K2P4Q5R6S7T8A9V0W1X2Y3Z4]
---
Derived the Lineweaver-Burk equation tonight. It finally clicked!
"#;

const DIARY_ENTRY_2: &str = r#"---
id: 01K2V9C8N2M4Q6S8A0W1YZ2345
kind: diary
date: 2026-11-05
title: Morning Anatomy Session
study_minutes: 50
tags: [anatomy, bones]
performance: 3
focus: 3
runs: [01K2V8X3Y4Z5A6B7C8D9E01234]
stacks: [medicine/anatomy]
items: [01K2P4Q5R6S7T8A9V0W1X2Y3Z4, 01K2P4Q5R6S7T8A9V0W1X2Y3Z9]
---
Reviewed skull foramina and cranial nerves before breakfast.
"#;

pub fn setup_vault() -> (TempDir, rusqlite::Connection) {
    let dir = temp_dir("diary");
    let r = &dir.path;

    write(r, "diary/2026-11-04.md", DIARY_ENTRY_1);
    write(r, "diary/2026-11-05.md", DIARY_ENTRY_2);

    let mut conn = open_memory().unwrap();
    migrate(&mut conn, MIGRATIONS).unwrap();
    let report = reindex(&mut conn, r).unwrap();
    assert_eq!(report.indexed, 2);
    (dir, conn)
}
