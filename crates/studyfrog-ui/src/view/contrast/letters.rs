use super::*;
use crate::model::ui_language::{LangState, label, label_args};

/// The answer letters shown in the contrast drill, in order.
pub(in super::super) const LETTERS: [&str; 4] = ["A", "B", "C", "D"];

/// Draws the prompt of one contrast item with the choice of its matching distinction.
pub(in super::super) fn match_column(
    c: &Contrast,
    lang: &LangState,
    i: usize,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let item = &c.items[i];
    ui.label(
        RichText::new(&item.prompt)
            .strong()
            .size(crate::typo::size(ui, crate::typo::Tier::Heading)),
    );
    ui.horizontal_wrapped(|ui| {
        ui.weak(label(lang, "ui-settings-contrast-its-answer"));
        for (k, letter) in LETTERS.iter().enumerate().take(c.order.len()) {
            let r = ui.selectable_label(c.picks[i] == Some(k), *letter);
            let name = label_args(
                lang,
                "ui-settings-contrast-answer-a11y",
                &[("letter", *letter), ("prompt", &item.prompt)],
            );
            r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name.clone()));
            if r.clicked() {
                out.push(msg(ContrastMsg::Pick(i, k)));
            }
        }
    });
    if c.checked {
        let ok = right(c)[i];
        let p = palette_of(ui);
        let (word_key, color) = if ok {
            ("ui-settings-contrast-right", p.success)
        } else {
            ("ui-settings-contrast-not-this", p.danger)
        };
        ui.label(RichText::new(label(lang, word_key)).color(color).strong());
    }
}

/// Draws the answers of the contrast drill in their shuffled order, each with its letter.
pub(in super::super) fn answers(c: &Contrast, ui: &mut egui::Ui) {
    for (k, item) in c.order.iter().enumerate() {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("{}:", LETTERS[k])).strong());
            ui.label(&c.items[*item].answer);
        });
    }
}

/// Draws the reveal of one contrast item with the other items it is contrasted with.
pub(in super::super) fn reveal_column(c: &Contrast, lang: &LangState, i: usize, ui: &mut egui::Ui) {
    let item = &c.items[i];
    let others: Vec<&str> = c
        .items
        .iter()
        .enumerate()
        .filter(|(j, _)| *j != i)
        .map(|(_, x)| x.answer.as_str())
        .collect();
    ui.label(RichText::new(&item.title).strong());
    ui.weak(&item.prompt);
    ui.label(&item.answer);
    let own = own_words(&item.answer, &others);
    if !own.is_empty() {
        let words = own.join(", ");
        ui.label(
            RichText::new(label_args(
                lang,
                "ui-settings-contrast-only-here",
                &[("words", &words)],
            ))
            .color(palette_of(ui).accent),
        );
    }
}

/// Draws the distinction text box and the button that keeps the distinction.
pub(in super::super) fn keep(
    c: &Contrast,
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let prompt = ui.label(label(lang, "ui-settings-contrast-distinction-prompt"));
    let mut text = c.distinction.clone();
    let edit = egui::TextEdit::multiline(&mut text)
        .desired_rows(2)
        .desired_width(f32::INFINITY);
    if ui.add(edit).labelled_by(prompt.id).changed() {
        out.push(msg(ContrastMsg::Distinction(text)));
    }
    ui.horizontal_wrapped(|ui| {
        for (t, key) in [
            (ContrastTarget::Hints, "ui-settings-contrast-target-hints"),
            (ContrastTarget::Note, "ui-settings-contrast-target-note"),
        ] {
            if ui.radio(c.target == t, label(lang, key)).clicked() {
                out.push(msg(ContrastMsg::Target(t)));
            }
        }
    });
    let ready = !c.busy && !c.distinction.trim().is_empty();
    if ui
        .add_enabled_ui(ready, |ui| {
            kit::primary_button(ui, &label(lang, "ui-settings-contrast-keep"))
                .on_hover_text(label(lang, "ui-settings-contrast-keep-hint"))
        })
        .inner
        .clicked()
    {
        out.push(msg(ContrastMsg::Save));
    }
    if let Some(s) = &c.saved {
        ui.weak(s);
    }
}
