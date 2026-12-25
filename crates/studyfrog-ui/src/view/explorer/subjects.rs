use super::*;
use crate::model::ui_language::LangState;
use crate::view::reports::i18n::{text, text_args};

/// Draws the By subject card with each subject, its review count and its share of good or easy answers.
pub(in super::super) fn subjects(e: &Explorer, lang: &LangState, ui: &mut egui::Ui) {
    if e.subjects.is_empty() {
        return;
    }
    ui.add_space(8.0);
    kit::section(ui, &text(lang, "reports-exp-by-subject"));
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        for (name, p) in &e.subjects {
            ui.horizontal(|ui| {
                ui.label(RichText::new(name).strong());
                let reviews = p.reviews.to_string();
                let pct = percent(p);
                ui.label(text_args(
                    lang,
                    "reports-exp-subject-stats",
                    &[("reviews", &reviews), ("percent", &pct)],
                ));
            });
        }
    });
}

/// Draws the stack or inside rows of the explorer as a card, under a Stacks or Inside heading.
pub(in super::super) fn rows(
    e: &Explorer,
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    if e.rows.is_empty() {
        return;
    }
    ui.add_space(8.0);
    let key = if matches!(e.scope, Scope::Vault) {
        "reports-exp-stacks"
    } else {
        "reports-exp-inside"
    };
    kit::section(ui, &text(lang, key));
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        for r in &e.rows {
            row(r, lang, ui, out);
        }
    });
}

/// Draws one explorer row as a kind pill and a link that opens the stack or item it names.
pub(in super::super) fn row(r: &Row, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let pal = palette_of(ui);
    ui.horizontal(|ui| {
        let (word, color) = match r.kind {
            RowKind::Stack => (
                text(lang, "reports-exp-kind-stack").into_owned(),
                pal.accent,
            ),
            RowKind::Item(k) => (item_kind_name(k).to_owned(), pal.text_weak),
        };
        kit::pill(ui, &word, color);
        if ui
            .link(&r.label)
            .on_hover_text(text(lang, "reports-exp-open-row-hint"))
            .clicked()
        {
            send(out, ExplorerMsg::Open(r.target.clone()));
        }
        let weak = |t: String| RichText::new(t).small().color(pal.text_weak);
        let reviews = r.perf.reviews.to_string();
        let pct = percent(&r.perf);
        ui.label(weak(text_args(
            lang,
            "reports-exp-row-reviews",
            &[("reviews", &reviews)],
        )));
        ui.label(weak(text_args(
            lang,
            "reports-exp-row-good",
            &[("percent", &pct)],
        )));
        if let Some(ms) = r.perf.median_ms {
            let time = seconds(ms);
            ui.label(weak(text_args(
                lang,
                "reports-exp-row-median",
                &[("time", &time)],
            )));
        }
    });
}
