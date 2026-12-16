//! The Properties tab of the item details notebook: kind, tags, subjects, priority, difficulty,
//! status, PDF source link, and metadata timestamps.
mod chip;
mod parent_stack;
mod rows;
mod source;
mod subjects;

use crate::msg::MsgEditor;

use eframe::egui::{self, RichText};
use studyfrog_md::doc::Doc;

use crate::editor::Editor;
use crate::msg::{EditAction, Msg};
use crate::state::State;
use crate::theme::palette_of;
use crate::view::kit;
use crate::view::widgets::text_field;

use parent_stack::parent_stack_row;
use rows::{difficulty_row, priority_row, status_row};
use source::source_link;
use subjects::subject_rows;

/// The word the Kind row shows for an item: note, card, question, stack or diary.
fn kind_word(doc: &Doc) -> &'static str {
    match doc {
        Doc::Note(_) => "note",
        Doc::Card(_) => "card",
        Doc::Question(_) => "question",
        Doc::Stack(_) => "stack",
        Doc::Diary(_) => "diary",
    }
}

/// The Properties tab content.
pub fn draw(state: &State, e: &Editor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    super::item_card(e, ui, |ui| {
        ui.set_width(ui.available_width());
        let p = palette_of(ui);
        ui.horizontal(|ui| {
            ui.label("Kind");
            kit::pill(ui, kind_word(&e.doc), p.accent);
        });
        ui.horizontal(|ui| {
            ui.label("Key");
            if studyfrog_md::extra::extra_value(&e.doc, "key").is_none() {
                ui.weak("none yet (Library: Assign keys)");
            }
            crate::view::editor::key_badge(e, ui);
        });
        if let Some(t) = text_field(ui, "Tags (comma separated)", &e.form.tags, "", 1) {
            out.push(Msg::Editor(MsgEditor::Edit(EditAction::Tags(t))));
        }
        parent_stack_row(state, e, ui, out);
        subject_rows(state, e, ui, out);
        priority_row(e, ui, out);
        if !matches!(e.doc, Doc::Stack(_)) {
            difficulty_row(e, ui, out);
        }
        status_row(state, e, ui, out);
        if !matches!(e.doc, Doc::Diary(_)) {
            super::color_row::draw(e, ui, out);
        }
        source_link(e, ui, out);
        let meta = studyfrog_md::doc::doc_meta(&e.doc);
        for (word, at) in [("Created", meta.created), ("Updated", meta.updated)] {
            if let Some(ms) = at.and_then(studyfrog_md::rfc3339::format_rfc3339) {
                ui.label(RichText::new(format!("{word} {}", &ms[..10])).color(p.text_weak));
            }
        }
    });
}
