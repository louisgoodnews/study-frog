use super::*;

/// Which field `item edit` changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditTarget {
    /// The title.
    Title,
    /// The tags, comma separated.
    Tags,
    /// A text area by index (0: body, front or prompt; 1: back or reference).
    Field(usize),
}

/// What `stack ...` asks for. A stack is named by its folder.
#[derive(Debug, Clone, PartialEq)]
pub enum StackCmd {
    /// Create a stack (inside a parent stack).
    Create(String, Option<String>),
    /// Open the stack page.
    Open(String),
    /// Move the stack into another one (`""`: the top level).
    Move(String, String),
    /// Delete the stack and its folder, after the confirmation the folders screen asks for.
    Delete(String),
    /// The stack's scheduling settings, and its page.
    Settings(String),
}

/// What `rehearse ...` asks for.
#[derive(Debug, Clone, PartialEq)]
pub enum RehearseCmd {
    /// Go to the setup and fill it in.
    Setup(SetupArgs),
    /// Start the run.
    Start,
    /// Reveal the answer.
    Flip,
    /// Submit a typed answer.
    Answer(String),
    /// Rate the revealed item.
    Rate(Rating),
    /// Mark how hard the item is.
    Mark(Difficulty),
    /// Pass on the item.
    Skip,
    /// Present the item on screen as the other format (STORY-0329).
    Convert(studyfrog_core::format_fit::FitFormat),
    /// Open the hint of the item on screen (STORY-0326).
    Hint,
    /// Pause the timer.
    Pause,
    /// Resume after a pause.
    Resume,
    /// End the run early.
    Stop,
    /// Leave the finished run for the setup.
    Leave,
    /// Write the answer field without submitting it.
    Type(String),
    /// Submit (and in an exam lock) what the answer field holds; on a choice item, the picked options.
    Submit,
    /// Pick the options with these 1-based numbers on a choice item (`rehearse choose 1,3`).
    Choose(Vec<usize>),
    /// Leave a finished exam's result for the setup; refused while the exam is running.
    Finish,
    /// Press, release or record with the push-to-talk button (STORY-0322, STORY-0323).
    Speech(speech::SpeechCmd),
}

/// The setup of a run; what is not given keeps its value, except the preset (see [`SetupArgs::preset`]).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SetupArgs {
    /// `spaced`, `all`, `shuffled`, `hardest` or `stalest`. Not given: `spaced`.
    pub preset: Option<crate::setup::Preset>,
    /// Flip cards or type answers.
    pub mode: Option<studyfrog_core::run::RunMode>,
    /// At most this many items (`""`: no limit).
    pub limit: Option<String>,
    /// Only these stack folders.
    pub stacks: Vec<String>,
}

/// What `export` asks for.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportArgs {
    /// The file format.
    pub format: crate::transfer_types::Format,
    /// The folder written to.
    pub dest: String,
    /// One stack instead of the library.
    pub stack: Option<String>,
    /// Include the scheduling (JSON only).
    pub scheduling: bool,
}
