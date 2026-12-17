use super::*;

/// The parts of the Classroom screen before a session starts, which the rail switches between.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ClassroomSection {
    /// Start a new session.
    #[default]
    Setup,
    /// Resume, export or delete a saved session.
    Saved,
}

/// What the Classroom screen remembers between frames.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ClassroomState {
    /// The saved sessions, newest first, as the browser lists them.
    pub saved: Vec<SavedSession>,
    /// The saved session whose delete is waiting for confirmation.
    pub confirm_delete: Option<Uid>,
    /// What the last saved-session action did, e.g. where an export was written.
    pub saved_notice: Option<String>,
    /// The title typed for a new session.
    pub title: String,
    /// The stacks and PDFs the lecture is grounded in.
    pub sources: Vec<SourceRef>,
    /// How many simulated students join (the first presets, at most three).
    pub students: usize,
    /// The model connection chosen for this screen, by name.
    pub provider: Option<String>,
    /// The composer text: a question or comment for the teacher.
    pub input: String,
    /// The session on screen, once one is started.
    pub session: Option<ClassroomSession>,
    /// A model turn is running on the worker; controls wait for it.
    pub busy: bool,
    /// What went wrong last, shown above the controls.
    pub error: Option<String>,
    /// The assignment open in the task drawer, if one is.
    pub open_task: Option<Uid>,
    /// The part of the screen the rail shows before a session starts.
    pub section: ClassroomSection,
    /// The answer being drafted for each assignment, not yet turned in.
    pub drafts: Vec<(Uid, String)>,
    /// The composer text for the open task's group thread.
    pub group_input: String,
}

/// A message of the Classroom screen.
#[derive(Debug, Clone, PartialEq)]
pub enum ClassroomMsg {
    /// The rail selected this part of the screen.
    Section(ClassroomSection),
    /// An action on the saved sessions, or the list read back.
    Saved(SavedMsg),
    /// The session title was edited.
    Title(String),
    /// A stack or PDF was ticked or unticked.
    ToggleSource(SourceRef),
    /// The number of simulated students was set.
    Students(usize),
    /// A model connection was chosen, by name.
    ChooseProvider(String),
    /// The composer text was edited.
    Input(String),
    /// Create a session from the form.
    Start,
    /// The teacher explains the next segment.
    Advance,
    /// The simulated student at this participant index asks a question.
    AskStudent(usize),
    /// The composer text is sent to the teacher as the user.
    Say,
    /// The teacher sets one task for the user.
    AssignTask,
    /// The teacher sets one group task for everyone: the students are split into groups of two.
    AssignGroups,
    /// Opens the task with this id in the drawer, or closes the drawer.
    OpenTask(Option<Uid>),
    /// The answer being drafted for the open task was edited.
    DraftEdit(String),
    /// The group composer text was edited.
    GroupInput(String),
    /// The group composer's message is sent to the open group task's thread.
    SendGroup,
    /// The drafted answer for the open task is turned in and locked.
    TurnIn,
    /// The teacher grades the user's turned-in answer to the open task.
    AskGrade,
    /// Back to the session form.
    Leave,
    /// A worker effect finished: the session as stored now, and what went wrong if anything.
    Done {
        /// The stored session after the effect (`None` when it could not be read).
        session: Option<ClassroomSession>,
        /// The reason the effect failed, if it did.
        error: Option<String>,
    },
}
