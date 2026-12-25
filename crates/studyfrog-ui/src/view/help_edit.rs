//! Writing a user help page: its name and its Markdown, in the same editor as notes.

use eframe::egui;

use crate::help_types::{HelpMsg, PageEdit};
use crate::msg::Msg;
use crate::view::help::tr;
use crate::view::md_editor::{Mode, md_editor};
use crate::view::screen_title;
use crate::view::widgets::text_field;

/// Pushes a help message onto the output.
fn send(out: &mut Vec<Msg>, m: HelpMsg) {
    out.push(Msg::Help(m));
}

/// The form.
pub fn editor(edit: &PageEdit, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let heading_key = if edit.original.is_some() {
        "ui-misc-help-edit-heading"
    } else {
        "ui-misc-help-new-heading"
    };
    screen_title::headline(ui, &tr(heading_key));
    ui.weak(tr("ui-misc-help-edit-note"));
    if let Some(name) = text_field(
        ui,
        &tr("ui-misc-help-page-name"),
        &edit.name,
        &tr("ui-misc-help-page-name-hint"),
        1,
    ) {
        send(out, HelpMsg::EditName(name));
    }
    if let Some(text) = md_editor(
        ui,
        &tr("ui-misc-help-page-text"),
        &edit.text,
        (18, Mode::Split),
        None,
        out,
    ) {
        send(out, HelpMsg::EditText(text));
    }
    if let Some(why) = &edit.problem {
        ui.colored_label(ui.visuals().error_fg_color, why);
    }
    ui.horizontal(|ui| {
        let label = tr(if edit.saving {
            "ui-misc-saving"
        } else {
            "ui-misc-help-save"
        });
        if ui
            .add_enabled(!edit.saving, egui::Button::new(label))
            .on_hover_text(tr("ui-misc-help-save-hint"))
            .clicked()
        {
            send(out, HelpMsg::Save);
        }
        if ui
            .button(tr("ui-misc-cancel"))
            .on_hover_text(tr("ui-misc-cancel-hint"))
            .clicked()
        {
            send(out, HelpMsg::Cancel);
        }
    });
}
