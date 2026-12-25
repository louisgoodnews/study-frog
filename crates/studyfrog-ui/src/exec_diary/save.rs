//! Saving a diary draft: writing its file, reindexing the vault and reporting the refreshed entries.
use crate::msg::{Msg, MsgVault};

use std::fs;

use studyfrog_core::civil::format_date;
use studyfrog_core::meta::Meta;
use studyfrog_core::time::UnixMs;
use studyfrog_md::doc::{DiaryDoc, Doc};
use studyfrog_md::render::render_doc;
use studyfrog_md::ulid::compose_ulid;
use studyfrog_service::create::fresh_id_source;
use studyfrog_store::diary::list_all_diary_entries;
use studyfrog_store::poll::prime;
use studyfrog_store::reindex::reindex;

use super::draft::{determine_path, parse_stacks, parse_tags};
use crate::diary_msg::DiaryMsg;
use crate::diary_types::DiaryEditDraft;
use crate::exec::Worker;
use crate::view::help::{tr, tr_args};

/// Write a diary draft to its file, reindex the vault and report the refreshed entries.
pub(super) fn save_entry(w: &mut Worker, draft: DiaryEditDraft, now_ns: i64) -> Vec<Msg> {
    let Some(session) = &mut w.session else {
        return vec![Msg::Vault(MsgVault::Navigate(
            crate::state::Screen::Welcome,
        ))];
    };
    let now_ms = (now_ns / 1_000_000).max(0) as u64;
    let uid = match draft.uid {
        Some(u) => u,
        None => {
            let ids = fresh_id_source(now_ms).unwrap_or(studyfrog_service::create::IdSource {
                now_ms,
                random: [7; 10],
            });
            compose_ulid(ids.now_ms, ids.random)
        }
    };
    let path = determine_path(&session.root, &draft, uid);
    let diary_dir = session.root.join("diary");
    if let Err(e) = fs::create_dir_all(&diary_dir) {
        return vec![Msg::Diary(DiaryMsg::Saved(Err(tr_args(
            "diary-exec-mkdir-failed",
            &[("error", &e.to_string())],
        ))))];
    }
    let title_text = draft.title.trim().to_owned();
    let custom_title = if title_text.is_empty() {
        None
    } else {
        Some(title_text.clone())
    };
    let effective_title = custom_title.clone().unwrap_or_else(|| {
        tr_args(
            "diary-default-title-hint",
            &[("date", &format_date(draft.date))],
        )
    });
    let now_unix = UnixMs(now_ms as i64);
    let doc = DiaryDoc {
        meta: Meta {
            uid,
            title: effective_title,
            tags: parse_tags(&draft.tags),
            aliases: Vec::new(),
            created: Some(now_unix),
            updated: Some(now_unix),
        },
        date: draft.date,
        custom_title,
        study_minutes: draft.study_minutes,
        ratings: draft.ratings,
        runs: draft.runs,
        stacks: parse_stacks(&draft.stacks),
        items: draft.items,
        exams: draft.exams,
        body: draft.content,
        extra: Vec::new(),
    };
    let rendered = match render_doc(&Doc::Diary(doc)) {
        Ok(t) => t,
        Err(e) => {
            return vec![Msg::Diary(DiaryMsg::Saved(Err(tr_args(
                "diary-exec-render-failed",
                &[("error", &e.to_string())],
            ))))];
        }
    };
    let target = session.root.join(&path);
    if let Err(e) = fs::write(&target, rendered) {
        return vec![Msg::Diary(DiaryMsg::Saved(Err(tr_args(
            "diary-exec-write-failed",
            &[("error", &e.to_string())],
        ))))];
    }
    let _ = reindex(&mut session.conn, &session.root);
    session.poll = prime(&session.root).unwrap_or_default();
    let entries = list_all_diary_entries(&session.conn).unwrap_or_default();
    vec![
        Msg::Diary(DiaryMsg::EntriesLoaded(entries)),
        Msg::Diary(DiaryMsg::Saved(Ok(tr("diary-exec-saved")))),
    ]
}
