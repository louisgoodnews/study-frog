//! The "Extract" panel of the PDF screen: make a note from pages or a selection, and the list of
//! what was already made from this PDF.
use crate::msg::{Msg, MsgVault};

use eframe::egui;
use studyfrog_store::overview::StackRow;

use crate::agent_types::AgentMsg;
use crate::model::ui_language::{LangState, label};
use crate::pdf_extract_types::ExtractMsg;
use crate::pdf_types::{PdfMsg, PdfView};
use crate::state::Screen;

mod draft;
mod form;
mod pictures;
mod sourced;

use pictures::pictures;

/// Push an extract message onto the output list of the panel.
fn send(out: &mut Vec<Msg>, m: ExtractMsg) {
    out.push(Msg::Pdf(PdfMsg::Extract(m)));
}

/// Draw the panel.
pub fn draw(
    view: &PdfView,
    stacks: &[StackRow],
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ui.strong(label(lang, "ui-pdf-extract-heading"));
    ui.weak(label(lang, "ui-pdf-extract-intro"));
    form::form(view, stacks, lang, ui, out);
    pictures(view, lang, ui, out);
    draft::draft(view, lang, ui, out);
    assistant(view, lang, ui, out);
    sourced::sourced(view, lang, ui, out);
}

/// Hand the pages to the assistant as extra reading.
fn assistant(view: &PdfView, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.separator();
    let last = view.extract.last.unwrap_or(view.page).max(view.page);
    if ui
        .button(label(lang, "ui-pdf-extract-assistant"))
        .on_hover_text(label(lang, "ui-pdf-extract-assistant-hint"))
        .clicked()
    {
        out.push(Msg::Agent(AgentMsg::UsePdfPages(
            view.path.clone(),
            view.page,
            last,
        )));
        out.push(Msg::Vault(MsgVault::Navigate(Screen::Agent)));
    }
}
