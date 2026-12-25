//! A note's "Extract / Sync cards" button and the panel that previews and runs the sync (STORY-0110).

use eframe::egui::{self, RichText};
use studyfrog_md::doc::Doc;
use studyfrog_md::inline_extract::{InlineKind, extract_inline};
use studyfrog_service::inline_sync::{SyncChange, SyncEntry, count_of};

use crate::editor::Editor;
use crate::msg::Msg;
use crate::recall_types::{ExtractPanel, RecallMsg};
use crate::state::State;
use crate::theme::palette_of;
use crate::view::games::{lang_text, lang_text_args, ui_text, ui_text_args};
use crate::view::kit;

/// Wraps a recall message as a message of the main view.
fn msg(m: RecallMsg) -> Msg {
    Msg::Recall(m)
}

/// The toolbar button of a note that has inline cards: "Extract / Sync N cards…".
pub fn button(e: &Editor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if !matches!(e.doc, Doc::Note(_)) {
        return;
    }
    let Some(body) = e.form.fields.first().map(|f| &f.text) else {
        return;
    };
    let n = extract_inline(body).len();
    if n == 0 {
        return;
    }
    let count = n.to_string();
    let label = ui_text_args("ui-editor-extract-button", &[("count", &count)]);
    let tip = ui_text("ui-editor-extract-button-hint");
    if ui.button(label).on_hover_text(tip).clicked() {
        out.push(msg(RecallMsg::ExtractPreview(e.uid, body.clone())));
    }
}

/// Draws one planned card or question with its change label, kind, front, back and the heading it sits under.
fn entry_row(entry: &SyncEntry, ui: &mut egui::Ui) {
    let p = palette_of(ui);
    ui.horizontal_wrapped(|ui| {
        let color = if entry.change != SyncChange::Unchanged {
            p.accent
        } else {
            p.text_weak
        };
        let word = match entry.change {
            SyncChange::New => "ui-editor-extract-change-new",
            SyncChange::Updated => "ui-editor-extract-change-updated",
            SyncChange::Unchanged => "ui-editor-extract-change-unchanged",
        };
        kit::pill(ui, &ui_text(word), color);
        let kind = ui_text(match entry.block.kind {
            InlineKind::Card => "ui-editor-extract-kind-card",
            InlineKind::Question => "ui-editor-extract-kind-question",
        });
        let f = ui_text_args(
            "ui-editor-extract-entry-front",
            &[("kind", &kind), ("front", &entry.block.front)],
        );
        ui.label(RichText::new(f).strong());
        ui.label(format!("- {}", entry.block.back));
        if let Some(h) = &entry.block.heading {
            ui.weak(ui_text_args(
                "ui-editor-extract-entry-heading",
                &[("heading", h)],
            ));
        }
    });
}

/// Draws the summary of planned changes for the note and the Sync cards button, which is enabled only when something would change.
fn summary(panel: &ExtractPanel, state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(plan) = &panel.plan else { return };
    let new = count_of(plan, SyncChange::New);
    let upd = count_of(plan, SyncChange::Updated);
    let same = count_of(plan, SyncChange::Unchanged);
    let (ns, us, ss) = (new.to_string(), upd.to_string(), same.to_string());
    let p = [
        ("new", &*ns),
        ("updated", &*us),
        ("unchanged", &*ss),
        ("folder", &plan.folder),
        ("title", &plan.title),
    ];
    ui.label(lang_text_args(&state.lang, "ui-editor-extract-summary", &p));
    for entry in &plan.entries {
        entry_row(entry, ui);
    }
    ui.add_space(4.0);
    let ready = new + upd > 0 && !panel.busy;
    let sync = ui.add_enabled_ui(ready, |ui| {
        kit::primary_button(ui, &lang_text(&state.lang, "ui-editor-extract-sync"))
            .on_hover_text(lang_text(&state.lang, "ui-editor-extract-sync-hint"))
    });
    if sync.inner.clicked() {
        out.push(msg(RecallMsg::ExtractSync));
    }
}

/// The panel under the toolbar while it is open for this note.
pub fn panel(state: &State, e: &Editor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let panel = &state.recall.extract;
    if panel.note != Some(e.uid) {
        return;
    }
    let lang = &state.lang;
    kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(RichText::new(lang_text(lang, "ui-editor-extract-title")).strong());
            if ui
                .small_button(lang_text(lang, "ui-editor-extract-close"))
                .on_hover_text(lang_text(lang, "ui-editor-extract-close-hint"))
                .clicked()
            {
                out.push(msg(RecallMsg::ExtractClose));
            }
        });
        if panel.busy {
            ui.weak(lang_text(lang, "ui-editor-extract-working"));
        }
        if let Some(why) = &panel.error {
            ui.colored_label(ui.visuals().error_fg_color, why);
        }
        if let Some((c, u)) = panel.done {
            let (cs, us) = (c.to_string(), u.to_string());
            ui.label(lang_text_args(
                lang,
                "ui-editor-extract-done",
                &[("created", &cs), ("updated", &us)],
            ));
            let undo = crate::library_bulk::BulkMsg::Undo;
            if state.library.undo.is_some()
                && ui
                    .button(lang_text(lang, "ui-editor-extract-undo"))
                    .on_hover_text(lang_text(lang, "ui-editor-extract-undo-hint"))
                    .clicked()
            {
                out.push(Msg::Library(crate::library_ui::LibraryMsg::Bulk(undo)));
            }
        }
        summary(panel, state, ui, out);
    });
}
