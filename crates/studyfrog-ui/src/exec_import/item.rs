//! Creating items: the create dialog's item, and the creating use cases that report the vault.
use studyfrog_service::create::{IdSource, fresh_id_source};
use studyfrog_service::create_more::{NewItem, NewKind};
use studyfrog_service::session::{ServiceError, VaultInfo, VaultSession};
use studyfrog_service::track::{DueDate, create_tracked};

use super::ids;
use crate::exec::Worker;
use crate::modal::{CreateOutcome, ModalMsg};
use crate::msg::{Msg, MsgBrowse};
use crate::view::choice_body::{AnswerType, answer_type_name};

/// The tags, parent folder, extra stacks and due date that a new item is created with.
type ItemOpts<'a> = (
    &'a [String],
    Option<&'a str>,
    Option<&'a str>,
    Option<&'a DueDate>,
);

/// Create one item from the create dialog.
pub fn create_item(
    w: &mut Worker,
    kind: NewKind,
    [title, text, answer, hint]: [&str; 4],
    (tags, parent, also_in, due): ItemOpts<'_>,
    (priority, difficulty, answer_type): (
        Option<studyfrog_core::priority::Priority>,
        Option<studyfrog_core::event::Difficulty>,
        AnswerType,
    ),
    now_ns: i64,
) -> Msg {
    let Some(session) = &mut w.session else {
        return Msg::Modal(ModalMsg::Created(Err(crate::view::help::tr(
            "ui-exec-no-vault",
        ))));
    };
    let item = NewItem {
        answer_type: (answer_type != AnswerType::Open).then(|| answer_type_name(answer_type)),
        source: None,
        kind,
        title,
        text,
        answer,
        hint,
        tags,
        parent,
        priority,
        difficulty,
        also_in,
    };
    let result = ids(now_ns)
        .and_then(|ids| create_tracked(session, &item, due, ids))
        .map(|t| {
            Box::new(CreateOutcome {
                info: t.info,
                created: t.created,
                warnings: t.warnings,
            })
        })
        .map_err(|e| e.to_string());
    Msg::Modal(ModalMsg::Created(result))
}

/// Run a creating use case with fresh ids and report the refreshed vault.
pub fn create(
    w: &mut Worker,
    now_ns: i64,
    f: impl FnOnce(&mut VaultSession, IdSource) -> Result<VaultInfo, ServiceError>,
) -> Msg {
    let Some(session) = &mut w.session else {
        return Msg::Browse(MsgBrowse::Created(Err(crate::view::help::tr(
            "ui-exec-no-vault",
        ))));
    };
    let result = fresh_id_source(u64::try_from(now_ns / 1_000_000).unwrap_or(0))
        .and_then(|ids| f(session, ids));
    Msg::Browse(MsgBrowse::Created(result.map_err(|e| e.to_string())))
}
