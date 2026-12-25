//! The Reports tab of a stack: its familiarity and the items it knows least, from the same report as the global screen.
use crate::msg::MsgBrowse;
use crate::msg::MsgVault;

use crate::model::ui_language::{label, label_args};
use crate::msg::Msg;
use crate::state::{Screen, State};
use eframe::egui;

/// The tab.
pub fn draw(state: &State, folder: &str, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    let Some(b) = &state.reports else {
        ui.label(label(lang, "ui-items-reports-loading"));
        return;
    };
    let Some(g) = b.familiarity.stacks.iter().find(|g| g.folder == folder) else {
        ui.weak(label(lang, "ui-items-reports-empty"));
        return;
    };
    crate::view::kit::section(ui, &label(lang, "ui-items-fam-heading"));
    let value = g.percent.map_or_else(
        || label(lang, "ui-items-reports-no-history").into_owned(),
        |p| format!("{p} %"),
    );
    ui.label(label_args(
        lang,
        "ui-items-reports-stack-familiarity",
        &[
            ("name", &g.name),
            ("value", &value),
            ("items", &g.items.to_string()),
        ],
    ));
    if g.least.is_empty() {
        ui.weak(label(lang, "ui-items-reports-no-item-history"));
    }
    ui.label(label(lang, "ui-items-reports-least-heading"));
    for row in &g.least {
        ui.horizontal_wrapped(|ui| {
            if ui
                .link(&row.title)
                .on_hover_text(label(lang, "ui-items-open-item-hint"))
                .clicked()
            {
                out.push(Msg::Browse(MsgBrowse::OpenItem(row.uid)));
            }
            ui.weak(format!("{} % - {}", row.percent, row.drivers));
        });
    }
    ui.add_space(8.0);
    if let Some(p) = crate::view::report_pacer::of_stack(state, folder) {
        crate::view::kit::section(ui, &label(lang, "ui-items-exam-pacer"));
        crate::view::report_pacer::draw(p, ui);
    }
    let a = &b.analytics;
    if let Some(c) = a.plan.cmrr.stacks.iter().find(|c| c.folder == folder) {
        crate::view::kit::section(ui, &label(lang, "ui-items-reports-cmrr"));
        crate::view::report_cmrr::draw(&c.report, c.current, Some(folder), &c.title, ui, out);
    }
    let mine = |f: &str| crate::view::reports_leeches::in_stack(f, folder);
    let leeches: Vec<_> = a.leeches.iter().filter(|r| mine(&r.folder)).collect();
    let pairs: Vec<_> = a
        .pairs
        .iter()
        .filter(|p| mine(&p.folders.0) || mine(&p.folders.1))
        .collect();
    crate::view::reports_leeches::lists(&leeches, &pairs, ui, out);
    ui.add_space(8.0);
    if ui
        .button(label(lang, "ui-items-reports-open-all"))
        .on_hover_text(label(lang, "ui-items-reports-open-all-hint"))
        .clicked()
    {
        out.push(Msg::Vault(MsgVault::Navigate(Screen::Reports)));
    }
}
