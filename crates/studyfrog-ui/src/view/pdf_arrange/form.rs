//! The form under the grid: the file name, the document properties, the highlights option, Save, and the split by ranges.

use eframe::egui::{self, TextEdit};

use crate::msg::Msg;
use crate::pdf_arrange_types::{Arrange, ArrangeMsg, Prop};

use super::send;

/// A labelled single-line field; the new text when it changed.
fn field(ui: &mut egui::Ui, label: &str, value: &str) -> Option<String> {
    let mut text = value.to_owned();
    ui.horizontal(|ui| {
        let name = ui.label(label);
        ui.add(TextEdit::singleline(&mut text).desired_width(280.0))
            .labelled_by(name.id);
    });
    (text != value).then_some(text)
}

/// The form under the grid: the name, title, author and subject, Save and Cancel, and the split by ranges.
pub(super) fn form(a: &Arrange, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if let Some(t) = field(ui, "Name of the new file", &a.name) {
        send(out, ArrangeMsg::Name(t));
    }
    for (prop, label, i) in [
        (Prop::Title, "Title", 0),
        (Prop::Author, "Author", 1),
        (Prop::Subject, "Subject", 2),
    ] {
        if let Some(t) = field(ui, label, &a.props[i]) {
            send(out, ArrangeMsg::Property(prop, t));
        }
    }
    let mut marks = a.include_marks;
    ui.checkbox(&mut marks, "Write my highlights and notes into the copy");
    if marks != a.include_marks {
        send(out, ArrangeMsg::IncludeMarks(marks));
    }
    ui.horizontal(|ui| {
        if ui
            .add_enabled(!a.busy, egui::Button::new("Save as new file"))
            .on_hover_text("Saves the changes as a new file, keeping the old one.")
            .clicked()
        {
            send(out, ArrangeMsg::Save);
        }
        if ui
            .button("Cancel")
            .on_hover_text("Closes this without making the change.")
            .clicked()
        {
            send(out, ArrangeMsg::Cancel);
        }
    });
    ui.separator();
    if let Some(t) = field(
        ui,
        "Split the original at pages (for example 1-3, 4-9)",
        &a.ranges,
    ) {
        send(out, ArrangeMsg::Ranges(t));
    }
    if ui
        .add_enabled(
            !a.busy && !a.ranges.trim().is_empty(),
            egui::Button::new("Split into files"),
        )
        .on_hover_text("Splits this note into one file per section.")
        .clicked()
    {
        send(out, ArrangeMsg::Split);
    }
    if let Some(m) = &a.message {
        ui.colored_label(ui.visuals().error_fg_color, m);
    }
    if a.busy {
        ui.weak("Writing ...");
    }
}
