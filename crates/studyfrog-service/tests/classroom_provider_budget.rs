#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! TASK-0290: a long lecture keeps every prompt within the token budget.

mod classroom_common;

use classroom_common::*;

use std::cell::RefCell;
use std::fs;
use studyfrog_core::classroom::{SourceKind, SourceRef};
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_service::classroom_context::{LECTURE_BUDGET_TOKENS, Lecture};
use studyfrog_service::classroom_turns::{advance_segment, start_session};
use studyfrog_service::create::IdSource;
use studyfrog_store::reindex::reindex;

#[test]
fn a_long_lecture_keeps_every_prompt_within_the_budget() {
    let (d, mut s) = vault("budget");
    let long: String = (0..200)
        .map(|i| format!("# Topic {i}\nFact {i}: {}\n", "word ".repeat(40)))
        .collect();
    fs::write(
        d.0.join("long.md"),
        format!("---\nid: 00000000000000000000000005\nkind: note\ntitle: Long\n---\n{long}"),
    )
    .unwrap();
    reindex(&mut s.conn, &s.root).unwrap();
    let ids = IdSource {
        now_ms: 1_000,
        random: [5; 10],
    };
    let src = [SourceRef {
        kind: SourceKind::Note,
        uid: Uid(5),
    }];
    let id = start_session(&s, ids, "Long", &src, people()).unwrap();
    let p = local();
    let lecture = Lecture {
        vault: &s,
        provider: &p,
        id,
    };
    let log = RefCell::new(Vec::new());
    for n in 0..4 {
        advance_segment(&lecture, &mut fake(&log), UnixMs(10_000 + n)).unwrap();
    }
    let limit = 3 * LECTURE_BUDGET_TOKENS + 300;
    for prompt in log.borrow().iter() {
        let user = prompt.split_once('\n').map_or("", |(_, u)| u);
        assert!(
            user.chars().count() <= limit,
            "{} chars",
            user.chars().count()
        );
    }
}
