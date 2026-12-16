//! The "Extract" panel of the PDF screen: make a note from pages or a selection, and the list of
//! what was already made from this PDF.
use crate::msg::{Msg, MsgVault};

use eframe::egui;
use studyfrog_store::overview::StackRow;

use crate::agent_types::AgentMsg;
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
pub fn draw(view: &PdfView, stacks: &[StackRow], ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.strong("Make a note from the text");
    ui.weak("The note keeps a link back to the page.");
    form::form(view, stacks, ui, out);
    pictures(view, ui, out);
    draft::draft(view, ui, out);
    assistant(view, ui, out);
    sourced::sourced(view, ui, out);
}

/// Hand the pages to the assistant as extra reading.
fn assistant(view: &PdfView, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.separator();
    let last = view.extract.last.unwrap_or(view.page).max(view.page);
    let hint = "Opens the assistant with these pages as extra reading; nothing is sent until you press Send";
    if ui
        .button("Ask the assistant about these pages")
        .on_hover_text(hint)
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
