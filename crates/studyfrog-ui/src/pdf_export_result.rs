//! The result of a PDF export: the form records it, the viewer opens the file, and a toast and a notice say so.
//! Works on the state in place.

use crate::effect::Effect;
use crate::modal::{Modal, Toast, ToastAction};
use crate::model::ui_language::{label, label_args, label_count_args};
use crate::notify_types::NotifyTarget;
use crate::pdf_export_types::PdfExportState;
use crate::pdf_types::PdfView;
use crate::state::{Notice, NoticeKind, Screen, State};

/// Takes the export dialog's form out, records the result in it, and puts it back.
pub(crate) fn exported(
    state: &mut State,
    result: Result<studyfrog_service::pdf_export::PdfExportOutcome, String>,
) -> Vec<Effect> {
    let Some(Modal::PdfExport(mut form)) = state.modal.take() else {
        return Vec::new();
    };
    let fx = record(state, &mut form, result);
    state.modal = Some(Modal::PdfExport(form));
    fx
}

/// Clears the busy flag and records an export outcome: on success it shows the exported file and a toast.
fn record(
    state: &mut State,
    form: &mut PdfExportState,
    result: Result<studyfrog_service::pdf_export::PdfExportOutcome, String>,
) -> Vec<Effect> {
    form.busy = false;
    match result {
        Ok(outcome) => {
            let dest_str = outcome.destination.display().to_string();
            let pages =
                label_count_args(&state.lang, "ui-pdf-preview-pages", "n", outcome.pages, &[]);
            let items = label_count_args(
                &state.lang,
                "ui-pdf-preview-items",
                "n",
                outcome.item_count,
                &[],
            );
            let summary = label_args(
                &state.lang,
                "ui-pdf-export-summary",
                &[("pages", &pages), ("items", &items), ("path", &dest_str)],
            );
            form.status = Some(summary.clone());
            form.error = None;
            let default_stem = label(&state.lang, "ui-pdf-export-default-stem");
            let stem = outcome
                .destination
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or(default_stem.as_ref())
                .to_string();
            state.pdf = Some(Box::new(PdfView {
                mark_to_delete: None,
                title: stem,
                path: dest_str.clone(),
                page: 0,
                color: "yellow".to_owned(),
                ..Default::default()
            }));
            let expires_ms = Some(state.wall_ms + 10_000);
            state.toasts.push(Toast {
                title: label(&state.lang, "ui-pdf-export-toast-title").into_owned(),
                detail: label_args(
                    &state.lang,
                    "ui-pdf-export-toast-detail",
                    &[("path", &dest_str)],
                ),
                action: ToastAction::OpenPdf(dest_str),
                expires_ms,
            });
            crate::notify::push_in_place(
                state,
                (NoticeKind::Info, summary),
                Some(NotifyTarget::Screen(Screen::Pdf)),
            )
        }
        Err(e) => {
            let msg = label_args(&state.lang, "ui-pdf-export-failed", &[("error", &e)]);
            form.error = Some(msg.clone());
            state.notice = Some(Notice {
                kind: NoticeKind::Error,
                text: msg,
            });
            Vec::new()
        }
    }
}
