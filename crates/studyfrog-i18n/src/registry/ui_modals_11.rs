//! Part 11 of the `ui-modals` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-modals` area (part 11).
pub(super) const ENTRIES: &[KeyEntry] = &[
    entry("ui-modals-tutorial-done", "Done!", "ui-modals"),
    entry("ui-modals-tutorial-end", "End tutorial", "ui-modals"),
    entry(
        "ui-modals-tutorial-end-hint",
        "Ends the tutorial; it can be started again from Help.",
        "ui-modals",
    ),
    entry("ui-modals-tutorial-finish", "Finish", "ui-modals"),
    entry("ui-modals-tutorial-heading", "Tutorials", "ui-modals"),
    entry("ui-modals-tutorial-next", "Next step", "ui-modals"),
    entry(
        "ui-modals-tutorial-next-hint",
        "Goes on to the next step of the tour.",
        "ui-modals",
    ),
    entry(
        "ui-modals-tutorial-no-vault",
        "Open a vault to take a tutorial.",
        "ui-modals",
    ),
    entry(
        "ui-modals-tutorial-restart",
        "Restart \"First steps\"",
        "ui-modals",
    ),
    entry("ui-modals-tutorial-show", "Show me where", "ui-modals"),
    entry(
        "ui-modals-tutorial-show-hint",
        "Shows where in the document this comes from.",
        "ui-modals",
    ),
    entry(
        "ui-modals-tutorial-start",
        "Start \"First steps\"",
        "ui-modals",
    ),
    entry(
        "ui-modals-tutorial-start-hint",
        "A stack, a card, a rehearsal and the calendar, one step at a time.",
        "ui-modals",
    ),
    entry(
        "ui-modals-tutorial-step",
        "First steps · step { $step } of { $total }",
        "ui-modals",
    ),
    entry("ui-modals-unmark-changes", "What will change", "ui-modals"),
    entry(
        "ui-modals-unmark-confirm",
        "Make normal folder",
        "ui-modals",
    ),
    entry(
        "ui-modals-unmark-confirm-a11y",
        "Confirm making { $title } a normal folder",
        "ui-modals",
    ),
    entry(
        "ui-modals-unmark-confirm-hint",
        "Turns this stack back into a normal folder.",
        "ui-modals",
    ),
    entry(
        "ui-modals-unmark-goals",
        "• { $count } goal(s) defined in the stack file will be removed",
        "ui-modals",
    ),
    entry(
        "ui-modals-unmark-intro",
        "Turning this stack into a normal folder removes the stack mark (_stack.md). All files inside the folder will remain.",
        "ui-modals",
    ),
    entry(
        "ui-modals-unmark-items",
        "• { $count } item(s) in this folder will belong to { $target }",
        "ui-modals",
    ),
    entry(
        "ui-modals-unmark-refs",
        "• { $count } item(s) referencing this stack will have the reference removed",
        "ui-modals",
    ),
    entry(
        "ui-modals-unmark-settings-default",
        "• Default vault settings will be applied to items",
        "ui-modals",
    ),
    entry(
        "ui-modals-unmark-settings-removed",
        "• Stack settings in _stack.toml will be removed",
        "ui-modals",
    ),
    entry(
        "ui-modals-unmark-status",
        "• Stack status ({ $status }) will be removed",
        "ui-modals",
    ),
    entry(
        "ui-modals-unmark-subjects",
        "• Subjects ({ $subjects }) will be removed from the stack",
        "ui-modals",
    ),
    entry(
        "ui-modals-unmark-substacks",
        "• { $count } sub-stack(s) will remain as independent stacks",
        "ui-modals",
    ),
    entry(
        "ui-modals-unmark-title",
        "Make \"{ $title }\" a normal folder?",
        "ui-modals",
    ),
    entry(
        "ui-modals-vault-browse-hint",
        "Opens a dialog to pick a folder for the vault.",
        "ui-modals",
    ),
    entry("ui-modals-vault-folder", "Vault folder", "ui-modals"),
];
