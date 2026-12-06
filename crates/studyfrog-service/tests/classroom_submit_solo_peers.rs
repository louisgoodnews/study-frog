#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! TASK-0292: a solo task has no simulated peers, so no model call is made.

mod classroom_common;
mod classroom_work_common;

use classroom_common::*;
use classroom_work_common::*;

use std::cell::RefCell;

use studyfrog_service::classroom_context::Lecture;
use studyfrog_service::classroom_submit::record_peer_answers;
use studyfrog_service::classroom_task::Assignees;

#[test]
fn a_solo_task_has_no_simulated_peers() {
    let (_d, s) = vault("submit-solo-peers");
    let id = start(&s);
    let p = local();
    let lecture = Lecture {
        vault: &s,
        provider: &p,
        id,
    };
    let task = set_task(&lecture, "solo", Assignees::Solo(1), 3);

    let log = RefCell::new(Vec::new());
    let owners = record_peer_answers(
        &lecture,
        &mut reply_with(&log, Ok("Peer.".to_owned())),
        AT,
        task,
    )
    .unwrap();
    assert!(owners.is_empty());
    assert!(log.borrow().is_empty(), "no model call for a solo task");
}
