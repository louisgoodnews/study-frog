//! The answer type of a new question in the Create dialog (STORY-0223): open text, single choice or multiple select.

use eframe::egui;

use crate::modal::{CreateForm, ModalMsg};
use crate::model::ui_language::{LangState, label};
use crate::msg::Msg;
use crate::view::choice_body::{AnswerType, answer_type_label};

/// The answer types with the catalogue keys of the hover text that explains each one.
const CHOICES: [(AnswerType, &str); 3] = [
    (AnswerType::Open, "ui-modals-answer-open-hint"),
    (AnswerType::Single, "ui-modals-answer-single-hint"),
    (AnswerType::Multiple, "ui-modals-answer-multiple-hint"),
];

/// The row of answer types under the question's prompt.
pub fn row(f: &CreateForm, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal_wrapped(|ui| {
        ui.weak(label(lang, "ui-modals-answer-label"));
        for (kind, hover_key) in CHOICES {
            let selected = f.answer_type == kind;
            if ui
                .selectable_label(selected, answer_type_label(kind))
                .on_hover_text(label(lang, hover_key))
                .clicked()
            {
                out.push(Msg::Modal(ModalMsg::SetAnswerType(kind)));
            }
        }
    });
}
