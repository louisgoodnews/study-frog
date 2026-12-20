use super::*;
use studyfrog_core::format_fit::{FitFormat, better_fit_for_long};

/// Draws one Markdown editor inside a modal card and returns its edited text when it changed.
pub(in super::super) fn card_editor(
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

/// Draws the metadata fields for the item kind: a collapsible More fields section for cards, and for stacks the priority, the stack-folder mark, the tags and the due fields.
pub(in super::super) fn fields(
    state: &State,
    f: &CreateForm,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    if f.kind == NewKind::Card {
        let has_extra = !f.tags.is_empty()
            || f.priority != Priority::Medium
            || f.difficulty != Difficulty::Difficult
            || !f.due.is_empty();
        ui.add_space(4.0);
        egui::CollapsingHeader::new("More fields")
            .default_open(has_extra)
            .show(ui, |ui| modal_fields::metadata_fields(state, f, ui, out));
        return;
    }
    if f.kind != NewKind::Stack {
        modal_fields::metadata_fields(state, f, ui, out);
    }
    if f.kind == NewKind::Stack {
        ui.horizontal_wrapped(|ui| {
            modal_fields::priority_choice(f, ui, out);
            let mut is_stack = f.is_stack;
            if ui.checkbox(&mut is_stack, "Mark as stack folder").changed() {
                send(out, ModalMsg::SetIsStack(is_stack));
            }
        });
        if let Some(t) = text_field(ui, "Tags", &f.tags, "comma separated", 1) {
            send(out, ModalMsg::Edit(Field::Tags, t));
        }
        if f.is_stack {
            modal_fields::due_fields(state, f, ui, out);
        }
    }
}

/// Draws the hint editor of a card or question (STORY-0326), labelled through the catalogue; sends the edit when it changes.
pub(in super::super) fn hint_editor(
    state: &State,
    f: &CreateForm,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    if !matches!(f.kind, NewKind::Card | NewKind::Question) {
        return;
    }
    ui.add_space(6.0);
    let label = crate::model::ui_language::label(&state.lang, "common-hint-label");
    let edited = super::super::modal_size::modal_card(ui, |ui| {
        md_editor(ui, &label, &f.hint, (3, Mode::Write), None, out)
    });
    if let Some(t) = edited {
        send(out, ModalMsg::Edit(Field::Hint, t));
    }
}

/// The note under the answer when it is too long for the format, and which format suits it better (DEC-0078).
pub(in super::super) fn long_hint(state: &State, f: &CreateForm, ui: &mut egui::Ui) {
    let format = match f.kind {
        NewKind::Card => FitFormat::Card,
        NewKind::Question => FitFormat::Question,
        _ => return,
    };
    let key = match better_fit_for_long(format, &f.answer) {
        None => return,
        Some(_) if format == FitFormat::Card => "create-long-back-hint",
        Some(_) => "create-long-reference-hint",
    };
    ui.weak(crate::model::ui_language::label(&state.lang, key));
}

/// Draws the dialog footer: the size grip, the Create button, Cancel and the Create another checkbox.
pub(in super::super) fn footer(f: &CreateForm, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.separator();
    ui.horizontal(|ui| {
        super::super::modal_size::grip(f.kind, ui);
        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
            let label = if f.busy { "Creating…" } else { "Create" };
            if ui
                .add_enabled_ui(!f.busy, |ui| {
                    kit::primary_button(ui, label)
                        .on_hover_text("Creates the item with what you entered.")
                })
                .inner
                .clicked()
            {
                send(out, ModalMsg::Submit);
            }
            if ui
                .button("Cancel")
                .on_hover_text("Closes this without making the change.")
                .clicked()
            {
                send(out, ModalMsg::Close);
            }
            let mut another = f.another;
            if ui.checkbox(&mut another, "Create another").changed() {
                send(out, ModalMsg::SetAnother(another));
            }
        });
    });
}

/// The dialog's content.
pub fn create(state: &State, f: &CreateForm, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    header(state, f, ui, out);
    if f.confirm_discard {
        super::super::modal_size::discard_question(ui.ctx(), out);
    }
    if let Some(warn) = &f.complexity_warning {
        super::super::modal_size::complexity_banner(warn, ui, out);
    }
    ui.add_space(6.0);
    let room = (ui.ctx().content_rect().height() - 210.0).max(160.0);
    ui.style_mut().animation_time = 0.0;
    egui::ScrollArea::vertical()
        .max_height(room)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            title_field(f, ui, out);
            editors(f, ui, out);
            fields(state, f, ui, out);
            hint_editor(state, f, ui, out);
            long_hint(state, f, ui);
        });
    if let Some(e) = &f.error {
        ui.colored_label(ui.visuals().error_fg_color, e);
    }
    footer(f, ui, out);
}
