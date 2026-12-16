//! The activity feed and the sub-stack rows of a stack's summary.

use super::*;

/// The verb for one activity entry: created, edited or rehearsed.
fn what(a: &Activity) -> &'static str {
    match a.what {
        Happened::Created => "created",
        Happened::Edited => "edited",
        Happened::Rehearsed => "rehearsed",
    }
}

/// The activity list: each recent change with its item link and how long ago it was.
pub(super) fn feed(s: &StackSummary, now_ms: i64, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if s.activity.is_empty() {
        ui.weak("No activity yet");
    }
    for a in &s.activity {
        ui.horizontal_wrapped(|ui| {
            if ui
                .link(&a.title)
                .on_hover_text("Opens this item.")
                .clicked()
            {
                out.push(Msg::Browse(MsgBrowse::OpenItem(a.uid)));
            }
            ui.weak(format!(
                "{} {}",
                what(a),
                crate::view::home::ago(now_ms, a.at_ms)
            ));
        });
    }
}

/// One sub-stack row: its link, status, progress and familiarity.
pub(super) fn substack(sub: &SubStack, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal_wrapped(|ui| {
        if ui
            .link(&sub.title)
            .on_hover_text("Opens this sub-stack.")
            .clicked()
        {
            out.push(Msg::Browse(MsgBrowse::Select(Selection::Stack(
                sub.folder.clone(),
            ))));
        }
        let familiarity = sub
            .percent
            .map_or("no history".to_owned(), |p| format!("familiarity {p} %"));
        ui.weak(format!(
            "{} - {} of {} done - {familiarity}",
            status_label(sub.status),
            sub.done,
            sub.total
        ));
    });
}
