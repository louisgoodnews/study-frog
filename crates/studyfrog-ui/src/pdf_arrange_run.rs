//! The outcome of an arrange run: a saved copy, a split or an added file. A success closes the arrange; a failure keeps it
//! open with its message. Works on the state in place.

use crate::effect::Effect;
use crate::state::{Notice, NoticeKind, State};

/// The run has finished: a success closes the arrange; a failure keeps it open with the message.
pub(crate) fn finished(state: &mut State, text: Result<String, String>) -> Vec<Effect> {
    let notice = match text {
        Ok(t) => {
            if let Some(v) = state.pdf.as_mut() {
                v.mark_to_delete = None;
                v.arrange = None;
            }
            Notice {
                kind: NoticeKind::Info,
                text: t,
            }
        }
        Err(e) => {
            if let Some(a) = state.pdf.as_mut().and_then(|v| v.arrange.as_mut()) {
                a.confirm_delete = false;
                a.busy = false;
                a.message = Some(e.clone());
            }
            Notice {
                kind: NoticeKind::Error,
                text: e,
            }
        }
    };
    state.notice = Some(notice);
    Vec::new()
}

/// Formats a pluralized catalogue message from the active frame catalogue or English fallback.
fn tr_count_args(key: &str, count_name: &str, count: usize, pairs: &[(&str, &str)]) -> String {
    crate::view::image::with_catalogue(|c| {
        studyfrog_i18n::t_count_args(c, key, count_name, count, pairs)
    })
    .or_else(|| {
        crate::model::ui_language::with_english(|c| {
            studyfrog_i18n::t_count_args(c, key, count_name, count, pairs)
        })
    })
    .unwrap_or_else(|| key.to_owned())
}

/// One sentence describing a saved copy: its page count and path, and how many marks on turned pages were left out.
pub(crate) fn saved_text(s: &studyfrog_service::pdf_ops::SavedCopy) -> String {
    let base = tr_count_args("ui-pdf-arrange-saved", "n", s.pages, &[("path", &s.path)]);
    if s.skipped_marks > 0 {
        tr_count_args(
            "ui-pdf-arrange-saved-skipped",
            "n",
            s.skipped_marks,
            &[("base", &base)],
        )
    } else {
        base
    }
}
