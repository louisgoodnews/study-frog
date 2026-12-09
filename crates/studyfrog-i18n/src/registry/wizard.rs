//! The `wizard` entries of the key registry, part 1 (TASK-0373). Generated from `locales/en`.

use super::{KeyEntry, entry};

/// Registry entries of the `wizard` area, part 1.
pub const WIZARD: &[KeyEntry] = &[
    entry(
        "wizard-ollama-check-first",
        "The check of this computer runs first; the suggested model is known after it.",
        "wizard",
    ),
    entry(
        "wizard-ollama-suggested",
        "Suggested model: { $name }",
        "wizard",
    ),
    entry(
        "wizard-ollama-source",
        "Size: { $size }. Source: the Ollama service at { $address } on this computer, which pulls the model from the Ollama model library ({ $host }).",
        "wizard",
    ),
    entry(
        "wizard-ollama-digest-note",
        "Ollama checks each downloaded file against its digest; the wizard does not check Ollama models itself.",
        "wizard",
    ),
    entry(
        "wizard-ollama-pulling",
        "Downloading through Ollama. Ollama reports progress only when the download has finished, so this can take a long time.",
        "wizard",
    ),
    entry("wizard-ollama-download-button", "Download", "wizard"),
    entry(
        "wizard-ollama-download-hint",
        "Starts the download through the local Ollama service. Nothing is contacted before this click.",
        "wizard",
    ),
    entry(
        "wizard-ollama-no-pick",
        "No suggested model that is not installed yet fits this computer's free memory, or that memory is not known. Nothing is downloaded.",
        "wizard",
    ),
    entry(
        "wizard-ollama-no-answer",
        "Ollama does not answer on this computer, so no model can be downloaded here. Start Ollama, then check again.",
        "wizard",
    ),
    entry("wizard-speech-heading", "Speech models", "wizard"),
    entry(
        "wizard-speech-note",
        "Optional. Nothing downloads until you click. Each file is checked against its SHA-256 digest before it is used.",
        "wizard",
    ),
    entry(
        "wizard-speech-source",
        "From { $host }. { $size } in { $files } files.",
        "wizard",
    ),
    entry("wizard-speech-licence", "Licence: { $licence }", "wizard"),
    entry(
        "wizard-speech-installed",
        "Installed in the models folder.",
        "wizard",
    ),
    entry("wizard-speech-download-button", "Download", "wizard"),
    entry(
        "wizard-speech-download-hint",
        "Starts the download. Nothing is contacted before this click.",
        "wizard",
    ),
    entry(
        "wizard-speech-other-running",
        "Another download is running.",
        "wizard",
    ),
    entry("wizard-headline-title", "Set up StudyFrog", "wizard"),
    entry(
        "wizard-headline-note",
        "Each step is optional. Skip any of them. Settings runs this setup again.",
        "wizard",
    ),
    entry("wizard-reopen-heading", "Setup", "wizard"),
    entry(
        "wizard-reopen-note",
        "Runs the setup again: local model, remote provider, MiniLM and a summary. A download starts only after its click.",
        "wizard",
    ),
    entry("wizard-reopen-button", "Run the setup again", "wizard"),
    entry(
        "wizard-reopen-hint",
        "Opens the setup steps on this screen. Nothing changes until you act on a step.",
        "wizard",
    ),
    entry(
        "wizard-stepper-current-hint",
        "The step on screen.",
        "wizard",
    ),
    entry("wizard-stepper-done-hint", "Already set up.", "wizard"),
    entry("wizard-stepper-skipped-hint", "Skipped earlier.", "wizard"),
];
