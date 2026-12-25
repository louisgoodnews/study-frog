use super::*;
use crate::view::help::tr;

/// Which half of the dialog is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    /// Write a file.
    Export,
    /// Read a file.
    Import,
}

/// The file format of an export.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// A zip with `export.json` and the pictures and PDFs.
    Json,
    /// A TOML export file.
    Toml,
    /// A RON (Rusty Object Notation) export file.
    Ron,
    /// Cards and questions as CSV.
    Csv,
    /// The vault's Markdown files in a zip.
    Markdown,
}

/// What a dry run found, for the preview.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preview {
    /// The adapter that read the file.
    pub adapter: String,
    /// The first lines of the plan.
    pub lines: Vec<PlanLine>,
    /// Items in all.
    pub total: usize,
    /// To create, already there, refused.
    pub counts: (usize, usize, usize),
    /// Stacks that would be made.
    pub new_stacks: usize,
    /// What the reader said about the file.
    pub warnings: Vec<String>,
    /// Whether the file carries reviews.
    pub scheduling: bool,
    /// Pictures and PDFs in the file.
    pub files: usize,
    /// How a CSV or TSV file was read, with its problems.
    pub csv: Option<Box<CsvInfo>>,
}

/// How a CSV or TSV file was read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvInfo {
    /// Delimiter, encoding, header, columns and the first rows.
    pub sheet: studyfrog_service::xfer_csv_map::Sheet,
    /// Every problem, for all rows.
    pub problems: Vec<studyfrog_service::xfer_csv_map::Problem>,
}

/// What an import wrote.
#[derive(Debug, Clone, PartialEq)]
pub struct Imported {
    /// Items written as new.
    pub created: usize,
    /// Items overwritten.
    pub replaced: usize,
    /// Items left out.
    pub skipped: usize,
    /// Things worth telling.
    pub notes: Vec<String>,
    /// The vault afterwards.
    pub info: VaultInfo,
}

/// What the last import did, kept after the preview is gone: its counts and the pages or files left out.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ImportSummary {
    /// Items created.
    pub created: usize,
    /// Items replaced.
    pub replaced: usize,
    /// Items left out.
    pub skipped: usize,
    /// Why each left-out item was left out (such as a page without text).
    pub left_out: Vec<String>,
}

/// The dialog's fields.
#[derive(Debug, Clone, PartialEq)]
pub struct TransferState {
    /// The half shown.
    pub tab: Tab,
    /// The stack exported or imported into; `None`: the whole library, or what the file names.
    pub scope: Option<String>,
    /// The export format.
    pub format: Format,
    /// The export mode question is open.
    pub choosing_mode: bool,
    /// Advanced mode: include scheduling.
    pub scheduling: bool,
    /// The folder an export is written to.
    pub destination: String,
    /// The file or folder to import.
    pub path: String,
    /// What to do with duplicates.
    pub policy: Policy,
    /// Import the review history of the file.
    pub with_schedule: bool,
    /// The dry run.
    pub preview: Option<Box<Preview>>,
    /// The last result or problem, in words.
    pub status: Option<String>,
    /// A job is running.
    pub busy: bool,
    /// What was found to import, once the search ran.
    pub found: Option<Vec<studyfrog_service::xfer_discover::Found>>,
    /// The search is running.
    pub looking: bool,
    /// What the user chose for reading a CSV file.
    pub csv: studyfrog_service::xfer_csv_map::CsvOptions,
    /// The name of a stack the import creates, when the user chose "New stack"; `None` otherwise.
    pub new_stack: Option<String>,
    /// What the last import did (its counts and what was left out).
    pub imported: Option<ImportSummary>,
}

/// Where an import puts its items, from the dialog's choices. `Ok(None)` is "as the file says",
/// `Some("")` the vault root, `Some(folder)` a stack (existing or new).
pub fn import_target(t: &TransferState) -> Result<Option<String>, String> {
    match &t.new_stack {
        Some(name) if name.trim().is_empty() => Err(tr("ui-modals-transfer-need-stack-name")),
        Some(name) => Ok(Some(name.trim().to_owned())),
        None => Ok(t.scope.clone()),
    }
}
