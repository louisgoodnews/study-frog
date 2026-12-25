use super::*;
use crate::model::ui_language::{LangState, label};

/// The item kinds offered in the type drop-down, with their catalogue keys.
pub(in super::super) const KINDS: [(NewKind, &str); 4] = [
    (NewKind::Card, "ui-modals-kind-card"),
    (NewKind::Note, "ui-modals-kind-note"),
    (NewKind::Question, "ui-modals-kind-question"),
    (NewKind::Stack, "ui-modals-kind-stack"),
];

/// Pushes a modal message onto the output.
pub(in super::super) fn send(out: &mut Vec<Msg>, m: ModalMsg) {
    out.push(Msg::Modal(m));
}

/// Draws the item type drop-down, which resets the modal size when a new kind is chosen.
pub(in super::super) fn type_combo(
    f: &CreateForm,
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let l = |k| label(lang, k);
    let cur = KINDS
        .iter()
        .find(|(k, _)| *k == f.kind)
        .map_or("ui-modals-kind-card", |(_, k)| *k);
    let cb = ComboBox::from_id_salt("item-type")
        .selected_text(l(cur))
        .width(120.0);
    let r = cb.show_ui(ui, |ui| {
        for (kind, key) in KINDS {
            if ui.selectable_label(f.kind == kind, l(key)).clicked() {
                super::super::modal_size::reset(ui.ctx());
                send(out, ModalMsg::SetKind(kind));
            }
        }
    });
    let a11y = l("ui-modals-create-type-a11y");
    r.response
        .widget_info(move || WidgetInfo::labeled(Role::ComboBox, true, a11y.as_ref()));
}

/// Draws the dialog header: the band, the title, the window buttons and the parent, also-in and type pickers.
pub(in super::super) fn header(
    state: &State,
    f: &CreateForm,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let lang = &state.lang;
    gradient_panel::band(ui);
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let sz = crate::typo::size(ui, crate::typo::Tier::Heading);
        ui.label(
            RichText::new(label(lang, "ui-modals-create-title"))
                .size(sz)
                .strong(),
        );
        let ctx = ui.ctx().clone();
        super::super::modal_size::window_buttons(&ctx, f, lang, ui, out);
    });
    ui.add_space(4.0);
    super::super::modal_size::modal_card(ui, |ui| {
        ui.horizontal(|ui| {
            modal_fields::parent_picker(state, f, ui, out);
            modal_fields::also_in_picker(state, f, ui, out);
            ui.separator();
            type_combo(f, lang, ui, out);
        });
    });
}

/// Draws the title field, with a hint that depends on the kind, and sends the edit when it changes.
pub(in super::super) fn title_field(
    f: &CreateForm,
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let l = |k| label(lang, k);
    let sz = crate::typo::size(ui, crate::typo::Tier::Label);
    let title_label = ui.label(RichText::new(l("ui-modals-title")).size(sz).weak());
    let mut text = f.title.clone();
    let hk = if matches!(f.kind, NewKind::Card | NewKind::Question) {
        "ui-modals-create-title-opt-hint"
    } else {
        "ui-modals-title"
    };
    let edit = TextEdit::singleline(&mut text)
        .font(egui::TextStyle::Heading)
        .hint_text(l(hk))
        .desired_width(f32::INFINITY);
    ui.add(edit).labelled_by(title_label.id);
    if text != f.title {
        send(out, ModalMsg::Edit(Field::Title, text));
    }
}

/// Draws the text editors for the item kind: the answer-type row for questions, the main text and, for kinds that have one, the reference answer.
pub(in super::super) fn editors(
    f: &CreateForm,
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    if f.kind == NewKind::Stack && !f.is_stack {
        return;
    }
    let ((text_key, hint_key), answer_key) = match f.kind {
        NewKind::Stack => (
            ("ui-modals-create-desc", "ui-modals-create-desc-hint"),
            None,
        ),
        NewKind::Note => (("ui-modals-body", "ui-modals-create-body-hint"), None),
        NewKind::Card => (
            ("ui-modals-front", "ui-modals-create-front-hint"),
            Some("ui-modals-back"),
        ),
        NewKind::Question => (
            ("ui-modals-prompt", "ui-modals-create-prompt-hint"),
            Some("ui-modals-reference-answer"),
        ),
    };
    let answer_key = answer_key.filter(|_| f.answer_type == AnswerType::Open);
    let rows = if f.kind == NewKind::Note { 16 } else { 5 };
    if f.kind == NewKind::Question {
        modal_answer_row::row(f, lang, ui, out);
    }
    let l = |k| label(lang, k);
    ui.weak(l(hint_key));
    let mut ed = |ui: &mut egui::Ui, key, val, r, field| {
        let tgt = ImageTarget::Create(field);
        if let Some(t) = card_editor(ui, &l(key), val, (r, Mode::Write), tgt, out) {
            send(out, ModalMsg::Edit(field, t));
        }
    };
    ed(ui, text_key, &f.text, rows, Field::Text);
    if let Some(k) = answer_key {
        ui.add_space(6.0);
        ed(ui, k, &f.answer, 4, Field::Answer);
    }
}
