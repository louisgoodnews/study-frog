//! In-rehearsal quick card/item editing.
//! Pauses the run, loads document front-matter, and updates item content on save.
use crate::effect::EffectRehearsal;

use studyfrog_core::uid::Uid;
use studyfrog_md::doc::Doc;
use studyfrog_rehearsal::input::Action;
use studyfrog_service::create_more::NewKind;
use studyfrog_service::document::LoadedDoc;

use crate::effect::Effect;
use crate::modal::Modal;
use crate::state::{Notice, NoticeKind, State};

/// Data of the rehearsal edit modal dialog.
#[derive(Debug, Clone, PartialEq)]
pub struct EditCardModal {
    /// Item identifier.
    pub uid: Uid,
    /// Absolute or vault-relative path to source file.
    pub path: String,
    /// Content hash when loaded to detect external changes.
    pub hash: u64,
    /// Original loaded document.
    pub doc: Doc,
    /// Item kind (card, question, note).
    pub kind: NewKind,
    /// Item title.
    pub title: String,
    /// Front / prompt / body markdown text.
    pub text: String,
    /// Back / reference answer markdown text.
    pub answer: String,
    /// Comma-separated tag list.
    pub tags: String,
    /// Whether an asynchronous save operation is in flight.
    pub busy: bool,
    /// Error message from load or save, if any.
    pub error: Option<String>,
}

/// Messages of the in-rehearsal editor.
#[derive(Debug, Clone, PartialEq)]
pub enum RehearsalEditMsg {
    /// Request opening modal for the item.
    Open(Uid),
    /// Loaded document from disk.
    Loaded(Uid, Box<Result<LoadedDoc, String>>),
    /// Title changed.
    EditTitle(String),
    /// Front/prompt body changed.
    EditText(String),
    /// Back/answer body changed.
    EditAnswer(String),
    /// Tags string changed.
    EditTags(String),
    /// Trigger save operation.
    Save,
    /// Save completed.
    Saved(Result<Uid, String>),
    /// Close the modal without saving.
    Close,
    /// Toggle comments drawer during rehearsal (STORY-0140).
    ToggleComments,
    /// Draft comment text changed.
    DraftComment(String),
    /// Submit comment for an item.
    SubmitComment(Uid),
}

/// Side effects performed for in-rehearsal editing.
#[derive(Debug, Clone, PartialEq)]
pub enum RehearsalEditEffect {
    /// Read a document for editing.
    Load(Uid),
    /// Save edited document: (uid, path, doc, hash).
    Save(Uid, String, Box<Doc>, u64),
    /// Append a comment to an item on disk: (uid, comment).
    AppendComment(Uid, studyfrog_core::comment::ItemComment),
}

pub use crate::rehearsal_edit_doc::{apply_to_doc, from_loaded};

/// Handle messages for in-rehearsal quick card editing. Opening pauses the run first, which takes
/// the state by value; every other message is applied in place by [`apply`].
pub fn update(state: State, msg: RehearsalEditMsg) -> (State, Vec<Effect>) {
    match msg {
        RehearsalEditMsg::Open(uid) => open_edit(state, uid),
        other => {
            let mut state = state;
            let fx = apply(&mut state, other);
            (state, fx)
        }
    }
}

/// Applies a rehearsal edit message to the state and returns its effects. `Open` never reaches here:
/// [`update`] handles it, because it pauses the run by value first.
fn apply(state: &mut State, msg: RehearsalEditMsg) -> Vec<Effect> {
    match msg {
        RehearsalEditMsg::Open(_) => Vec::new(),
        RehearsalEditMsg::Loaded(uid, res) => {
            doc_loaded(state, uid, *res);
            Vec::new()
        }
        RehearsalEditMsg::EditTitle(t) => {
            with_modal(state, |m| m.title = t);
            Vec::new()
        }
        RehearsalEditMsg::EditText(t) => {
            with_modal(state, |m| m.text = t);
            Vec::new()
        }
        RehearsalEditMsg::EditAnswer(a) => {
            with_modal(state, |m| m.answer = a);
            Vec::new()
        }
        RehearsalEditMsg::EditTags(t) => {
            with_modal(state, |m| m.tags = t);
            Vec::new()
        }
        RehearsalEditMsg::Save => save_edit(state),
        RehearsalEditMsg::Saved(res) => edit_saved(state, res),
        RehearsalEditMsg::Close => {
            state.modal = None;
            Vec::new()
        }
        RehearsalEditMsg::ToggleComments => {
            if let Some(run) = &mut state.rehearse.run {
                run.show_comments = !run.show_comments;
            }
            Vec::new()
        }
        RehearsalEditMsg::DraftComment(t) => {
            if let Some(run) = &mut state.rehearse.run {
                run.comment_draft = t;
            }
            Vec::new()
        }
        RehearsalEditMsg::SubmitComment(uid) => submit_comment(state, uid),
    }
}

fn submit_comment(state: &mut State, uid: Uid) -> Vec<Effect> {
    let Some(run) = &mut state.rehearse.run else {
        return Vec::new();
    };
    let text = run.comment_draft.trim().to_owned();
    if text.is_empty() {
        return Vec::new();
    }
    run.comment_draft.clear();
    let now = (state.now * 1000.0) as i64;
    let cid = format!("c_{}", now);
    let author = state.profiles.list.current.clone();
    let comment = studyfrog_core::comment::new_comment(cid, author, now, text);
    if let Some(run) = &mut state.rehearse.run
        && let Some(c) = run.content.get_mut(&uid)
    {
        c.comments.push(comment.clone());
    }
    vec![Effect::RehearsalEdit(RehearsalEditEffect::AppendComment(
        uid, comment,
    ))]
}

/// Edits the open item dialog in place. A modal that is not an item dialog is dropped, as before.
fn with_modal(state: &mut State, f: impl FnOnce(&mut EditCardModal)) {
    if let Some(Modal::EditItem(mut m)) = state.modal.take() {
        f(&mut m);
        state.modal = Some(Modal::EditItem(m));
    }
}

fn open_edit(state: State, uid: Uid) -> (State, Vec<Effect>) {
    let running = state
        .rehearse
        .run
        .as_ref()
        .is_some_and(|r| r.session.run.state == studyfrog_core::run::RunState::Running);
    let (state, mut effects) = if running {
        crate::run_update::act(state, Action::Pause)
    } else {
        (state, Vec::new())
    };
    effects.push(Effect::RehearsalEdit(RehearsalEditEffect::Load(uid)));
    (state, effects)
}

fn doc_loaded(state: &mut State, uid: Uid, res: Result<LoadedDoc, String>) {
    match res {
        Ok(loaded) => {
            state.modal = Some(Modal::EditItem(Box::new(from_loaded(loaded, uid))));
        }
        Err(e) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Error,
                text: format!("Could not load card for editing: {e}"),
            });
        }
    }
}

fn save_edit(state: &mut State) -> Vec<Effect> {
    let Some(Modal::EditItem(m)) = state.modal.as_mut() else {
        return Vec::new();
    };
    if m.busy {
        return Vec::new();
    }
    if m.title.trim().is_empty() {
        m.error = Some("title cannot be empty".to_owned());
        return Vec::new();
    }
    m.busy = true;
    m.error = None;
    let doc = apply_to_doc(m);
    vec![Effect::RehearsalEdit(RehearsalEditEffect::Save(
        m.uid,
        m.path.clone(),
        Box::new(doc),
        m.hash,
    ))]
}

fn edit_saved(state: &mut State, res: Result<Uid, String>) -> Vec<Effect> {
    match res {
        Ok(uid) => {
            state.modal = None;
            state.notice = Some(Notice {
                kind: NoticeKind::Info,
                text: "Item updated".to_owned(),
            });
            vec![Effect::Rehearsal(EffectRehearsal::LoadItem(uid))]
        }
        Err(e) => {
            if let Some(Modal::EditItem(m)) = state.modal.as_mut() {
                m.busy = false;
                m.error = Some(e);
            }
            Vec::new()
        }
    }
}
