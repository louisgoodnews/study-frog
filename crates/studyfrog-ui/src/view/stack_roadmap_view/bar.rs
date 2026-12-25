//! The zoom bar and row description helper for the stack roadmap tab.
use eframe::egui;
use studyfrog_core::civil::{date_from_days, format_date};
use studyfrog_core::status::Status;

use crate::library_ui::LibraryMsg;
use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::Msg;
use crate::stack_roadmap::{RoadRow, ZOOMS};
use crate::stack_view_ui::StackViewMsg;
use crate::state::State;

/// Describes one roadmap row in words: whether it is a stack or an item, its title, its status and its start and end dates.
pub(super) fn describe(lang: &LangState, r: &RoadRow) -> String {
    let kind_key = if r.folder.is_some() {
        "ui-items-roadmap-kind-stack"
    } else {
        "ui-items-roadmap-kind-item"
    };
    let kind = label(lang, kind_key);
    let status_key = match r.status {
        Status::New => "ui-items-status-new",
        Status::Learning => "ui-items-status-learning",
        Status::Reviewing => "ui-items-status-reviewing",
        Status::Done => "ui-items-status-done",
        Status::Paused => "ui-items-status-paused",
    };
    let status = label(lang, status_key);
    let (a, b) = (
        format_date(date_from_days(r.start)),
        format_date(date_from_days(r.end)),
    );
    label_args(
        lang,
        "ui-items-roadmap-describe",
        &[
            ("kind", &kind),
            ("title", &r.title),
            ("status", &status),
            ("from", &a),
            ("to", &b),
        ],
    )
}

/// Draws the zoom buttons of the stack roadmap and sends the chosen zoom.
pub(super) fn zoom_bar(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal(|ui| {
        ui.label(label(&state.lang, "ui-items-roadmap-zoom"));
        for (z, zoom_key) in ZOOMS {
            let zoom_label = label(&state.lang, zoom_key);
            if ui
                .selectable_label(state.library.stack_view.zoom == z, zoom_label.as_ref())
                .clicked()
            {
                out.push(Msg::Library(LibraryMsg::Stack(StackViewMsg::Zoom(z))));
            }
        }
    });
}
