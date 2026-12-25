//! The active-recall workflows in the window (EPIC-035): routing their messages. Pure; edits the
//! owned state in place to keep the frames small.
use crate::msg::MsgBrowse;

use crate::effect::Effect;
use crate::library_bulk::LibraryEffect;
use crate::model::ui_language::{label, label_args};
use crate::recall_types::{RecallEffect, RecallMsg};
use crate::state::{Notice, NoticeKind, State};

/// The effect of a recall workflow.
pub fn effect(e: RecallEffect) -> Effect {
    Effect::Library(LibraryEffect::Recall(e))
}

/// Shows a notice of the given kind with the text.
pub(crate) fn notice(state: &mut State, kind: NoticeKind, text: String) {
    state.notice = Some(Notice { kind, text });
}

/// Shows an error notice formatted from a catalogue key with an `error` argument.
fn fail_err(state: &mut State, key: &str, e: &str) {
    let msg = label_args(&state.lang, key, &[("error", e)]);
    notice(state, NoticeKind::Error, msg);
}

/// Handle one message.
pub fn update(state: &mut State, msg: RecallMsg) -> Vec<Effect> {
    match msg {
        RecallMsg::ExtractPreview(note, body) => preview(state, note, body),
        RecallMsg::ExtractPlanned(r) => planned(state, r),
        RecallMsg::ExtractSync => sync(state),
        RecallMsg::ExtractSynced(r) => synced(state, r),
        RecallMsg::Focus(m) => crate::focus_ui::update(state, m),
        RecallMsg::Contrast(m) => crate::contrast::update(state, m),
        RecallMsg::OcclusionCard(folder, image) => occlusion_card(state, folder, image),
        RecallMsg::OcclusionMade(r) => occlusion_made(state, r),
        RecallMsg::ExtractClose => {
            state.recall.extract = Default::default();
            Vec::new()
        }
    }
}

/// Clears the extract panel, marks it busy for the note, and starts planning the extraction of the body.
fn preview(state: &mut State, note: studyfrog_core::uid::Uid, body: String) -> Vec<Effect> {
    let panel = &mut state.recall.extract;
    *panel = Default::default();
    panel.note = Some(note);
    panel.busy = true;
    vec![effect(RecallEffect::PlanExtract(note, body))]
}

/// Stores the sync plan for the current note, or the error when planning failed, and clears the busy flag.
fn planned(
    state: &mut State,
    r: Result<Box<studyfrog_service::inline_sync::SyncPlan>, String>,
) -> Vec<Effect> {
    let panel = &mut state.recall.extract;
    panel.busy = false;
    match r {
        Ok(plan) if Some(plan.note) == panel.note => panel.plan = Some(*plan),
        Ok(_) => {}
        Err(e) => panel.error = Some(e),
    }
    Vec::new()
}

/// Starts applying the stored sync plan when the panel is not busy.
fn sync(state: &mut State) -> Vec<Effect> {
    let panel = &mut state.recall.extract;
    match (&panel.plan, panel.busy) {
        (Some(plan), false) => {
            panel.busy = true;
            vec![effect(RecallEffect::ApplyExtract(Box::new(plan.clone())))]
        }
        _ => Vec::new(),
    }
}

/// Handles the outcome of a sync: on success it records the created and updated counts and reloads, on failure it shows the error.
fn synced(
    state: &mut State,
    r: Result<Box<studyfrog_service::inline_sync::SyncOutcome>, String>,
) -> Vec<Effect> {
    state.recall.extract.busy = false;
    match r {
        Ok(done) => {
            let done = *done;
            state.recall.extract.done = Some((done.created, done.updated));
            state.recall.extract.plan = None;
            state.vault = Some(done.info);
            state.library.undo = Some(done.undo);
            state.library.stale = true;
            let (created, updated) = (done.created.to_string(), done.updated.to_string());
            let text = label_args(
                &state.lang,
                "ui-editor-extract-synced-undo",
                &[("created", &created), ("updated", &updated)],
            );
            notice(state, NoticeKind::Info, text);
            crate::browse::reload(&state.browser.selection)
        }
        Err(e) => {
            state.recall.extract.error = Some(e.clone());
            fail_err(state, "ui-editor-extract-sync-failed", &e);
            Vec::new()
        }
    }
}

/// Starts creating an image-occlusion card in the folder for the image, or shows an error when no stack is chosen.
fn occlusion_card(state: &mut State, folder: String, image: String) -> Vec<Effect> {
    if folder.is_empty() {
        let text = label(&state.lang, "ui-editor-occlusion-need-stack").into_owned();
        notice(state, NoticeKind::Error, text);
        return Vec::new();
    }
    vec![effect(RecallEffect::CreateOcclusion(folder, image))]
}

/// The result of making an item: the updated vault info with the created item, or an error message.
type Made = Result<
    Box<(
        crate::state::VaultInfo,
        studyfrog_service::create_more::Created,
    )>,
    String,
>;

/// Handles the outcome of making an occlusion card: it stores the vault and reports success, then opens the new item when it has an id.
fn occlusion_made(state: &mut State, r: Made) -> Vec<Effect> {
    match r {
        Ok(made) => {
            let (info, created) = *made;
            state.vault = Some(info);
            let text = label_args(
                &state.lang,
                "ui-editor-occlusion-made",
                &[("title", &created.title)],
            );
            notice(state, NoticeKind::Info, text);
            if let Some(uid) = created.uid {
                state.replay = Some(Box::new(crate::msg::Msg::Browse(MsgBrowse::OpenItem(uid))));
            }
        }
        Err(e) => fail_err(state, "ui-editor-occlusion-make-failed", &e),
    }
    Vec::new()
}
