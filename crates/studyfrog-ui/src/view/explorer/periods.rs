use super::*;
use crate::model::ui_language::LangState;
use crate::view::reports::i18n::{text, text_args, ui_text_args};

/// The time periods the explorer offers, with their catalogue keys.
pub(in super::super) const PERIODS: [(Period, &str); 3] = [
    (Period::All, "reports-exp-period-all"),
    (Period::Days(30), "reports-exp-period-30d"),
    (Period::Days(7), "reports-exp-period-7d"),
];

/// Pushes an explorer message onto the output.
pub(in super::super) fn send(out: &mut Vec<Msg>, m: ExplorerMsg) {
    out.push(Msg::Explorer(m));
}

/// Formats a duration in milliseconds as seconds with one decimal place.
pub(in super::super) fn seconds(ms: u32) -> String {
    let value = format!("{:.1}", f64::from(ms) / 1000.0);
    ui_text_args("reports-unit-sec", &[("value", &value)])
}

/// Formats a duration in milliseconds as seconds below 90 seconds, and as whole minutes above that.
pub(in super::super) fn minutes(ms: u64) -> String {
    match ms / 1000 {
        s if s < 90 => ui_text_args("reports-unit-sec", &[("value", &s.to_string())]),
        s => ui_text_args("reports-unit-min", &[("value", &(s / 60).to_string())]),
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
    let lang = &state.lang;
    let Some(e) = &state.explorer.data else {
        ui.label(text(lang, "reports-exp-loading"));
        return;
    };
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            crumbs(e, lang, ui, out);
            periods(state, ui, out);
            ui.add_space(6.0);
            if e.perf.reviews == 0 {
                ui.label(text(lang, "reports-exp-no-reviews"));
            }
            explorer_charts::tiles(&e.perf, lang, ui);
            ui.add_space(8.0);
            ui.columns(2, |c| {
                explorer_charts::ratings(&e.perf, lang, &mut c[0]);
                explorer_charts::chart(&e.chart, lang, &mut c[1]);
            });
            item_history(e, lang, ui, out);
            subjects(e, lang, ui);
            rows(e, lang, ui, out);
        });
}

/// Draws the breadcrumb trail of the explorer, with a link to every part except the last.
pub(in super::super) fn crumbs(
    e: &Explorer,
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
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
                    .on_hover_text(text(lang, "reports-exp-crumb-hint"))
                    .clicked()
                {
                    send(out, ExplorerMsg::Open(scope.clone()));
                }
                let sep = "›";
                ui.label(sep);
            }
        }
    });
}

/// Draws the period buttons of the explorer and sends the chosen period.
pub(in super::super) fn periods(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    ui.horizontal(|ui| {
        for (p, key) in PERIODS {
            let label = text(lang, key);
            let r = ui.selectable_label(state.explorer.period == p, label.as_ref());
            let a11y = text_args(
                lang,
                "reports-exp-period-a11y",
                &[("label", label.as_ref())],
            );
            r.widget_info(|| WidgetInfo::labeled(Role::Button, true, a11y.clone()));
            if r.clicked() {
                send(out, ExplorerMsg::Period(p));
            }
        }
    });
}

/// Draws the buttons and the history for the item the explorer shows.
pub(in super::super) fn item_history(
    e: &Explorer,
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let Scope::Item(uid) = &e.scope else { return };
    ui.add_space(8.0);
    if kit::primary_button(ui, &text(lang, "reports-exp-open-item"))
        .on_hover_text(text(lang, "reports-exp-open-item-hint"))
        .clicked()
    {
        out.push(Msg::Browse(MsgBrowse::OpenItem(*uid)));
    }
    kit::section(ui, &text(lang, "reports-exp-every-review"));
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        if e.history.is_empty() {
            ui.weak(text(lang, "reports-exp-not-reviewed"));
        }
        let ratings = ["rating-again", "rating-hard", "rating-good", "rating-easy"];
        for h in &e.history {
            let name = ratings
                .get(usize::from(h.rating).saturating_sub(1))
                .map_or_else(|| "?".to_owned(), |k| text(lang, k).into_owned());
            ui.label(format!("{}  {name}", day_of(Some(h.at_ms))));
        }
    });
}
