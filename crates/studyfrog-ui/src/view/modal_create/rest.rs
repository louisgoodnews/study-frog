mod more;
pub use more::*;

use super::*;

/// Draws the text editors for the item kind: the answer-type row for questions, the main text and, for kinds that have one, the reference answer.
pub(in crate::view::modal_create) fn editors(
    f: &CreateForm,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    if f.kind == NewKind::Stack && !f.is_stack {
        return;
    }
    let ((text_label, text_hint), answer_label) = labels(f.kind);
    // A choice question keeps its answers as options in the prompt, so it has no reference answer.
    let answer_label = answer_label.filter(|_| f.answer_type == AnswerType::Open);
    let rows = if f.kind == NewKind::Note { 16 } else { 5 };
    if f.kind == NewKind::Question {
        modal_answer_row::row(f, ui, out);
    }
    ui.weak(text_hint);
    if let Some(t) = card_editor(
        ui,
        text_label,
        &f.text,
        (rows, Mode::Write),
        ImageTarget::Create(Field::Text),
        out,
    ) {
        send(out, ModalMsg::Edit(Field::Text, t));
    }
    let Some(label) = answer_label else { return };
    ui.add_space(6.0);
    if let Some(t) = card_editor(
        ui,
        label,
        &f.answer,
        (4, Mode::Write),
        ImageTarget::Create(Field::Answer),
        out,
    ) {
        send(out, ModalMsg::Edit(Field::Answer, t));
    }
}

/// Draws one Markdown editor inside a modal card and returns its edited text when it changed.
pub(in crate::view::modal_create) fn card_editor(
    ui: &mut egui::Ui,
    label: &str,
    value: &str,
    cfg: (usize, Mode),
    target: ImageTarget,
    out: &mut Vec<Msg>,
) -> Option<String> {
    super::super::modal_size::modal_card(ui, |ui| {
        md_editor(ui, label, value, cfg, Some(target), out)
    })
}
