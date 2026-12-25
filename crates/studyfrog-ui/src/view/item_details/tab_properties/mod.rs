//! The Properties tab of the item details notebook: kind, tags, subjects, priority, difficulty,
//! status, PDF source link, and metadata timestamps.
mod chip;
mod parent_stack;
mod rows;
mod source;
mod subjects;

use crate::msg::MsgEditor;

use std::borrow::Cow;

use eframe::egui::{self, RichText};
use studyfrog_md::doc::Doc;

use crate::editor::Editor;
use crate::model::ui_language::{LangState, label, label_args};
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
fn kind_word<'a>(doc: &Doc, lang: &'a LangState) -> Cow<'a, str> {
    let key = match doc {
        Doc::Note(_) => "ui-items-props-kind-note",
        Doc::Card(_) => "ui-items-props-kind-card",
        Doc::Question(_) => "ui-items-props-kind-question",
        Doc::Stack(_) => "ui-items-props-kind-stack",
        Doc::Diary(_) => "ui-items-props-kind-diary",
    };
    label(lang, key)
}

/// The Properties tab content.
pub fn draw(state: &State, e: &Editor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    super::item_card(e, ui, |ui| {
        ui.set_width(ui.available_width());
        let p = palette_of(ui);
        let lang = &state.lang;
        ui.horizontal(|ui| {
            ui.label(label(lang, "ui-items-props-kind-label"));
            kit::pill(ui, &kind_word(&e.doc, lang), p.accent);
        });
        ui.horizontal(|ui| {
            ui.label(label(lang, "ui-items-props-key-label"));
            if studyfrog_md::extra::extra_value(&e.doc, "key").is_none() {
                ui.weak(label(lang, "ui-items-props-key-none"));
            }
            crate::view::editor::key_badge(e, ui);
        });
        let tags_label = label(lang, "ui-items-props-tags-label");
        if let Some(t) = text_field(ui, &tags_label, &e.form.tags, "", 1) {
            out.push(Msg::Editor(MsgEditor::Edit(EditAction::Tags(t))));
        }
        parent_stack_row(state, e, ui, out);
        subject_rows(state, e, ui, out);
        priority_row(lang, e, ui, out);
        if !matches!(e.doc, Doc::Stack(_)) {
            difficulty_row(lang, e, ui, out);
        }
        status_row(state, e, ui, out);
        if !matches!(e.doc, Doc::Diary(_)) {
            super::color_row::draw(e, ui, out);
        }
        source_link(lang, e, ui, out);
        let meta = studyfrog_md::doc::doc_meta(&e.doc);
        for (key, at) in [
            ("ui-items-props-created", meta.created),
            ("ui-items-props-updated", meta.updated),
        ] {
            if let Some(ms) = at.and_then(studyfrog_md::rfc3339::format_rfc3339) {
                let text = label_args(lang, key, &[("date", &ms[..10])]);
                ui.label(RichText::new(text).color(p.text_weak));
            }
        }
    });
}
