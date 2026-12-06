//! Assignments, their owners, and the submissions and grades that answer them.

use crate::time::UnixMs;
use crate::uid::Uid;

/// Members of a group assignment, by participant index. Never fewer than two, never a teacher.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupRoster {
    /// Name shown for the group, e.g. "Group 2".
    pub name: String,
    /// Participant indices of the members.
    pub members: Vec<usize>,
}

/// Who an assignment is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssignmentKind {
    /// One participant works alone.
    Solo {
        /// Participant index of the student who does the work.
        assignee: usize,
    },
    /// Each roster hands in one shared submission.
    Group {
        /// The rosters; a submission's [`Owner::Group`] indexes this list.
        groups: Vec<GroupRoster>,
    },
}

/// A task set by the teacher.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assignment {
    /// Stable identity, unique within the session.
    pub id: Uid,
    /// Short name shown in lists.
    pub title: String,
    /// The task text the students see.
    pub prompt: String,
    /// The grading points: each is a criterion the answer is judged on. Never empty.
    pub rubric: Vec<String>,
    /// Solo or group.
    pub kind: AssignmentKind,
}

/// Who a submission belongs to: a participant for solo work, a group index for group work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Owner {
    /// Solo work, by participant index.
    Participant(usize),
    /// Group work, by index into the assignment's rosters.
    Group(usize),
}

/// The teacher's judgement of one rubric point of a submission.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CriterionMark {
    /// The rubric point, as written on the assignment.
    pub criterion: String,
    /// Whether the answer makes the point.
    pub met: bool,
    /// Whether the point could be tested at all; an unchecked point is neither met nor missing.
    pub checked: bool,
    /// One sentence for the student; may be empty.
    pub feedback: String,
}

/// The grade of one submission, out of `max` points.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GradeReport {
    /// Points awarded, at most `max`.
    pub points: u32,
    /// Points the task is worth; never zero.
    pub max: u32,
    /// The teacher's comment; may be empty.
    pub feedback: String,
    /// When the grade was recorded.
    pub graded_at: UnixMs,
    /// One mark per rubric point, in rubric order; may be empty for a grade with no breakdown.
    pub criteria: Vec<CriterionMark>,
}

/// A turned-in answer. It exists only after turn-in, so it is locked from the start; grading
/// fills `grade` once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Submission {
    /// The assignment this answers.
    pub assignment: Uid,
    /// Whose answer this is.
    pub owner: Owner,
    /// The answer as turned in; never changes afterwards.
    pub text: String,
    /// When the answer was turned in; the answer is locked from this moment.
    pub submitted_at: UnixMs,
    /// Set once, when the teacher grades it.
    pub grade: Option<GradeReport>,
}
