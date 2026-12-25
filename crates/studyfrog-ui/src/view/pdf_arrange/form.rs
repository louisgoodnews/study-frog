//! The form under the grid: the file name, the document properties, the highlights option, Save, and the split by ranges.

use eframe::egui::{self, TextEdit};

use crate::model::ui_language::{LangState, label};
use crate::msg::Msg;
use crate::pdf_arrange_types::{Arrange, ArrangeMsg, Prop};

use super::send;

/// A labelled single-line field; the new text when it changed.
fn field(ui: &mut egui::Ui, label_text: &str, value: &str) -> Option<String> {
    let mut text = value.to_owned();
    ui.horizontal(|ui| {
        let name = ui.label(label_text);
        ui.add(TextEdit::singleline(&mut text).desired_width(280.0))
            .labelled_by(name.id);
    });
    (text != value).then_some(text)
}

/// The form under the grid: the name, title, author and subject, Save and Cancel, and the split by ranges.
pub(super) fn form(a: &Arrange, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if let Some(t) = field(ui, &label(lang, "ui-pdf-arrange-name"), &a.name) {
        send(out, ArrangeMsg::Name(t));
    }
    for (prop, key, i) in [
        (Prop::Title, "ui-pdf-arrange-prop-title", 0),
        (Prop::Author, "ui-pdf-arrange-prop-author", 1),
        (Prop::Subject, "ui-pdf-arrange-prop-subject", 2),
    ] {
        if let Some(t) = field(ui, &label(lang, key), &a.props[i]) {
            send(out, ArrangeMsg::Property(prop, t));
        }
    }
    let mut marks = a.include_marks;
    ui.checkbox(&mut marks, label(lang, "ui-pdf-arrange-include-marks"));
    if marks != a.include_marks {
        send(out, ArrangeMsg::IncludeMarks(marks));
    }
    ui.horizontal(|ui| {
        if ui
            .add_enabled(
                !a.busy,
                egui::Button::new(label(lang, "ui-pdf-arrange-save")),
            )
            .on_hover_text(label(lang, "ui-pdf-arrange-save-hint"))
            .clicked()
        {
            send(out, ArrangeMsg::Save);
        }
        if ui
            .button(label(lang, "ui-pdf-cancel"))
            .on_hover_text(label(lang, "ui-pdf-close-no-change-hint"))
            .clicked()
        {
            send(out, ArrangeMsg::Cancel);
        }
    });
    ui.separator();
    if let Some(t) = field(ui, &label(lang, "ui-pdf-arrange-ranges"), &a.ranges) {
        send(out, ArrangeMsg::Ranges(t));
    }
    if ui
        .add_enabled(
            !a.busy && !a.ranges.trim().is_empty(),
            egui::Button::new(label(lang, "ui-pdf-arrange-split")),
        )
        .on_hover_text(label(lang, "ui-pdf-arrange-split-hint"))
        .clicked()
    {
        send(out, ArrangeMsg::Split);
    }
    if let Some(m) = &a.message {
        ui.colored_label(ui.visuals().error_fg_color, m);
    }
    if a.busy {
        ui.weak(label(lang, "ui-pdf-arrange-writing"));
    }
}
