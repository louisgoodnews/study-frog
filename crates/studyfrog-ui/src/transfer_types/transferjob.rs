use super::*;
use crate::model::ui_language::label_args;

impl Default for TransferState {
    fn default() -> Self {
        TransferState {
            tab: Tab::Export,
            scope: None,
            format: Format::Json,
            choosing_mode: false,
            scheduling: false,
            destination: String::new(),
            path: String::new(),
            policy: Policy::Skip,
            with_schedule: false,
            preview: None,
            imported: None,
            status: None,
            busy: false,
            found: None,
            looking: false,
            csv: Default::default(),
            new_stack: None,
        }
    }
}

/// What the worker is asked to do.
#[derive(Debug, Clone, PartialEq)]
pub enum TransferJob {
    /// Write the reports as a CSV file into the vault's `exports` folder, or (true) into a folder
    /// chosen in the folder dialog.
    ReportCsv(bool),
    /// Ask for a file (or a folder).
    Browse(bool),
    /// Look for Obsidian vaults and Anki files to suggest.
    Discover,
    /// Read the file and say what an import would do.
    Preview(
        String,
        Option<String>,
        studyfrog_service::xfer_csv_map::CsvOptions,
    ),
    /// Read the file again and write it.
    Import {
        /// The file or folder.
        path: String,
        /// The stack to import into.
        target: Option<String>,
        /// What to do with duplicates.
        policy: Policy,
        /// Import the reviews.
        with_schedule: bool,
        /// How to read a CSV file.
        csv: studyfrog_service::xfer_csv_map::CsvOptions,
    },
    /// Write a sample file of an importer.
    SaveExample {
        /// The folder to write to (empty: Documents, or the home folder).
        folder: String,
        /// The file name.
        file: String,
        /// The text.
        text: String,
    },
    /// Write an export.
    Export {
        /// The folder to write to.
        folder: String,
        /// The stack, or the whole library.
        scope: Option<String>,
        /// The format.
        format: Format,
        /// Include scheduling.
        scheduling: bool,
    },
}

/// Show why an action was not started, and do nothing else.
pub fn refused(
    mut state: crate::state::State,
    text: String,
) -> (crate::state::State, Vec<crate::effect::Effect>) {
    state.transfer.status = Some(text);
    (state, Vec::new())
}

/// The summary of an import: its counts and the pages or files the preview said were left out.
pub fn import_summary(done: &Imported, preview: Option<&Preview>) -> ImportSummary {
    ImportSummary {
        created: done.created,
        replaced: done.replaced,
        skipped: done.skipped,
        left_out: preview.map(|p| p.warnings.clone()).unwrap_or_default(),
    }
}

/// What a finished import leaves in the state: the vault refreshed, the summary kept, the notice.
pub fn finish_import(state: &mut State, done: Imported) {
    let text = label_args(
        &state.lang,
        "ui-modals-transfer-imported",
        &[
            ("created", &done.created.to_string()),
            ("replaced", &done.replaced.to_string()),
            ("skipped", &done.skipped.to_string()),
        ],
    );
    state.transfer.imported = Some(import_summary(&done, state.transfer.preview.as_deref()));
    state.transfer.preview = None;
    state.vault = Some(done.info);
    state.library.stale = true;
    state.transfer.status = Some(text.clone());
    state.notice = Some(Notice {
        kind: NoticeKind::Info,
        text,
    });
}
