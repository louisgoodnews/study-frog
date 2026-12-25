//! The search hits of the help screen: one button per page that mentions the query.

use eframe::egui;
use studyfrog_service::help::Hit;

use super::{send, tr_lang, tr_lang_args};
use crate::help_types::HelpMsg;
use crate::model::ui_language::LangState;
use crate::msg::Msg;

/// The hits of a search, or a note that no page mentions the query; a click opens the page.
pub(super) fn hits(
    lang: &LangState,
    hits: &[Hit],
    query: &str,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    if hits.is_empty() {
        ui.weak(tr_lang_args(
            lang,
            "ui-misc-help-no-hits",
            &[("query", query.trim())],
        ));
    }
    for h in hits {
        let text = format!("{}\n{}", h.title, h.snippet);
        let width = ui.available_width();
        let button = egui::Button::new(text)
            .min_size(egui::vec2(width, 0.0))
            .wrap();
        if ui
            .add(button)
            .on_hover_text(tr_lang(lang, "ui-misc-help-open-hint"))
            .clicked()
        {
            send(out, HelpMsg::Open(h.page.clone()));
        }
    }
}
