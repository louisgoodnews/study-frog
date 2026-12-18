use super::*;

/// The item kinds offered in the type drop-down, with their labels.
pub(in super::super) const KINDS: [(NewKind, &str); 4] = [
    (NewKind::Card, "Card"),
    (NewKind::Note, "Note"),
    (NewKind::Question, "Question"),
    (NewKind::Stack, "Stack"),
];

/// Pushes a modal message onto the output.
pub(in super::super) fn send(out: &mut Vec<Msg>, m: ModalMsg) {
    out.push(Msg::Modal(m));
}

/// Returns the label of an item kind for the type drop-down, defaulting to Card.
pub(in super::super) fn kind_label(kind: NewKind) -> &'static str {
    KINDS
        .iter()
        .find(|(k, _)| *k == kind)
        .map_or("Card", |(_, l)| l)
}

/// Draws the item type drop-down, which resets the modal size when a new kind is chosen.
pub(in super::super) fn type_combo(f: &CreateForm, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let r = ComboBox::from_id_salt("item-type")
        .selected_text(kind_label(f.kind))
        .width(120.0)
        .show_ui(ui, |ui| {
            for (kind, label) in KINDS {
                if ui.selectable_label(f.kind == kind, label).clicked() {
                    super::super::modal_size::reset(ui.ctx());
                    send(out, ModalMsg::SetKind(kind));
                }
            }
        });
    r.response
        .widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, "Type of item"));
}

/// Draws the dialog header: the band, the title, the window buttons and the parent, also-in and type pickers.
pub(in super::super) fn header(state: &State, f: &CreateForm, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    gradient_panel::band(ui);
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Create an item")
                .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                .strong(),
        );
        let ctx = ui.ctx().clone();
        super::super::modal_size::window_buttons(&ctx, f, ui, out);
    });
    ui.add_space(4.0);
    super::super::modal_size::modal_card(ui, |ui| {
        ui.horizontal(|ui| {
            modal_fields::parent_picker(state, f, ui, out);
            modal_fields::also_in_picker(state, f, ui, out);
            ui.separator();
            type_combo(f, ui, out);
        });
    });
}

/// (label, hint) of the main text, and the label of the second text if the kind has one.
pub(in super::super) fn labels(kind: NewKind) -> ((&'static str, &'static str), Option<&'static str>) {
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
pub(in super::super) fn title_field(f: &CreateForm, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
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

/// Draws the text editors for the item kind: the answer-type row for questions, the main text and, for kinds that have one, the reference answer.
pub(in super::super) fn editors(f: &CreateForm, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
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
