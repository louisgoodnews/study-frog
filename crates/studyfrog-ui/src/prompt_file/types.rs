//! The state, messages and notices of the Builder's saved prompts (EPIC-095 slice 7): the name box, the open saved
//! prompt, the graph as it was last saved or opened, and what the last step said. The file work is the worker's.

use studyfrog_core::prompt_graph::PromptGraph;

/// The Builder's saved-prompt state. `clean` is the graph as it was last saved or opened; a graph with no `clean`
/// copy counts as having unsaved changes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PromptFile {
    /// The name typed in the Builder's name box.
    pub name: String,
    /// The saved prompt the graph came from, or was last saved as: the one Rename renames.
    pub open: Option<String>,
    /// The graph as it was last saved or opened.
    pub clean: Option<PromptGraph>,
    /// The saved prompt that the next Open of it discards the unsaved changes for, once asked.
    pub confirm: Option<String>,
    /// True after the first Delete click, waiting for confirmation before removing the file.
    pub confirm_delete: bool,
    /// The names of the saved prompts, from the last listing.
    pub list: Vec<String>,
    /// What the last step said.
    pub notice: Option<FileNotice>,
}

/// What the user does in the Builder's toolbar, and the results of the file work sent back to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileMsg {
    /// The name box was edited.
    Name(String),
    /// Refresh the list of saved prompts (the list was opened).
    Refresh,
    /// Save the graph under the name in the box, or under its own name when the box is empty.
    Save,
    /// Open the saved prompt with this name, replacing the graph. Asks first when the graph has unsaved changes.
    Open(String),
    /// Rename the open saved prompt to the name in the box.
    Rename,
    /// Delete the open saved prompt. Asks for confirmation on the first click.
    Delete,
    /// Export the current graph as a Markdown file to a chosen folder.
    Export,
    /// The saved prompts were listed, or the folder could not be read.
    Listed(Result<Vec<String>, FileFault>),
    /// The graph was saved, as this graph; or the save failed.
    Saved(Result<PromptGraph, FileFault>),
    /// The saved prompt with this name was read, or could not be.
    Opened(String, Result<PromptGraph, FileFault>),
    /// The open saved prompt was renamed to this name, or could not be.
    Renamed(Result<String, FileFault>),
    /// The open saved prompt was deleted, or could not be.
    Deleted(Result<String, FileFault>),
    /// The graph was exported as Markdown (`Some(name)`), cancelled (`None`), or failed.
    Exported(Result<Option<String>, FileFault>),
}

/// A file job for the worker to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileEffect {
    /// List the saved prompts.
    List,
    /// Save this graph under its name.
    Save(PromptGraph),
    /// Read the saved prompt with this name.
    Open(String),
    /// Rename the saved prompt `old` to `new`.
    Rename(String, String),
    /// Delete the saved prompt with this name.
    Delete(String),
    /// Export this graph as a Markdown file.
    Export(PromptGraph),
}

/// What the Builder's toolbar says after a step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileNotice {
    /// The graph was saved under this name.
    Saved(String),
    /// The saved prompt with this name was opened.
    Opened(String),
    /// The open saved prompt was renamed to this name.
    Renamed(String),
    /// The open saved prompt was deleted.
    Deleted(String),
    /// The graph was exported as Markdown under this name.
    Exported(String),
    /// The user cancelled the export folder dialog.
    ExportCancelled,
    /// The step was refused before any file was touched.
    Refused(Refusal),
    /// The service failed the step.
    Failed(FileFault),
}

/// Why a step was refused before any file was touched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The name is empty.
    NameEmpty,
    /// The name cannot be a file name; the name as typed.
    NameNotFile(String),
    /// The name is a built-in prompt's; the name as typed.
    NameBuiltin(String),
    /// There is no graph to save.
    NoGraph,
    /// Rename needs a saved prompt that is open.
    NoOpenPrompt,
    /// Rename needs the graph saved first.
    RenameUnsaved,
    /// The graph has unsaved changes: opening discards them, once asked again.
    Unsaved,
}

/// How the service failed a file job, by kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileFault {
    /// A saved prompt with this name already exists.
    Taken(String),
    /// The service refused the request, with its reason.
    Invalid(String),
    /// A file could not be read or written, with the reason.
    Io(String),
    /// No home folder is known, so the saved prompts have no folder.
    NoHome,
}
