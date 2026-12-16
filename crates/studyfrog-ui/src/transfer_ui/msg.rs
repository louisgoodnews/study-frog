//! The messages of the import and export dialog.

use studyfrog_service::xfer_plan::Policy;

use crate::transfer_types::{Format, Imported, Preview, Tab};

/// What happened in the dialog.
#[derive(Debug, Clone, PartialEq)]
pub enum TransferMsg {
    /// Open the dialog on a tab, for a stack or the library.
    Open(Tab, Option<String>),
    /// Show the other half.
    Tab(Tab),
    /// Choose the stack (or the whole library).
    Scope(Option<String>),
    /// Import into a new stack, named by the text field that follows.
    ChooseNewStack,
    /// The name of the new stack was edited.
    NewStackName(String),
    /// Choose the export format.
    Format(Format),
    /// "Export…" was pressed: ask for the mode.
    AskMode,
    /// Choose the mode: advanced includes scheduling.
    Mode(bool),
    /// Back from the mode question.
    BackToExport,
    /// The destination folder was edited.
    Destination(String),
    /// The import path was edited.
    Path(String),
    /// Browse for a file (`false`) or a folder (`true`).
    Browse(bool, bool),
    /// The dialog for browsing answered.
    Browsed(bool, Option<String>),
    /// Write the reports as a CSV file into the vault's `exports` folder, or (true) into a folder the
    /// user chooses.
    ExportReport(bool),
    /// Write the export.
    Export,
    /// The export finished: the path written, or why not.
    Exported(Result<String, String>),
    /// Write the sample file of the importer with this number (see `ADAPTERS`).
    SaveExample(usize),
    /// The sample file was written: its path, or why not.
    ExampleSaved(Result<String, String>),
    /// Change how a CSV file is read.
    Csv(crate::transfer_csv::CsvChange),
    /// Choose what to do with duplicates.
    Policy(Policy),
    /// Tick or untick the review history.
    WithSchedule(bool),
    /// Read the file and show the preview.
    Preview,
    /// The preview arrived.
    Previewed(Result<Box<Preview>, String>),
    /// The search for things to import finished.
    Found(Vec<studyfrog_service::xfer_discover::Found>),
    /// Use a suggestion: set the path and show the preview.
    Pick(String),
    /// Write the import.
    Import,
    /// The import finished.
    Imported(Result<Box<Imported>, String>),
}
