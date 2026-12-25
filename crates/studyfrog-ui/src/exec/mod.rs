//! Performing effects. No egui here: the runtime thread and the tests both call [`execute`].
//! The use cases themselves live in `studyfrog-service`; this only turns results into messages.
use crate::effect::{Effect, EffectAssistant};
use crate::msg::Msg;

use std::path::PathBuf;

use studyfrog_ext::types::Registry;
use studyfrog_service::session::VaultSession;
use studyfrog_slm::models::Opened;

pub mod console;
pub mod pdf_ink;

use crate::host::{FilePicker, FolderPicker};

use crate::{exec_agent, exec_doc, exec_pdf, exec_plan, exec_run};

mod match_run;
mod vault_ops;
use match_run::run_match;
use vault_ops::{open, preview, save_settings, search};

/// Executor state: where per-user settings live and which vault is open.
pub struct Worker {
    /// Directory holding `app.toml`; `None` when no home directory is known.
    pub config_dir: Option<PathBuf>,
    /// The folder above all profiles (`None` when no home directory is known).
    pub root_config: Option<PathBuf>,
    /// The open vault.
    pub session: Option<VaultSession>,
    /// Where language models are installed; `None` means word matching only.
    pub models_dir: Option<PathBuf>,
    /// The answer-comparison runtime, opened on first use, and why it is not the semantic one.
    pub slm: Option<Opened>,
    /// How to open the semantic runtime; `None` for a build without one.
    pub loader: Option<studyfrog_slm::models::Loader>,
    /// How to open the handwriting recogniser, if the host has one (STORY-0267).
    pub recogniser: Option<crate::host::RecogniserOpener>,
    /// The approved model's check, kept for the app session; any refusal clears it (DEC-0103).
    pub verified_model: Option<studyfrog_slm::verified::VerifiedRecord>,
    /// The native folder dialog, if the host has one.
    pub folder_picker: Option<FolderPicker>,
    /// The native file dialog, if the host has one.
    pub file_picker: Option<FilePicker>,
    /// The importers and card types extensions registered.
    pub registry: Registry,
    /// Sends the AI agent's requests.
    pub transport: Option<studyfrog_agent::provider::Transport>,
    /// Fetches the local Ollama status (GET, local address only).
    pub get: Option<studyfrog_agent::provider::HttpGet>,
    /// Where the agent logs its calls (never their content).
    pub state_dir: Option<PathBuf>,
    /// The PDF read last (vault-relative path and bytes), kept for the page requests that follow.
    pub pdf_bytes: Option<(String, studyfrog_pdf::PdfBytes)>,
    /// Shows a folder in the system's file manager, if the host can.
    pub opener: Option<crate::host::Opener>,
    /// The setup wizard's model download, if the host provides one (STORY-0212).
    pub model_host: Option<crate::host::ModelHost>,
}

pub use crate::exec_worker::{worker_new, worker_with_host};

mod areas;
mod bio;
mod classroom;
mod classroom_saved;
mod exam_sched;
mod games;
mod mock;
mod wizard;

/// Perform one effect and report what happened. `now_ns` is the current Unix time in nanoseconds.
pub fn execute(w: &mut Worker, effect: Effect, now_ns: i64) -> Vec<Msg> {
    let msg = match effect {
        Effect::Vault(e) => return areas::vault(w, e, now_ns),
        Effect::Backup(e) => return areas::backup(w, e, now_ns),
        Effect::Trash(e) => return crate::exec_trash::execute(w, e, now_ns),
        Effect::Import(e) => return areas::import(w, e, now_ns),
        Effect::Browse(e) => return areas::browse(w, e, now_ns),
        Effect::Editor(e) => return areas::editor(w, e, now_ns),
        Effect::Rehearsal(e) => return areas::rehearsal(w, e, now_ns),
        Effect::Planner(e) => return areas::planner(w, e, now_ns),
        Effect::Reports(e) => return areas::reports(w, e, now_ns),
        Effect::Library(e) => crate::exec_library::run(w, e, now_ns),
        Effect::StackMark(e) => return crate::exec_mark::execute(w, e, now_ns),
        Effect::Folders(e) => return crate::exec_folders::execute(w, e, now_ns),
        Effect::Notifications(op) => return crate::exec_items::notifications(w, op, now_ns),
        Effect::Answer(answer) => exec_run::answer(w, answer, now_ns),
        Effect::MockExam(e) => mock::run(w, e, now_ns),
        Effect::Learn(e) => crate::exec_learn::run(w, e, now_ns),
        Effect::Console(e) => console::run(w, e, now_ns),
        Effect::LoadHomework => return crate::exec_homework::load(w, now_ns),
        Effect::Homework(e) => crate::exec_homework::execute(w, e, now_ns),
        Effect::Reviews(e) => exec_plan::reviews_effect(w, e, now_ns),
        Effect::Help(e) => crate::exec_help::run(w, e),
        Effect::Prompts(e) => crate::exec_prompts::run(w, e),
        Effect::PromptFile(e) => crate::exec_prompts::run_file(w, e),
        Effect::Diary(e) => return crate::exec_diary::execute(w, e, now_ns),
        Effect::Agent(e) => crate::exec_mcp::run(w, e, now_ns),
        Effect::Classroom(e) => classroom::run(w, e, now_ns),
        Effect::Wizard(e) => return wizard::run(w, e),
        e @ (Effect::Assistant(EffectAssistant::LoadAgent)
        | Effect::Assistant(EffectAssistant::SaveConnection { .. })
        | Effect::Assistant(EffectAssistant::PrepareWiki { .. })
        | Effect::Assistant(EffectAssistant::AgentChat { .. })
        | Effect::Assistant(EffectAssistant::ApplyChanges(_))
        | Effect::Assistant(EffectAssistant::PrepareExam { .. })
        | Effect::Assistant(EffectAssistant::RecordExam(_))
        | Effect::Assistant(EffectAssistant::BuildProgress)) => exec_agent::run(w, e, now_ns),
        Effect::Pdf(e) => exec_pdf::run(w, e, now_ns),
        Effect::RehearsalEdit(crate::rehearsal_edit::RehearsalEditEffect::Load(uid)) => {
            exec_doc::load_rehearsal_doc_msg(w, uid)
        }
        Effect::RehearsalEdit(crate::rehearsal_edit::RehearsalEditEffect::Save(
            uid,
            path,
            doc,
            hash,
        )) => exec_doc::save_rehearsal_doc_msg(w, uid, &path, &doc, hash, now_ns),
        Effect::RehearsalEdit(crate::rehearsal_edit::RehearsalEditEffect::AppendComment(
            uid,
            comment,
        )) => exec_doc::append_rehearsal_comment_msg(w, uid, comment, now_ns),
        Effect::Exam(e) => crate::exec_exam::execute(w, e, now_ns),
        Effect::Match(e) => run_match(w, e, now_ns),
        Effect::Canvas(e) => return crate::exec_canvas::run(w, e, now_ns),
    };
    vec![msg]
}
