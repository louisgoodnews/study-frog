//! Wave 3 key registry entries, part 7: remaining worker executor errors and labels.

use super::KeyEntry;
use crate::registry::entry;

/// Wave 3 registry entries, part 7.
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-exec-import-no-card-type",
        "card type \"{ $id }\" is not available",
        "ui-exec",
    ),
    entry(
        "ui-exec-no-network",
        "This build cannot reach the network.",
        "ui-exec",
    ),
    entry(
        "ui-exec-no-file-dialog",
        "this build has no file dialog",
        "ui-exec",
    ),
    entry(
        "ui-exec-no-data-dir",
        "no data directory is known",
        "ui-exec",
    ),
    entry(
        "ui-exec-no-recogniser",
        "this build has no handwriting recogniser",
        "ui-exec",
    ),
    entry("ui-exec-no-logs-dir", "no logs folder is known", "ui-exec"),
    entry(
        "ui-exec-no-file-manager",
        "this build cannot start a file manager",
        "ui-exec",
    ),
    entry(
        "ui-exec-no-model-transport",
        "the model cannot be reached from this build",
        "ui-exec",
    ),
    entry(
        "ui-exec-no-model-download",
        "this build cannot download models",
        "ui-exec",
    ),
    entry(
        "ui-exec-no-models-dir",
        "no folder for models is known",
        "ui-exec",
    ),
    entry("ui-exec-csv-tsv-cards", "CSV or TSV cards", "ui-exec"),
];
