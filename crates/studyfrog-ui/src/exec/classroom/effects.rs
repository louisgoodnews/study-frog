//! Picks the service use case for each classroom effect and runs it against the open vault. Pure
//! dispatch: the turns themselves are in `turns`.

use studyfrog_core::uid::Uid;
use studyfrog_service::classroom_context::Lecture;
use studyfrog_service::classroom_grade::grade_submission;
use studyfrog_service::classroom_group::group_message;
use studyfrog_service::classroom_task::assign_task;
use studyfrog_service::classroom_turns::{advance_segment, simulated_question, user_message};
use studyfrog_service::create::fresh_id_source;

use super::now_ms_u64;
use super::turns::{start, turn, turn_in};
use crate::classroom_types::ClassroomEffect;
use crate::exec::Worker;

/// Runs the effect. Returns the session id it concerns (known before the effect runs, except for a
/// new session) and whether it worked.
pub(super) fn perform(
    w: &mut Worker,
    effect: ClassroomEffect,
    now_ms: i64,
) -> (Option<Uid>, Result<(), String>) {
    let Some(vault) = w.session.as_ref() else {
        return (
            None,
            Err(crate::view::help::tr("ui-agent-classroom-saved-need-vault")),
        );
    };
    match effect {
        ClassroomEffect::Saved(_) => (
            None,
            Err("Saved sessions are read by their own worker.".to_owned()),
        ),
        ClassroomEffect::Start {
            title,
            sources,
            participants,
            provider: _,
        } => start(vault, now_ms, &title, &sources, participants),
        ClassroomEffect::Advance { id, provider } => (
            Some(id),
            turn(w, id, &provider, now_ms, |l, m, at| {
                advance_segment(l, m, at).map(|_| ())
            }),
        ),
        ClassroomEffect::AskStudent {
            id,
            provider,
            student,
        } => (
            Some(id),
            turn(w, id, &provider, now_ms, |l, m, at| {
                simulated_question(l, m, at, student).map(|_| ())
            }),
        ),
        ClassroomEffect::Say {
            id,
            provider,
            user,
            text,
        } => (
            Some(id),
            turn(w, id, &provider, now_ms, |l, m, at| {
                user_message(l, m, at, user, &text).map(|_| ())
            }),
        ),
        ClassroomEffect::AssignTask {
            id,
            provider,
            assignees,
        } => (
            Some(id),
            turn(w, id, &provider, now_ms, |l, m, _| {
                let ids = fresh_id_source(now_ms_u64(now_ms))?;
                assign_task(l, m, ids, assignees).map(|_| ())
            }),
        ),
        ClassroomEffect::GroupMessage {
            id,
            provider,
            assignment,
            group,
            text,
        } => (
            Some(id),
            turn(w, id, &provider, now_ms, |l, m, at| {
                group_message(l, m, at, assignment, group, &text).map(|_| ())
            }),
        ),
        ClassroomEffect::TurnIn {
            id,
            provider,
            assignment,
            submitter,
            text,
        } => (
            Some(id),
            turn_in(
                &Lecture {
                    vault,
                    provider: &provider,
                    id,
                },
                now_ms,
                assignment,
                submitter,
                &text,
            ),
        ),
        ClassroomEffect::Grade {
            id,
            provider,
            assignment,
            owner,
        } => (
            Some(id),
            turn(w, id, &provider, now_ms, |l, m, at| {
                grade_submission(l, m, at, assignment, owner).map(|_| ())
            }),
        ),
    }
}
