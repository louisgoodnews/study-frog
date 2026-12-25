//! The activity feed and the sub-stack rows of a stack's summary.

use super::*;
use crate::model::ui_language::{LangState, label, label_args};
use std::borrow::Cow;

/// The verb for one activity entry: created, edited or rehearsed.
fn what<'a>(lang: &'a LangState, a: &Activity) -> Cow<'a, str> {
    let key = match a.what {
        Happened::Created => "ui-items-summary-what-created",
        Happened::Edited => "ui-items-summary-what-edited",
        Happened::Rehearsed => "ui-items-summary-what-rehearsed",
    };
    label(lang, key)
}

/// The activity list: each recent change with its item link and how long ago it was.
pub(super) fn feed(
    lang: &LangState,
    s: &StackSummary,
    now_ms: i64,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    if s.activity.is_empty() {
        ui.weak(label(lang, "ui-items-summary-no-activity"));
    }
    for a in &s.activity {
        ui.horizontal_wrapped(|ui| {
            if ui
                .link(&a.title)
                .on_hover_text(label(lang, "ui-items-open-item-hint"))
                .clicked()
            {
                out.push(Msg::Browse(MsgBrowse::OpenItem(a.uid)));
            }
            ui.weak(format!(
                "{} {}",
                what(lang, a),
                crate::view::home::ago(lang, now_ms, a.at_ms)
            ));
        });
    }
}

/// One sub-stack row: its link, status, progress and familiarity.
pub(super) fn substack(lang: &LangState, sub: &SubStack, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal_wrapped(|ui| {
        if ui
            .link(&sub.title)
            .on_hover_text(label(lang, "ui-items-open-substack-hint"))
            .clicked()
        {
            out.push(Msg::Browse(MsgBrowse::Select(Selection::Stack(
                sub.folder.clone(),
            ))));
        }
        let familiarity = sub.percent.map_or_else(
            || label(lang, "ui-items-summary-no-history").into_owned(),
            |p| {
                label_args(
                    lang,
                    "ui-items-summary-familiarity",
                    &[("percent", &p.to_string())],
                )
            },
        );
        ui.weak(label_args(
            lang,
            "ui-items-summary-substack-line",
            &[
                ("status", status_label(sub.status)),
                ("done", &sub.done.to_string()),
                ("total", &sub.total.to_string()),
                ("familiarity", &familiarity),
            ],
        ));
    });
}
