use super::*;
use crate::view::games::{ui_text, ui_text_args};

/// Applies the list's changes; a change that breaks the answer type is refused, a text change always applies.
pub(in super::super) fn apply(
    e: &Editor,
    block_prompt: &str,
    rows: &[Row],
    acts: Vec<Act>,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let mut next = rows.to_vec();
    let mut counts_changed = false;
    for act in acts {
        match act {
            Act::Text(i, text) => {
                if let Some(r) = next.get_mut(i) {
                    r.text = text;
                }
            }
            Act::Mark(i) => {
                if let Some(r) = next.get_mut(i) {
                    r.correct = !r.correct;
                    counts_changed = true;
                }
            }
            Act::Remove(i) => {
                if i < next.len() {
                    next.remove(i);
                    counts_changed = true;
                }
            }
            Act::Add => {
                // A placeholder, not an empty option: an option without text is not a choice the parser reads.
                let num = (next.len() + 1).to_string();
                next.push(Row {
                    text: ui_text_args("ui-editor-choice-option-placeholder", &[("number", &num)]),
                    correct: false,
                });
                counts_changed = true;
            }
        }
    }
    counts_changed.then(|| log_change(!agrees(e.form.answer_type, &next), next.len()));
    if counts_changed && !agrees(e.form.answer_type, &next) {
        ui.data_mut(|d| d.insert_temp(key(e, "notice"), refusal(e.form.answer_type).to_owned()));
        return;
    }
    ui.data_mut(|d| d.remove::<String>(key(e, "notice")));
    edit(out, EditAction::Field(0, render(block_prompt, &next)));
}

/// Logs a changed option count and whether the save was refused (kept out of `apply` for clippy).
pub(in super::super) fn log_change(refused: bool, options: usize) {
    studyfrog_logging::info!(refused, "option list changed to {options} options");
}

/// Draws the option list under the prompt when the prompt holds a choice.
pub fn panel(e: &Editor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(first) = e.form.fields.first() else {
        return;
    };
    let Some(block) = block_of(&first.text) else {
        return;
    };
    let rows = rows_of(&block);
    studyfrog_debugging::check(
        "ui.choice",
        rows.len() >= 2,
        "choice body has at least two options",
    );
    studyfrog_debugging::dump("ui.choice", "options", &rows);
    let stated = e.form.answer_type;
    let p = palette_of(ui);

    ui.add_space(6.0);
    ui.label(RichText::new(ui_text("ui-editor-choice-options-heading")).color(p.text_weak));
    type_switch(e, &rows, &first.text, ui, out);
    if stated != AnswerType::Open && !agrees(stated, &rows) {
        let hint = match stated {
            AnswerType::Single => ui_text("ui-editor-choice-hint-single"),
            _ => ui_text("ui-editor-choice-hint-multiple"),
        };
        ui.colored_label(
            p.warning,
            ui_text_args("ui-editor-choice-type-mismatch", &[("hint", &hint)]),
        );
    }
    if let Some(notice) = ui.data(|d| d.get_temp::<String>(key(e, "notice"))) {
        ui.colored_label(p.danger, notice);
    }

    let mut acts = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        option_row(ui, i, row, &mut acts);
    }
    if ui
        .button(ui_text("ui-editor-choice-add-option"))
        .on_hover_text(ui_text("ui-editor-choice-add-option-hint"))
        .clicked()
    {
        acts.push(Act::Add);
    }
    if !acts.is_empty() {
        apply(e, &block.prompt, &rows, acts, ui, out);
    }
}
