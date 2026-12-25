use super::*;
use crate::model::ui_language::label;

/// The jobs as the editor holds them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobsEditor {
    /// The jobs, in file order.
    pub rows: Vec<JobRow>,
    /// Why some entries of the file could not be used.
    pub errors: Vec<String>,
    /// The interpreter for `.py` scripts.
    pub python: String,
    /// The script files that can be run by hand.
    pub scripts: Vec<String>,
    /// The job whose details are shown.
    pub selected: Option<usize>,
    /// The selected job's recent runs, from the app log.
    pub history: Vec<String>,
    /// The script chosen for a run by hand.
    pub adhoc_script: String,
    /// The arguments typed for a run by hand.
    pub adhoc_args: String,
    /// The name typed for a new job.
    pub new_name: String,
    /// The script chosen for a new job.
    pub new_script: String,
    /// Changes not yet written.
    pub dirty: bool,
    /// The last thing that happened, for the dialog to say.
    pub notice: Option<String>,
}

/// What was read from the file and the scripts folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loaded {
    /// The jobs, with their next runs.
    pub rows: Vec<JobRow>,
    /// Why some entries could not be used.
    pub errors: Vec<String>,
    /// The interpreter for `.py` scripts.
    pub python: String,
    /// The script files that can be run by hand.
    pub scripts: Vec<String>,
}

/// What the job editor asks the executor to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobsEffect {
    /// Read the jobs and the scripts.
    Load,
    /// Check and write these jobs.
    Save(Vec<JobRow>, String),
    /// Read the recent runs of this job.
    History(String),
}

/// What happened in the job editor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobsMsg {
    /// The editor was opened (from the Console).
    Open,
    /// The jobs were read (or not).
    Loaded(Result<Loaded, String>),
    /// A job was chosen in the list.
    Select(usize),
    /// A job was switched on or off.
    Enabled(usize, bool),
    /// A job's schedule was edited (empty: none).
    Schedule(usize, String),
    /// A lifecycle event was ticked or unticked for a job.
    EventOn(usize, String, bool),
    /// "Save" was pressed.
    Save,
    /// The jobs were written (or not).
    Saved(Result<(), String>),
    /// The history of a job was read.
    HistoryLoaded(Vec<String>),
    /// The script chosen for a run by hand.
    AdhocScript(String),
    /// The arguments typed for a run by hand.
    AdhocArgs(String),
    /// The name typed for a new job.
    NewName(String),
    /// The script chosen for a new job.
    NewScript(String),
    /// "Add job" was pressed: a new job with this name and script, switched on, with no schedule or events yet.
    AddJob,
}

/// Open the editor: the dialog shows at once and the jobs are read.
pub fn open(state: &mut State) -> Vec<Effect> {
    state.modal = Some(Modal::ScriptJobs(Box::new(JobsEditor {
        rows: Vec::new(),
        errors: Vec::new(),
        python: "python3".into(),
        scripts: Vec::new(),
        selected: None,
        history: Vec::new(),
        adhoc_script: String::new(),
        adhoc_args: String::new(),
        new_name: String::new(),
        new_script: String::new(),
        dirty: false,
        notice: Some(label(&state.lang, "ui-misc-jobs-reading").into_owned()),
    })));
    vec![Effect::Console(ConsoleEffect::Jobs(JobsEffect::Load))]
}

/// Apply a message to the job editor in the open dialog.
pub fn update(state: &mut State, m: JobsMsg) -> Vec<Effect> {
    if m == JobsMsg::Open {
        return open(state);
    }
    let asked = match state.modal.as_mut() {
        Some(Modal::ScriptJobs(e)) => apply(e, m),
        _ => Vec::new(),
    };
    asked
        .into_iter()
        .map(|a| Effect::Console(ConsoleEffect::Jobs(a)))
        .collect()
}
