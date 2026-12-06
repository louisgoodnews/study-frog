//! Writes the submissions of a classroom session and their grades with the rubric marks of each grade.

use rusqlite::{Connection, params};
use studyfrog_core::classroom::{CriterionMark, Submission};
use studyfrog_md::ulid::format_ulid;

use crate::classroom_write::{db_int, owner_parts};
use crate::error::{StoreError, sql_err};
/// The submissions of a session, each with its grade and rubric marks when it is graded.
pub(crate) fn write_submissions(
    conn: &Connection,
    uid: &str,
    submissions: &[Submission],
) -> Result<(), StoreError> {
    for (seq, s) in submissions.iter().enumerate() {
        let a_uid = format_ulid(s.assignment);
        let (kind, idx) = owner_parts(s.owner);
        conn.execute(
            "INSERT INTO classroom_submission (session_uid, seq, assignment_uid, owner_kind, owner_idx, text, submitted_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![uid, db_int(seq), a_uid, kind, db_int(idx), s.text, s.submitted_at.0],
        )
        .map_err(sql_err)?;
        if let Some(g) = &s.grade {
            conn.execute(
                "INSERT INTO classroom_grade (session_uid, assignment_uid, owner_kind, owner_idx, points, max, feedback, graded_at_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![uid, a_uid, kind, db_int(idx), g.points, g.max, g.feedback, g.graded_at.0],
            )
            .map_err(sql_err)?;
            write_criteria(conn, uid, &a_uid, (kind, idx), &g.criteria)?;
        }
    }
    Ok(())
}

/// The rubric marks of one grade, in rubric order.
fn write_criteria(
    conn: &Connection,
    uid: &str,
    a_uid: &str,
    owner: (&str, usize),
    criteria: &[CriterionMark],
) -> Result<(), StoreError> {
    for (seq, c) in criteria.iter().enumerate() {
        conn.execute(
            "INSERT INTO classroom_grade_criterion (session_uid, assignment_uid, owner_kind, owner_idx, seq, criterion, met, checked, feedback)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![uid, a_uid, owner.0, db_int(owner.1), db_int(seq), c.criterion, c.met, c.checked, c.feedback],
        )
        .map_err(sql_err)?;
    }
    Ok(())
}
