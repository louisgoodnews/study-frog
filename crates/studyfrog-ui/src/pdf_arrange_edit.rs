//! The plan edits of the arrange dialog: each one returns the arrange it makes, or nothing when it cannot. Pure.

use crate::pdf_arrange_plan::{delete, rotate, shift, start_keeping};
use crate::pdf_arrange_types::{Arrange, ArrangeMsg};
use crate::pdf_types::PdfView;

/// The arrange after one edit; `None` when the edit does not apply (the caller keeps the arrange as it was).
pub(crate) fn edit(a: Arrange, msg: &ArrangeMsg, view: &PdfView) -> Option<Arrange> {
    match msg {
        ArrangeMsg::Select(i) => Some(Arrange {
            confirm_delete: false,
            selected: Some(*i),
            ..a
        }),
        ArrangeMsg::Rotate(by) => rotate(&a, *by),
        ArrangeMsg::AskDelete => Some(Arrange {
            confirm_delete: true,
            ..a
        }),
        ArrangeMsg::KeepPage => Some(Arrange {
            confirm_delete: false,
            ..a
        }),
        ArrangeMsg::Delete => delete(&a),
        ArrangeMsg::Move(by) => shift(&a, *by),
        ArrangeMsg::Undo => {
            let mut undo = a.undo.clone();
            let plan = undo.pop()?;
            Some(Arrange {
                plan,
                undo,
                message: None,
                ..a
            })
        }
        ArrangeMsg::Reset => Some(Arrange {
            confirm_delete: false,
            sources: vec![view.path.clone()],
            ..start_keeping(&a, view)
        }),
        ArrangeMsg::Name(n) => Some(Arrange {
            confirm_delete: false,
            name: n.clone(),
            ..a
        }),
        ArrangeMsg::Ranges(r) => Some(Arrange {
            confirm_delete: false,
            ranges: r.clone(),
            ..a
        }),
        ArrangeMsg::IncludeMarks(on) => Some(Arrange {
            confirm_delete: false,
            include_marks: *on,
            ..a
        }),
        ArrangeMsg::Property(p, text) => {
            let mut props = a.props.clone();
            props[*p as usize] = text.clone();
            Some(Arrange { props, ..a })
        }
        _ => None,
    }
}
