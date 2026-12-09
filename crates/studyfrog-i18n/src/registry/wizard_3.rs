//! The `wizard` entries of the key registry, part 3 (TASK-0373). Generated from `locales/en`.

use super::{KeyEntry, entry};

/// Registry entries of the `wizard` area, part 3.
pub const WIZARD_3: &[KeyEntry] = &[
    entry(
        "wizard-remote-off-note",
        "Off by default. A provider is added on the Assistant screen, and nothing is sent before you add one and ask it something.",
        "wizard",
    ),
    entry(
        "wizard-remote-open-button",
        "Open the Assistant's connections",
        "wizard",
    ),
    entry(
        "wizard-remote-open-hint",
        "Closes the setup and opens the Assistant screen, where a provider is added. Settings runs the setup again.",
        "wizard",
    ),
    entry("wizard-minilm-heading", "MiniLM embedding model", "wizard"),
    entry(
        "wizard-minilm-installed",
        "Installed in the models folder. Answers are compared by meaning; there is nothing to download.",
        "wizard",
    ),
    entry(
        "wizard-minilm-why",
        "Compares typed answers by meaning. Without it, answers are compared by their words.",
        "wizard",
    ),
    entry(
        "wizard-minilm-no-plan",
        "The download details are not available yet.",
        "wizard",
    ),
    entry(
        "wizard-minilm-plan",
        "From { $host }. { $size } in { $files } files. Each file is checked against its SHA-256 digest before it is used.",
        "wizard",
    ),
    entry("wizard-minilm-download-button", "Download", "wizard"),
    entry(
        "wizard-minilm-download-hint",
        "Starts the download. Nothing is contacted before this click.",
        "wizard",
    ),
    entry("wizard-file-line", "{ $name }: { $size }", "wizard"),
    entry(
        "wizard-download-progress",
        "Downloading. This can take a few minutes.",
        "wizard",
    ),
    entry(
        "wizard-download-failed",
        "The download failed: { $error }",
        "wizard",
    ),
    entry("wizard-download-retry-button", "Try again", "wizard"),
    entry(
        "wizard-download-action",
        "{ $action } ({ $size }, { $host })",
        "wizard",
    ),
    entry("wizard-size-megabytes", "{ $megabytes } MB", "wizard"),
    entry("wizard-size-unknown", "size not known", "wizard"),
    entry("wizard-size-about", "about { $size }", "wizard"),
];
