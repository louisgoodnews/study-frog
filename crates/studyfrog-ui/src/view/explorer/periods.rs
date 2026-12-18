use super::*;

/// The time periods the explorer offers, with their labels.
pub(in super::super) const PERIODS: [(Period, &str); 3] = [
    (Period::All, "All time"),
    (Period::Days(30), "Last 30 days"),
    (Period::Days(7), "Last 7 days"),
];

/// Pushes an explorer message onto the output.
pub(in super::super) fn send(out: &mut Vec<Msg>, m: ExplorerMsg) {
    out.push(Msg::Explorer(m));
}

/// Formats a duration in milliseconds as seconds with one decimal place.
pub(in super::super) fn seconds(ms: u32) -> String {
    format!("{:.1} s", f64::from(ms) / 1000.0)
}

/// Formats a duration in milliseconds as seconds below 90 seconds, and as whole minutes above that.
pub(in super::super) fn minutes(ms: u64) -> String {
    match ms / 1000 {
        s if s < 90 => format!("{s} s"),
        s => format!("{} min", s / 60),
    }
}

/// Formats an optional timestamp as its calendar date, or a dash when it is absent.
pub(in super::super) fn day_of(ms: Option<i64>) -> String {
    ms.and_then(|t| format_rfc3339(studyfrog_core::time::UnixMs(t)))
        .map_or("-".to_owned(), |t| t[..10].to_owned())
}

/// Formats the share of good or easy answers as a percentage, or a dash when it is unknown.
pub(in super::super) fn percent(p: &Perf) -> String {
    success_percent(p).map_or("-".to_owned(), |v| format!("{v} %"))
}

/// The screen.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(e) = &state.explorer.data else {
        ui.label("Looking at your history…");
        return;
    };
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            crumbs(e, ui, out);
            periods(state, ui, out);
            ui.add_space(6.0);
            if e.perf.reviews == 0 {
                ui.label("No reviews here yet for this period.");
            }
            explorer_charts::tiles(&e.perf, ui);
            ui.add_space(8.0);
            ui.columns(2, |c| {
                explorer_charts::ratings(&e.perf, &mut c[0]);
                explorer_charts::chart(&e.chart, &mut c[1]);
            });
            item_history(e, ui, out);
            subjects(e, ui);
            rows(e, ui, out);
        });
}

/// Draws the breadcrumb trail of the explorer, with a link to every part except the last.
pub(in super::super) fn crumbs(e: &Explorer, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal_wrapped(|ui| {
        let last = e.crumbs.len().saturating_sub(1);
        for (i, (label, scope)) in e.crumbs.iter().enumerate() {
            if i == last {
                ui.label(
                    RichText::new(label)
                        .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                        .strong(),
                );
            } else {
                if ui
                    .link(label)
                    .on_hover_text("Goes back to this stack or folder.")
                    .clicked()
                {
                    send(out, ExplorerMsg::Open(scope.clone()));
                }
                ui.label("›");
            }
        }
    });
}

/// Draws the period buttons of the explorer and sends the chosen period.
pub(in super::super) fn periods(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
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
pub(in super::super) fn item_history(e: &Explorer, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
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
