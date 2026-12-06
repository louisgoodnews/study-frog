#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Link resolution and the unreadable cases of documents.

mod document_common;

use document_common::*;

use studyfrog_core::uid::Uid;
use studyfrog_service::document::{load_document, resolve_link};
use studyfrog_service::session::{ServiceError, open_vault};

#[test]
fn unresolvable_and_unreadable_cases_are_reported() {
    let d = vault("errors");
    let (session, _) = open_vault(d.0.to_str().unwrap()).unwrap();
    assert!(matches!(
        load_document(&session, Uid(999)),
        Err(ServiceError::Invalid(_))
    ));
    assert_eq!(resolve_link(&session, "nothing here").unwrap(), None);
    assert_eq!(
        resolve_link(&session, "  beta ").unwrap(),
        Some(Uid(0xB)),
        "case and spaces do not matter"
    );
    assert_eq!(
        resolve_link(&session, "S").unwrap(),
        None,
        "stacks are not link targets"
    );
}
