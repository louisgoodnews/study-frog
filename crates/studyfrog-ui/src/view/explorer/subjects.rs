use super::*;

/// Draws the By subject card with each subject, its review count and its share of good or easy answers.
pub(in super::super) fn subjects(e: &Explorer, ui: &mut egui::Ui) {
    if e.subjects.is_empty() {
        return;
    }
    ui.add_space(8.0);
    kit::section(ui, "By subject");
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        for (name, p) in &e.subjects {
            ui.horizontal(|ui| {
                ui.label(RichText::new(name).strong());
                ui.label(format!(
                    "{} reviews, {} good or easy",
                    p.reviews,
                    percent(p)
                ));
            });
        }
    });
}

/// Draws the stack or inside rows of the explorer as a card, under a Stacks or Inside heading.
pub(in super::super) fn rows(e: &Explorer, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if e.rows.is_empty() {
        return;
    }
    ui.add_space(8.0);
    kit::section(
        ui,
        if matches!(e.scope, Scope::Vault) {
            "Stacks"
        } else {
            "Inside"
        },
    );
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        for r in &e.rows {
            row(r, ui, out);
        }
    });
}

/// Draws one explorer row as a kind pill and a link that opens the stack or item it names.
pub(in super::super) fn row(r: &Row, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let pal = palette_of(ui);
    ui.horizontal(|ui| {
        let (word, color) = match r.kind {
            RowKind::Stack => ("stack", pal.accent),
            RowKind::Item(k) => (item_kind_name(k), pal.text_weak),
        };
        kit::pill(ui, word, color);
        if ui
            .link(&r.label)
            .on_hover_text("Opens this stack or item.")
            .clicked()
        {
            send(out, ExplorerMsg::Open(r.target.clone()));
        }
        let weak = |t: String| RichText::new(t).small().color(pal.text_weak);
        ui.label(weak(format!("{} reviews", r.perf.reviews)));
        ui.label(weak(format!("{} good or easy", percent(&r.perf))));
        if let Some(ms) = r.perf.median_ms {
            ui.label(weak(format!("median {}", seconds(ms))));
        }
    });
}
