//! Classroom simulation as plain data (EPIC-068). A session is a lecture chat between a teacher,
//! simulated students and the user, with assignments and graded submissions. Behaviour and
//! invariants live in `classroom_ops` and `classroom_work`; this file carries only the shape.

use crate::time::UnixMs;
use crate::uid::Uid;

mod work;

pub use work::{
    Assignment, AssignmentKind, CriterionMark, GradeReport, GroupRoster, Owner, Submission,
};

/// Who takes part in a session. Participants are addressed by their index in
/// [`ClassroomSession::participants`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Participant {
    /// The AI teacher: gives the lecture, sets and grades work.
    Teacher {
        /// Display name.
        name: String,
    },
    /// A simulated student: chats and may be assigned work.
    SimulatedStudent {
        /// Display name.
        name: String,
    },
    /// The person using the app: chats and may be assigned work.
    User {
        /// Display name.
        name: String,
    },
}

/// One message in the lecture chat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatTurn {
    /// Position in the chat, starting at 0.
    pub seq: u32,
    /// Index of the speaker in [`ClassroomSession::participants`].
    pub speaker: usize,
    /// When the turn was made.
    pub at: UnixMs,
    /// What was said.
    pub text: String,
}

/// The kind of vault item a session draws its lecture material from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceKind {
    /// A stack (folder of notes, cards and questions).
    Stack,
    /// A single note.
    Note,
    /// A PDF in the library.
    Pdf,
}

/// A vault item the lecture is grounded in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceRef {
    /// Which kind of item `uid` names.
    pub kind: SourceKind,
    /// Identity of the stack, note or PDF.
    pub uid: Uid,
}

/// One classroom session, from creation to its last turn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassroomSession {
    /// Stable identity.
    pub id: Uid,
    /// Shown in the session browser.
    pub title: String,
    /// When the session was created.
    pub created_at: UnixMs,
    /// The teacher, the simulated students and the user; indices point here.
    pub participants: Vec<Participant>,
    /// The lecture chat, in order.
    pub turns: Vec<ChatTurn>,
    /// Tasks set by the teacher.
    pub assignments: Vec<Assignment>,
    /// Turned-in answers, at most one per owner and assignment.
    pub submissions: Vec<Submission>,
    /// The vault items the lecture is grounded in, in the order they were added.
    pub sources: Vec<SourceRef>,
}

/// Why a classroom operation was refused. A refused operation leaves the session unchanged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClassroomError {
    /// A session needs one teacher to give the lecture.
    NoTeacher,
    /// Text that must not be empty (title, prompt, answer, feedback, name) was blank.
    EmptyText,
    /// No participant has this index.
    UnknownParticipant(usize),
    /// Only a simulated student or the user can be assigned or submit work.
    NotAStudent(usize),
    /// A turn is earlier than the one before it.
    TurnOutOfOrder,
    /// No assignment has this id.
    UnknownAssignment(Uid),
    /// An assignment with this id already exists.
    DuplicateAssignment(Uid),
    /// The assignment has no rubric point: grading needs at least one.
    NoRubric,
    /// A group has fewer than two members, or a group assignment has no groups.
    GroupTooSmall,
    /// A participant appears twice in one group.
    DuplicateMember(usize),
    /// A group assignment has no group with this index.
    UnknownGroup(usize),
    /// The submitter is not the assignee or a member of the group.
    NotAssigned(usize),
    /// The owner (participant or group) does not match the assignment's kind.
    WrongOwner,
    /// This owner has already turned in: the answer is locked.
    AlreadySubmitted,
    /// Grading was requested before the owner turned in.
    NotSubmitted,
    /// The same vault item is already a source of this session.
    DuplicateSource,
    /// The submission already has a grade; grades are recorded once.
    AlreadyGraded,
    /// Points are more than the maximum, or the maximum is zero.
    GradeOutOfRange {
        /// Points given.
        points: u32,
        /// Maximum given.
        max: u32,
    },
}
