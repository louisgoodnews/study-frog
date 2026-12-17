use super::*;

/// Draws the period buttons of the explorer and sends the chosen period.
pub(in crate::view::explorer) fn periods(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal(|ui| {
        for (p, label) in PERIODS {
            let r = ui.selectable_label(state.explorer.period == p, label);
            r.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("Period: {label}")));
            if r.clicked() {
                send(out, ExplorerMsg::Period(p));
            }
        }
    });
}

/// Draws the buttons and the history for the item the explorer shows.
pub(in crate::view::explorer) fn item_history(e: &Explorer, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Scope::Item(uid) = &e.scope else { return };
    ui.add_space(8.0);
    if kit::primary_button(ui, "Open the item")
        .on_hover_text("Opens this item in the editor.")
        .clicked()
    {
        out.push(Msg::Browse(MsgBrowse::OpenItem(*uid)));
    }
    kit::section(ui, "Every review");
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        if e.history.is_empty() {
            ui.weak("Not reviewed in this period.");
        }
        for h in &e.history {
            let name = ["Again", "Hard", "Good", "Easy"]
                .get(usize::from(h.rating).saturating_sub(1))
                .copied()
                .unwrap_or("?");
            ui.label(format!("{}  {name}", day_of(Some(h.at_ms))));
        }
    });
}

/// Draws the By subject card with each subject, its review count and its share of good or easy answers.
pub(in crate::view::explorer) fn subjects(e: &Explorer, ui: &mut egui::Ui) {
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
pub(in crate::view::explorer) fn rows(e: &Explorer, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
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
pub(in crate::view::explorer) fn row(r: &Row, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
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
