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

/// One sentence describing a saved copy: its page count and path, and how many marks on turned pages were left out.
pub(crate) fn saved_text(s: &studyfrog_service::pdf_ops::SavedCopy) -> String {
    let skipped = if s.skipped_marks > 0 {
        format!(" {} marks on turned pages were left out.", s.skipped_marks)
    } else {
        String::new()
    };
    format!("Saved {} pages to {}.{skipped}", s.pages, s.path)
}
