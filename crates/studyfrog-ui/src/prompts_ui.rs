//! The prompts for an AI (TASK-0206): copy one, save one as a Markdown file, or save them all into a folder. Copying
//! needs no connection to any assistant; the clipboard is the view's, the files are the worker's. Pure.

use studyfrog_service::prompts::{PROMPTS, PromptSource, prompt_of};
use studyfrog_service::prompts_meta::{PromptCategory, category_of};

use crate::effect::Effect;
use crate::model::ui_language::label_args;
use crate::state::{Notice, NoticeKind, State};

/// Which half of the Prompts screen shows: the library of prompts, or the Builder canvas of a prompt graph (DEC-0110 Q6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PromptsPart {
    /// The library of ready-made prompts, with the run section.
    #[default]
    Library,
    /// The prompt graph of the run section, on a read-only canvas.
    Builder,
}

/// What the Prompts tab shows: the category and the search, and the options picked in the prompts that have any.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PromptsView {
    /// Which half of the screen shows.
    pub part: PromptsPart,
    /// Only this category; `None` shows all.
    pub category: Option<PromptCategory>,
    /// Only prompts whose title or summary contains this text.
    pub query: String,
    /// The picked options as (parameter key, option index).
    pub picks: Vec<(String, usize)>,
}

/// The picks as the pairs the prompt functions take.
pub fn pick_refs(picks: &[(String, usize)]) -> Vec<(&str, usize)> {
    picks.iter().map(|(key, at)| (key.as_str(), *at)).collect()
}

/// The prompts the category and the search leave, in the order of the list.
pub fn visible_prompts(view: &PromptsView) -> Vec<&'static PromptSource> {
    let query = view.query.trim().to_lowercase();
    PROMPTS
        .iter()
        .filter(|s| view.category.is_none_or(|c| category_of(s.id) == c))
        .filter(|s| {
            let p = prompt_of(s);
            let category = studyfrog_service::prompts_meta::category_name(category_of(s.id));
            let hay = format!("{} {} {category}", p.title, p.summary).to_lowercase();
            query.is_empty() || hay.contains(&query)
        })
        .collect()
}

/// What the user did on the Prompts tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PromptsMsg {
    /// Save this prompt (its id) as a Markdown file in a folder to choose.
    Save(&'static str),
    /// Save every prompt into a folder to choose.
    SaveAll,
    /// Show only this category (`None`: all).
    Category(Option<PromptCategory>),
    /// The search box changed.
    Query(String),
    /// An option was picked: the parameter's key and the option's index.
    Pick(&'static str, usize),
    /// A step of running a prompt through the assistant.
    Run(crate::prompt_run::PromptRunMsg),
    /// Show the Library or the Builder.
    Part(PromptsPart),
    /// A change made on the Builder: add, move or connect (EPIC-095 slice 4).
    Edit(crate::prompt_edit::EditMsg),
    /// The files were written: the folder and the count, `None` when the folder dialog was cancelled, or why not.
    Saved(Result<Option<String>, String>),
}

/// What the worker is asked to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PromptsEffect {
    /// Ask for a folder and write the prompts with these ids into it, with these picked options.
    Export(Vec<&'static str>, Vec<(String, usize)>),
    /// Ask for a file to attach.
    Browse,
    /// Read this file to attach it.
    Read(String),
    /// Write the CSV of an answer to a file to import.
    WriteReply(String),
    /// Read this prompt graph file (TOML) to run it.
    ReadGraph(String),
}

/// Shows a notice of the given kind with the text and returns no effects.
fn say(state: &mut State, kind: NoticeKind, text: String) -> Vec<Effect> {
    state.notice = Some(Notice { kind, text });
    Vec::new()
}

/// Handle the Prompts tab. The run steps call the run module; every other message is applied by [`apply`].
pub fn update(state: &mut State, msg: PromptsMsg) -> Vec<Effect> {
    match msg {
        PromptsMsg::Run(m) => crate::prompt_run::update(state, m),
        PromptsMsg::Edit(m) => crate::prompt_edit::update(state, m),
        other => apply(state, other),
    }
}

/// Applies a message from the Prompts tab to the state and returns its effects.
fn apply(state: &mut State, msg: PromptsMsg) -> Vec<Effect> {
    match msg {
        PromptsMsg::Save(id) => {
            let picks = state.prompts_view.picks.clone();
            vec![Effect::Prompts(PromptsEffect::Export(vec![id], picks))]
        }
        PromptsMsg::SaveAll => {
            let ids = PROMPTS.iter().map(|p| p.id).collect();
            let picks = state.prompts_view.picks.clone();
            vec![Effect::Prompts(PromptsEffect::Export(ids, picks))]
        }
        PromptsMsg::Category(category) => {
            state.prompts_view.category = category;
            Vec::new()
        }
        PromptsMsg::Part(part) => {
            state.prompts_view.part = part;
            Vec::new()
        }
        PromptsMsg::Query(query) => {
            state.prompts_view.query = query;
            Vec::new()
        }
        PromptsMsg::Pick(key, at) => {
            let picks = &mut state.prompts_view.picks;
            picks.retain(|(k, _)| k != key);
            picks.push((key.to_owned(), at));
            Vec::new()
        }
        PromptsMsg::Run(_) | PromptsMsg::Edit(_) => Vec::new(), // handled by update, which calls the module
        PromptsMsg::Saved(Ok(Some(text))) => say(state, NoticeKind::Info, text),
        PromptsMsg::Saved(Ok(None)) => Vec::new(),
        PromptsMsg::Saved(Err(e)) => say(
            state,
            NoticeKind::Error,
            label_args(
                &state.lang,
                "ui-agent-prompts-save-failed",
                &[("error", &e)],
            ),
        ),
    }
}
