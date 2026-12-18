use super::*;

/// Work the Classroom screen asks the worker to do. Every model turn goes through the service.
#[derive(Debug, Clone, PartialEq)]
pub enum ClassroomEffect {
    /// Work on the saved sessions (TASK-0295). No model is called.
    Saved(SavedEffect),
    /// Create a session from the sources and participants. No model is called.
    Start {
        /// The session title.
        title: String,
        /// The stacks and PDFs to teach from.
        sources: Vec<SourceRef>,
        /// Teacher, user and simulated students, in that order.
        participants: Vec<Participant>,
        /// The model that teaches.
        provider: Provider,
    },
    /// The teacher explains the next segment.
    Advance {
        /// The session.
        id: Uid,
        /// The model.
        provider: Provider,
    },
    /// A simulated student asks a question and the teacher answers it.
    AskStudent {
        /// The session.
        id: Uid,
        /// The model.
        provider: Provider,
        /// Participant index of the student.
        student: usize,
    },
    /// The user says something and the teacher answers.
    Say {
        /// The session.
        id: Uid,
        /// The model.
        provider: Provider,
        /// Participant index of the user.
        user: usize,
        /// What the user said.
        text: String,
    },
    /// The teacher sets a task.
    AssignTask {
        /// The session.
        id: Uid,
        /// The model.
        provider: Provider,
        /// Who the task is for.
        assignees: Assignees,
    },
    /// The user writes to their group's thread and the simulated teammates answer.
    GroupMessage {
        /// The session.
        id: Uid,
        /// The model.
        provider: Provider,
        /// The group task.
        assignment: Uid,
        /// Index of the group in the task's rosters.
        group: usize,
        /// What the user wrote.
        text: String,
    },
    /// The user turns in an answer for their own work. No model is called.
    TurnIn {
        /// The session.
        id: Uid,
        /// The model, used only to build the lecture context; no call is made.
        provider: Provider,
        /// The task.
        assignment: Uid,
        /// Participant index of the user.
        submitter: usize,
        /// The answer as drafted.
        text: String,
    },
    /// The teacher grades a turned-in answer.
    Grade {
        /// The session.
        id: Uid,
        /// The model.
        provider: Provider,
        /// The task.
        assignment: Uid,
        /// Whose answer is graded.
        owner: Owner,
    },
}
