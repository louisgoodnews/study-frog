use super::*;
use crate::view::games::ui_text;

/// One change the user made to the list this frame.
pub(in super::super) enum Act {
    Text(usize, String),
    Mark(usize),
    Remove(usize),
    Add,
}

/// Pushes an editor edit onto the output.
pub(in super::super) fn edit(out: &mut Vec<Msg>, action: EditAction) {
    out.push(Msg::Editor(MsgEditor::Edit(action)));
}

/// The egui memory key for one of the panel's states, per item.
pub(in super::super) fn key(e: &Editor, what: &str) -> egui::Id {
    egui::Id::unique(("choice-editor", e.path.as_str(), what))
}

/// The answer type buttons: switching to open text asks first, because it removes the option lines.
pub(in super::super) fn type_switch(
    e: &Editor,
    rows: &[Row],
    prompt: &str,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let stated = e.form.answer_type;
    let confirm_id = key(e, "confirm-open");
    let asking = ui.data(|d| d.get_temp::<bool>(confirm_id)).unwrap_or(false);
    ui.horizontal_wrapped(|ui| {
        for kind in [AnswerType::Single, AnswerType::Multiple, AnswerType::Open] {
            let hover = if kind == AnswerType::Open {
                ui_text("ui-editor-choice-type-open-hint")
            } else if agrees(kind, rows) {
                ui_text("ui-editor-choice-type-valid-hint")
            } else {
                ui_text("ui-editor-choice-type-invalid-hint")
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
        ui.label(ui_text("ui-editor-choice-open-confirm-prompt"));
        ui.horizontal(|ui| {
            if ui
                .button(ui_text("ui-editor-choice-open-confirm"))
                .on_hover_text(ui_text("ui-editor-choice-open-confirm-hint"))
                .clicked()
            {
                studyfrog_logging::info!("answer type changed to open text");
                edit(out, EditAction::Field(0, open_text_body(prompt)));
                edit(out, EditAction::AnswerType(AnswerType::Open));
                ui.data_mut(|d| d.insert_temp(confirm_id, false));
            }
            if ui
                .button(ui_text("ui-editor-choice-open-keep"))
                .on_hover_text(ui_text("ui-editor-choice-open-keep-hint"))
                .clicked()
            {
                ui.data_mut(|d| d.insert_temp(confirm_id, false));
            }
        });
    }
}

/// One option: its text, the correct/wrong switch and the remove button.
pub(in super::super) fn option_row(ui: &mut egui::Ui, i: usize, row: &Row, acts: &mut Vec<Act>) {
    let p = palette_of(ui);
    ui.horizontal(|ui| {
        let mut text = row.text.clone();
        let field = TextEdit::singleline(&mut text)
            .hint_text(ui_text("ui-editor-choice-option-hint"))
            .desired_width(220.0);
        if ui.add(field).changed() {
            acts.push(Act::Text(i, text));
        }
        let (label, color, hover) = if row.correct {
            (
                ui_text("ui-editor-choice-option-correct"),
                p.success,
                ui_text("ui-editor-choice-option-correct-hint"),
            )
        } else {
            (
                ui_text("ui-editor-choice-option-wrong"),
                p.text_weak,
                ui_text("ui-editor-choice-option-wrong-hint"),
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
            .small_button(ui_text("ui-editor-choice-option-remove"))
            .on_hover_text(ui_text("ui-editor-choice-option-remove-hint"))
            .clicked()
        {
            acts.push(Act::Remove(i));
        }
    });
}
