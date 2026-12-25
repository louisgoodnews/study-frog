//! The key registry: every key, its English text and the area it belongs to. Tests check it against the English
//! catalogue. The table is joined at compile time from one part per file, so each part stays under the line limit.

mod achievements;
mod agent;
mod convert;
mod graph_canvas;
mod graph_edit;
mod graph_run;
mod graph_undo;
mod hint;
mod home;
mod more;
mod picture;
mod picture_edit;
mod prompt_file;
mod prompt_graph;
mod report_hint;
mod setup;
mod setup_2;
mod setup_3;
mod setup_4;
mod setup_5;
mod setup_6;
mod shell;
mod speech;
mod speech_choice;
mod speech_ptt;
mod trash;
mod welcome;
mod wizard;
mod wizard_2;
mod wizard_3;

/// One translatable message: its key, the English text and the screen area that owns it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyEntry {
    /// The Fluent message id, for example `common-ok`.
    pub key: &'static str,
    /// The English text, which must equal the value in `locales/en/`.
    pub english: &'static str,
    /// The area (the key's first word), for example `common`.
    pub area: &'static str,
}

/// Build one registry entry; a `const` function so the parts can be written as plain lists.
pub const fn entry(key: &'static str, english: &'static str, area: &'static str) -> KeyEntry {
    KeyEntry { key, english, area }
}

/// The entries of the `common` area.
const COMMON: &[KeyEntry] = &[
    entry("app-name", "StudyFrog", "common"),
    entry("common-ok", "OK", "common"),
    entry("common-cancel", "Cancel", "common"),
    entry("common-greeting", "Hello, { $name }!", "common"),
    entry("common-hint-label", "Hint (optional, Markdown)", "common"),
    entry("settings-language-title", "Language", "common"),
    entry(
        "settings-language-auto",
        "Follow the system language",
        "common",
    ),
];

/// The number of entries in all the parts.
const TOTAL: usize = COMMON.len()
    + home::HOME.len()
    + setup::SETUP.len()
    + setup_2::SETUP_2.len()
    + setup_3::SETUP_3.len()
    + setup_4::SETUP_4.len()
    + setup_5::SETUP_5.len()
    + setup_6::SETUP_6.len()
    + shell::SHELL.len()
    + wizard::WIZARD.len()
    + wizard_2::WIZARD_2.len()
    + wizard_3::WIZARD_3.len()
    + achievements::ACHIEVEMENTS.len()
    + convert::CONVERT.len()
    + welcome::WELCOME.len()
    + agent::AGENT.len()
    + trash::TRASH.len()
    + hint::HINT.len()
    + report_hint::REPORT_HINT.len()
    + speech::SPEECH.len()
    + speech_choice::SPEECH_CHOICE.len()
    + speech_ptt::SPEECH_PTT.len()
    + picture::PICTURE.len()
    + picture_edit::PICTURE_EDIT.len()
    + prompt_graph::PROMPT_GRAPH.len()
    + graph_run::GRAPH_RUN.len()
    + graph_canvas::GRAPH_CANVAS.len()
    + graph_edit::GRAPH_EDIT.len()
    + prompt_file::PROMPT_FILE.len()
    + graph_undo::GRAPH_UNDO.len()
    + more::ENTRIES.len();

/// Every key of the English catalogue.
pub const KEYS: &[KeyEntry] = &join::<TOTAL>(&[
    COMMON,
    home::HOME,
    setup::SETUP,
    setup_2::SETUP_2,
    setup_3::SETUP_3,
    setup_4::SETUP_4,
    setup_5::SETUP_5,
    setup_6::SETUP_6,
    shell::SHELL,
    wizard::WIZARD,
    wizard_2::WIZARD_2,
    wizard_3::WIZARD_3,
    achievements::ACHIEVEMENTS,
    convert::CONVERT,
    welcome::WELCOME,
    agent::AGENT,
    trash::TRASH,
    hint::HINT,
    report_hint::REPORT_HINT,
    speech::SPEECH,
    speech_choice::SPEECH_CHOICE,
    speech_ptt::SPEECH_PTT,
    graph_run::GRAPH_RUN,
    picture::PICTURE,
    picture_edit::PICTURE_EDIT,
    prompt_graph::PROMPT_GRAPH,
    graph_canvas::GRAPH_CANVAS,
    graph_edit::GRAPH_EDIT,
    prompt_file::PROMPT_FILE,
    graph_undo::GRAPH_UNDO,
    more::ENTRIES,
]);

/// The parts one after another, in a table of `N` entries. Runs at compile time.
pub(crate) const fn join<const N: usize>(parts: &[&[KeyEntry]]) -> [KeyEntry; N] {
    let mut out = [entry("", "", ""); N];
    let mut at = 0;
    let mut part = 0;
    while part < parts.len() {
        let mut i = 0;
        while i < parts[part].len() {
            out[at] = parts[part][i];
            at += 1;
            i += 1;
        }
        part += 1;
    }
    out
}
