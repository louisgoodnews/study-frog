//! Part 01 of the `ui-modals` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-modals` area (part 01).
pub(super) const ENTRIES: &[KeyEntry] = &[
    entry("ui-modals-answer-label", "Answer", "ui-modals"),
    entry(
        "ui-modals-answer-multiple-hint",
        "Two or more options are correct. The options are written like single choice.",
        "ui-modals",
    ),
    entry(
        "ui-modals-answer-open-hint",
        "The answer is typed in the reference answer.",
        "ui-modals",
    ),
    entry(
        "ui-modals-answer-single-hint",
        "One option is correct. Each option is a line `- [ ] text` or `- [x] text`.",
        "ui-modals",
    ),
    entry("ui-modals-back", "Back", "ui-modals"),
    entry(
        "ui-modals-backup-cancel-restore",
        "Cancel restore",
        "ui-modals",
    ),
    entry(
        "ui-modals-backup-cancel-restore-hint",
        "Cancels the restore.",
        "ui-modals",
    ),
    entry(
        "ui-modals-backup-card-inside",
        "Settings inside: { $settings }. API keys inside: { $keys }.",
        "ui-modals",
    ),
    entry(
        "ui-modals-backup-card-meta",
        "{ $files } files, { $kb } KB, made by StudyFrog { $version }",
        "ui-modals",
    ),
    entry(
        "ui-modals-backup-card-title",
        "Backup of { $vault } from { $when }",
        "ui-modals",
    ),
    entry(
        "ui-modals-backup-heading",
        "Backup and restore",
        "ui-modals",
    ),
    entry(
        "ui-modals-backup-include-keys",
        "Include API keys (they are not encrypted in the backup)",
        "ui-modals",
    ),
    entry(
        "ui-modals-backup-intro",
        "A backup is one .tar file with your notes, pictures, review history, board, calendar and settings.",
        "ui-modals",
    ),
    entry("ui-modals-backup-now", "Back up now…", "ui-modals"),
    entry(
        "ui-modals-backup-now-hint",
        "Makes a backup of the vault now.",
        "ui-modals",
    ),
    entry(
        "ui-modals-backup-replace-settings",
        "Also replace my settings with the ones in the backup",
        "ui-modals",
    ),
    entry(
        "ui-modals-backup-restore-btn",
        "Restore from a backup…",
        "ui-modals",
    ),
    entry(
        "ui-modals-backup-restore-btn-hint",
        "Restores the vault from a backup file you choose.",
        "ui-modals",
    ),
    entry(
        "ui-modals-backup-restore-new",
        "Restore into a new folder…",
        "ui-modals",
    ),
    entry(
        "ui-modals-backup-restore-new-hint",
        "Restores the backup into a new folder you choose.",
        "ui-modals",
    ),
    entry(
        "ui-modals-backup-restore-note",
        "It is restored into a new or empty folder; nothing existing is overwritten.",
        "ui-modals",
    ),
    entry("ui-modals-body", "Body", "ui-modals"),
    entry("ui-modals-browse", "Browse…", "ui-modals"),
    entry(
        "ui-modals-browse-hint",
        "Opens a dialog to pick a file or folder.",
        "ui-modals",
    ),
    entry("ui-modals-choose-file", "Choose file…", "ui-modals"),
    entry(
        "ui-modals-choose-file-hint",
        "Opens a dialog to pick a file.",
        "ui-modals",
    ),
    entry("ui-modals-choose-folder", "Choose folder…", "ui-modals"),
    entry(
        "ui-modals-choose-folder-hint",
        "Opens a dialog to pick a folder.",
        "ui-modals",
    ),
    entry("ui-modals-close", "Close", "ui-modals"),
    entry(
        "ui-modals-close-no-change-hint",
        "Closes this without making the change.",
        "ui-modals",
    ),
];
