//! The `wizard` entries of the key registry, part 2 (TASK-0373). Generated from `locales/en`.

use super::{KeyEntry, entry};

/// Registry entries of the `wizard` area, part 2.
pub const WIZARD_2: &[KeyEntry] = &[
    entry("wizard-stepper-pending-hint", "Not set up yet.", "wizard"),
    entry("wizard-back-button", "Back", "wizard"),
    entry(
        "wizard-back-hint",
        "Goes to the step before this one.",
        "wizard",
    ),
    entry(
        "wizard-back-first-hint",
        "This is the first step.",
        "wizard",
    ),
    entry("wizard-skip-button", "Skip this step", "wizard"),
    entry(
        "wizard-skip-hint",
        "Leaves this step as it is. The summary lists it as skipped, and Settings runs it again.",
        "wizard",
    ),
    entry("wizard-finish-button", "Finish", "wizard"),
    entry("wizard-finish-hint", "Closes the setup.", "wizard"),
    entry("wizard-next-button", "Next", "wizard"),
    entry("wizard-next-hint", "Goes to the next step.", "wizard"),
    entry("wizard-step-vault", "Vault", "wizard"),
    entry("wizard-step-local-model", "Local model", "wizard"),
    entry("wizard-step-remote-provider", "Remote provider", "wizard"),
    entry("wizard-step-minilm", "MiniLM", "wizard"),
    entry("wizard-step-summary", "Summary", "wizard"),
    entry("wizard-summary-heading", "Summary", "wizard"),
    entry(
        "wizard-summary-note",
        "What is set up on this computer and what you skipped. Settings runs the setup again.",
        "wizard",
    ),
    entry("wizard-status-current", "Open now", "wizard"),
    entry("wizard-status-done", "Set up", "wizard"),
    entry("wizard-status-skipped", "Skipped", "wizard"),
    entry("wizard-status-pending", "Not set up", "wizard"),
    entry("wizard-local-heading", "Local model", "wizard"),
    entry(
        "wizard-local-note",
        "Ollama runs a language model on this computer. Nothing is downloaded, installed or started until you press one of its buttons, and the models run only here.",
        "wizard",
    ),
    entry(
        "wizard-local-suggested-heading",
        "Suggested model (optional)",
        "wizard",
    ),
    entry(
        "wizard-remote-heading",
        "Remote provider (optional)",
        "wizard",
    ),
    entry(
        "wizard-remote-warning",
        "Scored text leaves this computer when a remote provider is set up: the answers and questions you send to it go to that provider's servers.",
        "wizard",
    ),
];
