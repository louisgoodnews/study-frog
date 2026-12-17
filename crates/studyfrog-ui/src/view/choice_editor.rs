//! The option list of a choice question in the item editor (STORY-0224). It is a view of the Markdown prompt: each
//! change is written back through the editor's field save, and the answer type through the front matter. A change
//! that would leave the options disagreeing with the answer type is refused, and the editor says so.
mod rest;
pub use rest::*;

use eframe::egui::{self, RichText, TextEdit};

use crate::editor::Editor;
use crate::msg::{EditAction, Msg, MsgEditor};
use crate::theme::palette_of;
use crate::view::choice_body::{
    AnswerType, Row, agrees, answer_type_label, block_of, open_text_body, refusal, render, rows_of,
};

/// One change the user made to the list this frame.
enum Act {
    Text(usize, String),
    Mark(usize),
    Remove(usize),
    Add,
}

/// Pushes an editor edit onto the output.
fn edit(out: &mut Vec<Msg>, action: EditAction) {
    out.push(Msg::Editor(MsgEditor::Edit(action)));
}

/// The egui memory key for one of the panel's states, per item.
fn key(e: &Editor, what: &str) -> egui::Id {
    egui::Id::unique(("choice-editor", e.path.as_str(), what))
}

/// The answer type buttons: switching to open text asks first, because it removes the option lines.
fn type_switch(e: &Editor, rows: &[Row], prompt: &str, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let stated = e.form.answer_type;
    let confirm_id = key(e, "confirm-open");
    let asking = ui.data(|d| d.get_temp::<bool>(confirm_id)).unwrap_or(false);
    ui.horizontal_wrapped(|ui| {
        for kind in [AnswerType::Single, AnswerType::Multiple, AnswerType::Open] {
            let hover = if kind == AnswerType::Open {
                "Removes the option lines and makes this an open-text question, after a confirmation."
            } else if agrees(kind, rows) {
                "Changes the answer type. The options already agree with it."
            } else {
                "The options do not agree with this type yet; the change is refused until they do."
            };
            if ui
                .selectable_label(stated == kind, answer_type_label(kind))
                .on_hover_text(hover)
                .clicked()
            {
                if kind == AnswerType::Open {
                    ui.data_mut(|d| d.insert_temp(confirm_id, true));
                } else if agrees(kind, rows) {
                    edit(out, EditAction::AnswerType(kind));
                } else {
                    ui.data_mut(|d| d.insert_temp(key(e, "notice"), refusal(kind).to_owned()));
                }
            }
        }
    });
    if asking {
        ui.add_space(4.0);
        ui.label("Removing the option lines makes this an open-text question. Continue?");
        ui.horizontal(|ui| {
            if ui
                .button("Make open text")
                .on_hover_text("Removes the option lines and keeps the prompt.")
                .clicked()
            {
                studyfrog_logging::info!("answer type changed to open text");
                edit(out, EditAction::Field(0, open_text_body(prompt)));
                edit(out, EditAction::AnswerType(AnswerType::Open));
                ui.data_mut(|d| d.insert_temp(confirm_id, false));
            }
            if ui
                .button("Keep options")
                .on_hover_text("Keeps the options as they are.")
                .clicked()
            {
                ui.data_mut(|d| d.insert_temp(confirm_id, false));
            }
        });
    }
}

/// One option: its text, the correct/wrong switch and the remove button.
fn option_row(ui: &mut egui::Ui, i: usize, row: &Row, acts: &mut Vec<Act>) {
    let p = palette_of(ui);
    ui.horizontal(|ui| {
        let mut text = row.text.clone();
        let field = TextEdit::singleline(&mut text)
            .hint_text("Option text")
            .desired_width(220.0);
        if ui.add(field).changed() {
            acts.push(Act::Text(i, text));
        }
        let (label, color, hover) = if row.correct {
            (
                "Correct",
                p.success,
                "Counts as a correct answer. Click to mark it wrong.",
            )
        } else {
            (
                "Wrong",
                p.text_weak,
                "Counts as a wrong answer. Click to mark it correct.",
            )
        };
        if ui
            .button(RichText::new(label).color(color))
            .on_hover_text(hover)
            .clicked()
        {
            acts.push(Act::Mark(i));
        }
        if ui
            .small_button("Remove")
            .on_hover_text("Removes this option from the item.")
            .clicked()
        {
            acts.push(Act::Remove(i));
        }
    });
}
