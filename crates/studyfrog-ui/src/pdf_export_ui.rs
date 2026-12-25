//! State updates, transitions, and effects for the PDF export dialog. Works on the state in place; the result of an
//! export is in `pdf_export_result.rs`.

use crate::effect::Effect;
use crate::modal::Modal;
use crate::model::ui_language::{LangState, label};
use crate::pdf_effect::PdfEffect;
use crate::pdf_export_types::{
    PdfExportJob, PdfExportMsg, PdfExportState, default_destination, default_pdf_export_state,
    resolve_destination_path,
};
use crate::state::State;

/// Marks the form as previewing and starts a preview export with its target and options.
fn request_preview(form: &mut PdfExportState) -> Vec<Effect> {
    form.previewing = true;
    vec![Effect::Pdf(PdfEffect::Export(PdfExportJob::Preview {
        target: form.target.clone(),
        options: form.options.clone(),
    }))]
}

/// Checks the destination name, resolves it against the vault, and starts the export, or reports that no name was given.
fn handle_submit(
    vault: Option<&crate::state::VaultInfo>,
    lang: &LangState,
    form: &mut PdfExportState,
) -> Vec<Effect> {
    let dest_str = form.destination.trim();
    if dest_str.is_empty() {
        form.error = Some(label(lang, "ui-pdf-export-need-dest").into_owned());
        return Vec::new();
    }
    let dest = resolve_destination_path(vault, dest_str);
    form.busy = true;
    form.error = None;
    vec![Effect::Pdf(PdfEffect::Export(PdfExportJob::Export {
        target: form.target.clone(),
        options: form.options.clone(),
        destination: dest,
    }))]
}

/// Runs `f` on the open export form; does nothing when no export dialog is open.
fn with_form(state: &mut State, f: impl FnOnce(&mut PdfExportState) -> Vec<Effect>) -> Vec<Effect> {
    match state.modal.as_mut() {
        Some(Modal::PdfExport(form)) => f(form),
        _ => Vec::new(),
    }
}

/// Changes one option of the form and asks for a new preview.
fn set_option(state: &mut State, f: impl FnOnce(&mut PdfExportState)) -> Vec<Effect> {
    with_form(state, |form| {
        f(form);
        request_preview(form)
    })
}

/// Opens the export dialog for `target` with its default destination, and requests its preview.
fn open(state: &mut State, target: studyfrog_service::pdf_export::ExportTarget) -> Vec<Effect> {
    let dest = default_destination(state, &target);
    let mut form = default_pdf_export_state(target, dest);
    let fx = request_preview(&mut form);
    state.modal = Some(Modal::PdfExport(Box::new(form)));
    fx
}

/// Applies one export dialog message to the state in place and returns its effects.
pub(crate) fn apply(state: &mut State, msg: PdfExportMsg) -> Vec<Effect> {
    match msg {
        PdfExportMsg::Open(target) => open(state, target),
        PdfExportMsg::Close => {
            state.modal = None;
            Vec::new()
        }
        PdfExportMsg::Exported(result) => crate::pdf_export_result::exported(state, result),
        PdfExportMsg::Submit => match state.modal.as_mut() {
            Some(Modal::PdfExport(form)) => handle_submit(state.vault.as_ref(), &state.lang, form),
            _ => Vec::new(),
        },
        PdfExportMsg::SetPageSize(size) => set_option(state, |f| f.options.page_size = size),
        PdfExportMsg::SetMargins(m) => set_option(state, |f| f.options.margins = m),
        PdfExportMsg::SetFontSize(size) => set_option(state, |f| f.options.font_size = size),
        PdfExportMsg::SetTitlePage(v) => set_option(state, |f| f.options.title_page = v),
        PdfExportMsg::SetToc(v) => set_option(state, |f| f.options.table_of_contents = v),
        PdfExportMsg::SetPageNumbers(v) => set_option(state, |f| f.options.page_numbers = v),
        PdfExportMsg::SetShowAnswers(v) => set_option(state, |f| f.options.show_answers = v),
        PdfExportMsg::EditDestination(dest) => with_form(state, |f| {
            f.destination = dest;
            f.error = None;
            Vec::new()
        }),
        PdfExportMsg::BrowseDestination => with_form(state, |_| {
            vec![Effect::Pdf(PdfEffect::Export(PdfExportJob::Browse))]
        }),
        PdfExportMsg::DestinationPicked(picked) => with_form(state, |f| {
            if let Some(dest) = picked {
                f.destination = dest;
                f.error = None;
            }
            Vec::new()
        }),
        PdfExportMsg::PreviewReady(result) => with_form(state, |f| {
            f.previewing = false;
            match result {
                Ok(p) => {
                    f.preview = Some(p);
                    f.error = None;
                }
                Err(e) => {
                    f.error = Some(e);
                    f.preview = None;
                }
            }
            Vec::new()
        }),
    }
}
