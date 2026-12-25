//! Wave 3 key registry entries, part 6: choice warn logs, nav refusal, and worker executor errors.

use super::KeyEntry;
use crate::registry::entry;

/// Wave 3 registry entries, part 6.
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-misc-choice-no-item",
        "a choice message arrived with no choice item",
        "ui-misc",
    ),
    entry(
        "ui-misc-choice-already-answered",
        "the choice is already answered",
        "ui-misc",
    ),
    entry(
        "ui-misc-choice-bad-options",
        "the chosen options do not fit the item",
        "ui-misc",
    ),
    entry(
        "ui-misc-choice-bad-option-num",
        "option { $number } is not on the card",
        "ui-misc",
    ),
    entry(
        "ui-misc-choice-nothing-chosen",
        "submit requested with nothing chosen",
        "ui-misc",
    ),
    entry(
        "ui-misc-nav-need-vault",
        "the { $screen } screen needs an open vault",
        "ui-misc",
    ),
    entry("ui-exec-no-vault", "no vault is open", "ui-exec"),
    entry(
        "ui-exec-subjects-save-failed",
        "Could not save the subjects: { $error }",
        "ui-exec",
    ),
    entry(
        "ui-exec-cannot-read-file",
        "cannot read the file: { $error }",
        "ui-exec",
    ),
    entry(
        "ui-exec-no-config-dir",
        "there is no config folder",
        "ui-exec",
    ),
    entry(
        "ui-exec-profile-missing",
        "there is no profile called \"{ $name }\"",
        "ui-exec",
    ),
    entry(
        "ui-exec-profile-delete-protected",
        "the default profile and the one in use cannot be deleted",
        "ui-exec",
    ),
    entry(
        "ui-exec-example-no-dir",
        "there is no folder to write to; choose one under Export",
        "ui-exec",
    ),
    entry(
        "ui-exec-export-no-dir",
        "choose a folder to write to",
        "ui-exec",
    ),
    entry(
        "ui-exec-import-unknown-ext",
        "no importer reads that kind of file (known: { $known })",
        "ui-exec",
    ),
];
