//! The Create dialog, after Jira's: the stack and the type in the top left corner, a large title, the description
//! and the other text as Markdown editors, then the fields. The dialog can be widened by dragging its grip or with
//! the Enlarge button, and every editor can be made taller by dragging its lower edge.
mod rest;
pub use rest::*;

use eframe::egui::{self, Align, ComboBox, Layout, RichText, Role, TextEdit, WidgetInfo};
use studyfrog_core::event::Difficulty;
use studyfrog_core::priority::Priority;
use studyfrog_service::create_more::NewKind;

use crate::image_ui::ImageTarget;
use crate::modal::{CreateForm, Field, ModalMsg};
use crate::msg::Msg;
use crate::state::State;
use crate::view::choice_body::AnswerType;
use crate::view::md_editor::{Mode, md_editor};
use crate::view::widgets::text_field;
use crate::view::{gradient_panel, kit, modal_answer_row, modal_fields};

/// The item kinds offered in the type drop-down, with their labels.
const KINDS: [(NewKind, &str); 4] = [
    (NewKind::Card, "Card"),
    (NewKind::Note, "Note"),
    (NewKind::Question, "Question"),
    (NewKind::Stack, "Stack"),
];

/// Pushes a modal message onto the output.
fn send(out: &mut Vec<Msg>, m: ModalMsg) {
    out.push(Msg::Modal(m));
}

/// Returns the label of an item kind for the type drop-down, defaulting to Card.
fn kind_label(kind: NewKind) -> &'static str {
    KINDS
        .iter()
        .find(|(k, _)| *k == kind)
        .map_or("Card", |(_, l)| l)
}

/// Draws the item type drop-down, which resets the modal size when a new kind is chosen.
fn type_combo(f: &CreateForm, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let r = ComboBox::from_id_salt("item-type")
        .selected_text(kind_label(f.kind))
        .width(120.0)
        .show_ui(ui, |ui| {
            for (kind, label) in KINDS {
                if ui.selectable_label(f.kind == kind, label).clicked() {
                    super::modal_size::reset(ui.ctx());
                    send(out, ModalMsg::SetKind(kind));
                }
            }
        });
    r.response
        .widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, "Type of item"));
}

/// Draws the dialog header: the band, the title, the window buttons and the parent, also-in and type pickers.
fn header(state: &State, f: &CreateForm, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    gradient_panel::band(ui);
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Create an item")
                .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                .strong(),
        );
        let ctx = ui.ctx().clone();
        super::modal_size::window_buttons(&ctx, f, ui, out);
    });
    ui.add_space(4.0);
    super::modal_size::modal_card(ui, |ui| {
        ui.horizontal(|ui| {
            modal_fields::parent_picker(state, f, ui, out);
            modal_fields::also_in_picker(state, f, ui, out);
            ui.separator();
            type_combo(f, ui, out);
        });
    });
}

/// (label, hint) of the main text, and the label of the second text if the kind has one.
fn labels(kind: NewKind) -> ((&'static str, &'static str), Option<&'static str>) {
    match kind {
        NewKind::Stack => (("Description", "What is in this stack (optional)"), None),
        NewKind::Note => (("Body", "Markdown is supported"), None),
        NewKind::Card => (("Front", "The question or prompt"), Some("Back")),
        NewKind::Question => (
            ("Prompt", "The question to answer"),
            Some("Reference answer"),
        ),
    }
}

/// Draws the title field, with a hint that depends on the kind, and sends the edit when it changes.
fn title_field(f: &CreateForm, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let label = ui.label(
        RichText::new("Title")
            .size(crate::typo::size(ui, crate::typo::Tier::Label))
            .weak(),
    );
    let mut text = f.title.clone();
    let hint = match f.kind {
        NewKind::Card | NewKind::Question => "Title (optional: taken from the text)",
        _ => "Title",
    };
    let edit = TextEdit::singleline(&mut text)
        .font(egui::TextStyle::Heading)
        .hint_text(hint)
        .desired_width(f32::INFINITY);
    ui.add(edit).labelled_by(label.id);
    if text != f.title {
        send(out, ModalMsg::Edit(Field::Title, text));
    }
}
