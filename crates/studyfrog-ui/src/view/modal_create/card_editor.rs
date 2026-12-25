use super::*;
use crate::model::ui_language::{LangState, label};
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
    let l = |k| label(&state.lang, k);
    if f.kind == NewKind::Card {
        let is_def = f.priority == Priority::Medium && f.difficulty == Difficulty::Difficult;
        let open = !f.tags.is_empty() || !f.due.is_empty() || !is_def;
        ui.add_space(4.0);
        let hdr = egui::CollapsingHeader::new(l("ui-modals-create-more-fields"));
        hdr.default_open(open)
            .show(ui, |ui| modal_fields::metadata_fields(state, f, ui, out));
        return;
    }
    if f.kind != NewKind::Stack {
        modal_fields::metadata_fields(state, f, ui, out);
        return;
    }
    ui.horizontal_wrapped(|ui| {
        modal_fields::priority_choice(f, ui, out);
        let mut is_stack = f.is_stack;
        if ui
            .checkbox(&mut is_stack, l("ui-modals-create-mark-stack"))
            .changed()
        {
            send(out, ModalMsg::SetIsStack(is_stack));
        }
    });
    let (lbl, hint) = (l("ui-modals-tags"), l("ui-modals-tags-hint"));
    if let Some(t) = text_field(ui, &lbl, &f.tags, &hint, 1) {
        send(out, ModalMsg::Edit(Field::Tags, t));
    }
    if f.is_stack {
        modal_fields::due_fields(state, f, ui, out);
    }
}

/// Draws the dialog footer: the size grip, the Create button, Cancel and the Create another checkbox.
pub(in super::super) fn footer(
    f: &CreateForm,
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let l = |k| label(lang, k);
    ui.separator();
    ui.horizontal(|ui| {
        super::super::modal_size::grip(f.kind, lang, ui);
        let end = crate::view::mirror::end(ui, egui::Align::Center);
        ui.with_layout(end, |ui| {
            let key = if f.busy {
                "ui-modals-create-busy"
            } else {
                "ui-modals-create-submit"
            };
            let btn = |ui: &mut egui::Ui| {
                kit::primary_button(ui, &l(key)).on_hover_text(l("ui-modals-create-submit-hint"))
            };
            if ui.add_enabled_ui(!f.busy, btn).inner.clicked() {
                send(out, ModalMsg::Submit);
            }
            let cancel_h = l("ui-modals-close-no-change-hint");
            if ui
                .button(l("common-cancel"))
                .on_hover_text(cancel_h)
                .clicked()
            {
                send(out, ModalMsg::Close);
            }
            let mut another = f.another;
            let ano_lbl = l("ui-modals-create-another");
            if ui.checkbox(&mut another, ano_lbl).changed() {
                send(out, ModalMsg::SetAnother(another));
            }
        });
    });
}

/// The dialog's content.
pub fn create(state: &State, f: &CreateForm, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    use super::super::modal_size::{complexity_banner, discard_question, modal_card};
    let lang = &state.lang;
    header(state, f, ui, out);
    if f.confirm_discard {
        discard_question(ui.ctx(), lang, out);
    }
    if let Some(warn) = &f.complexity_warning {
        complexity_banner(warn, lang, ui, out);
    }
    ui.add_space(6.0);
    let room = (ui.ctx().content_rect().height() - 210.0).max(160.0);
    ui.style_mut().animation_time = 0.0;
    egui::ScrollArea::vertical()
        .max_height(room)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            title_field(f, lang, ui, out);
            editors(f, lang, ui, out);
            fields(state, f, ui, out);
            if matches!(f.kind, NewKind::Card | NewKind::Question) {
                ui.add_space(6.0);
                let lbl = label(lang, "common-hint-label");
                let ed =
                    |ui: &mut egui::Ui| md_editor(ui, &lbl, &f.hint, (3, Mode::Write), None, out);
                if let Some(t) = modal_card(ui, ed) {
                    send(out, ModalMsg::Edit(Field::Hint, t));
                }
            }
            let fmt = match f.kind {
                NewKind::Card => Some(FitFormat::Card),
                NewKind::Question => Some(FitFormat::Question),
                _ => None,
            };
            if let Some(fmt) = fmt
                && better_fit_for_long(fmt, &f.answer).is_some()
            {
                let k = if fmt == FitFormat::Card {
                    "create-long-back-hint"
                } else {
                    "create-long-reference-hint"
                };
                ui.weak(label(lang, k));
            }
        });
    if let Some(e) = &f.error {
        ui.colored_label(ui.visuals().error_fg_color, e);
    }
    footer(f, lang, ui, out);
}
