//! The CSV settings under the preview: delimiter, encoding, header, what each column means, the first rows and the
//! problems of the file, all at once.
mod rest;
pub use rest::*;

use eframe::egui::{self, ComboBox, RichText};
use studyfrog_service::xfer_adapters::CSV_LAYOUT;
use studyfrog_service::xfer_csv_map::{ai_message, problem_text};

use crate::library_ui::LibraryMsg;
use crate::msg::Msg;
use crate::prompt_run::PromptRunMsg;
use crate::prompts_ui::PromptsMsg;
use crate::transfer_csv::{CsvChange, Role};
use crate::transfer_ui::{CsvInfo, TransferMsg};

/// The field delimiters offered in the CSV import dialog, with their labels.
const DELIMITERS: [(char, &str); 4] = [
    (',', "Comma"),
    (';', "Semicolon"),
    ('\t', "Tab"),
    ('|', "Bar"),
];
/// The most CSV import problems the dialog lists before it only counts the rest.
const SHOWN_PROBLEMS: usize = 50;

/// Pushes a CSV import change onto the output.
fn send(out: &mut Vec<Msg>, c: CsvChange) {
    out.push(Msg::Library(LibraryMsg::Transfer(TransferMsg::Csv(c))));
}

/// Returns the label of a delimiter character, or the character itself when it has no label.
fn delimiter_name(d: char) -> &'static str {
    DELIMITERS
        .iter()
        .find(|(c, _)| *c == d)
        .map_or("Other", |(_, n)| n)
}

/// Draws the combo box that picks which CSV column fills a field, and sends the choice.
fn column_menu(info: &CsvInfo, ui: &mut egui::Ui, (role, label): (Role, &str), out: &mut Vec<Msg>) {
    let m = &info.sheet.map;
    let current = match role {
        Role::Front => Some(m.front),
        Role::Back => Some(m.back),
        Role::Title => m.title,
        Role::Tags => m.tags,
        Role::Stack => m.stack,
        Role::Kind => m.kind,
        Role::AlsoIn => m.also_in,
    };
    let optional = !matches!(role, Role::Front | Role::Back);
    let shown = current
        .and_then(|i| info.sheet.names.get(i))
        .map_or("(none)", String::as_str);
    ComboBox::from_label(label)
        .selected_text(shown)
        .show_ui(ui, |ui| {
            if optional && ui.selectable_label(current.is_none(), "(none)").clicked() {
                send(out, CsvChange::Column(role, None));
            }
            for (i, name) in info.sheet.names.iter().enumerate() {
                if ui.selectable_label(current == Some(i), name).clicked() {
                    send(out, CsvChange::Column(role, Some(i)));
                }
            }
        });
}

/// The settings in rows that wrap, so the panel stays low and the buttons under it stay in reach.
fn choices(info: &CsvInfo, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| format_choices(info, ui, out));
    ui.add_space(8.0);
    ui.label(RichText::new("Column Mapping:").strong());
    ui.horizontal_wrapped(|ui| {
        for pair in [
            (Role::Front, "Front"),
            (Role::Back, "Back"),
            (Role::Title, "Title"),
            (Role::Tags, "Tags"),
            (Role::Stack, "Stack"),
            (Role::Kind, "Kind"),
            (Role::AlsoIn, "Also in"),
        ] {
            column_menu(info, ui, pair, out);
            ui.add_space(6.0);
        }
    });
    ui.add_space(6.0);
}
