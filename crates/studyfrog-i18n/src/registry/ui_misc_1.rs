//! The `ui-misc` entries of the key registry, part 1 (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-misc` area (part 1).
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-misc-read-stop-hint",
        "Stops the read-aloud voice now and drops any audio still queued.",
        "ui-misc",
    ),
    entry("ui-misc-read-stop", "Stop reading", "ui-misc"),
    entry("ui-misc-read-start", "Read aloud", "ui-misc"),
    entry(
        "ui-misc-read-start-hint",
        "Reads the English text aloud on this computer. Nothing is sent or saved.",
        "ui-misc",
    ),
    entry("ui-misc-status-open", "Open", "ui-misc"),
    entry(
        "ui-misc-status-open-hint",
        "Opens the item this notice is about.",
        "ui-misc",
    ),
    entry("ui-misc-status-dismiss", "Dismiss", "ui-misc"),
    entry(
        "ui-misc-status-dismiss-hint",
        "Hides this message.",
        "ui-misc",
    ),
    entry("ui-misc-status-no-vault", "No vault open", "ui-misc"),
    entry(
        "ui-misc-status-vault-counts",
        "{ $stacks } stacks · { $items } items",
        "ui-misc",
    ),
    entry("ui-misc-burger-hint", "Navigation menu (Alt+M)", "ui-misc"),
    entry("ui-misc-burger-title", "Quick Navigation", "ui-misc"),
    entry("ui-misc-close-glyph", "×", "ui-misc"),
    entry("ui-misc-close-hint", "Closes this.", "ui-misc"),
    entry(
        "ui-misc-console-hint",
        "Type a control command (e.g., `query type = card`, `state`, `logs`, `help`)",
        "ui-misc",
    ),
    entry(
        "ui-misc-console-desc",
        "Execute control commands or develop automated FrogScript pipelines with reactive triggers and dedicated stdout/stderr streams.",
        "ui-misc",
    ),
    entry("ui-misc-console-input-a11y", "Console command", "ui-misc"),
    entry("ui-misc-studio-new-tab", "+ Tab", "ui-misc"),
    entry("ui-misc-studio-new-tab-hint", "Opens a new tab.", "ui-misc"),
    entry("ui-misc-studio-run", "Run FrogScript", "ui-misc"),
    entry(
        "ui-misc-studio-run-hint",
        "Runs the script in the active tab.",
        "ui-misc",
    ),
    entry("ui-misc-studio-save", "Save", "ui-misc"),
    entry(
        "ui-misc-studio-save-hint",
        "Saves the script in the active tab.",
        "ui-misc",
    ),
    entry("ui-misc-studio-hide-ref", "Hide reference", "ui-misc"),
    entry("ui-misc-studio-show-ref", "Reference", "ui-misc"),
    entry(
        "ui-misc-studio-ref-hint",
        "The FrogScript reference: syntax, operators, control flow, built-in functions and vault objects",
        "ui-misc",
    ),
    entry(
        "ui-misc-code-complete-label",
        "Complete (Tab accepts, Up/Down choose, Esc hides):",
        "ui-misc",
    ),
    entry(
        "ui-misc-code-complete-hint",
        "Puts this name in place of the word before the cursor.",
        "ui-misc",
    ),
    entry("ui-misc-console-title", "Console", "ui-misc"),
    entry("ui-misc-console-run", "Run Command", "ui-misc"),
    entry(
        "ui-misc-console-run-hint",
        "Runs the command you typed.",
        "ui-misc",
    ),
    entry(
        "ui-misc-console-hide-studio",
        "Hide ScriptStudio",
        "ui-misc",
    ),
    entry(
        "ui-misc-console-show-studio",
        "ScriptStudio Editor",
        "ui-misc",
    ),
    entry(
        "ui-misc-console-studio-hint",
        "Shows or hides the ScriptStudio editor.",
        "ui-misc",
    ),
    entry("ui-misc-jobs-runs", "{ $name } runs { $script }", "ui-misc"),
    entry("ui-misc-jobs-schedule", "Schedule", "ui-misc"),
];
