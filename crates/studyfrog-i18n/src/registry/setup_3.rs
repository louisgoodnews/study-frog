//! The `setup` entries of the key registry, part 3 (TASK-0373). Generated from `locales/en`.

use super::{KeyEntry, entry};

/// Registry entries of the `setup` area, part 3.
pub const SETUP_3: &[KeyEntry] = &[
    entry("setup-header-kicker", "Rehearse", "setup"),
    entry("setup-what-title", "What do you want to rehearse?", "setup"),
    entry(
        "setup-what-hint",
        "Pick stacks, or leave all unticked for everything.",
        "setup",
    ),
    entry("setup-how-title", "How do you want to rehearse?", "setup"),
    entry(
        "setup-how-hint",
        "Start from a preset, then adjust.",
        "setup",
    ),
    entry("setup-review-title", "Ready?", "setup"),
    entry(
        "setup-review-hint",
        "Check your choices, then begin.",
        "setup",
    ),
    entry(
        "setup-run-open-note",
        "A rehearsal run is open. It resumes when you close this game.",
        "setup",
    ),
    entry("setup-memory-timing-label", "Memory game timing", "setup"),
    entry("setup-step-count", "Step { $step } of 3", "setup"),
    entry("setup-back-button", "Back", "setup"),
    entry(
        "setup-back-hint",
        "Goes back to the previous step.",
        "setup",
    ),
    entry("setup-mock-exam-button", "Mock exam", "setup"),
    entry(
        "setup-mock-exam-hint",
        "Makes an exam of about ten questions from the notes of the stack ticked under Stacks, or else the stack you have open.",
        "setup",
    ),
    entry("setup-mock-pdf-button", "Mock exam from a PDF", "setup"),
    entry(
        "setup-mock-pdf-hint",
        "Makes an exam of about ten questions from the text of a lecture PDF in the vault (its slides), after you choose the PDF.",
        "setup",
    ),
    entry("setup-learn-button", "Learn modes", "setup"),
    entry(
        "setup-learn-hint",
        "Builds or edits a learn mode: a graph of steps that a practice-only run follows.",
        "setup",
    ),
    entry("setup-math-button", "Math drill", "setup"),
    entry(
        "setup-math-hint",
        "Opens a math drill: a standard-error problem with working rows, a keypad and the full solution.",
        "setup",
    ),
    entry("setup-case-button", "Case study", "setup"),
    entry(
        "setup-case-hint",
        "Opens the case studies of the stack ticked under Stacks, or else the stack you have open: a decision, and a justification checked against a rubric.",
        "setup",
    ),
    entry("setup-memory-button", "Memory game", "setup"),
    entry(
        "setup-memory-hint",
        "Plays a memory game with the cards of the stack ticked under Stacks, or else the stack you have open, with the timing chosen beside it.",
        "setup",
    ),
    entry("setup-next-configure-button", "Next: configure", "setup"),
    entry(
        "setup-next-configure-hint",
        "Goes on to the configuration step.",
        "setup",
    ),
];
