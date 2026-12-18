#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The agent's connections, one question to a model, and what the agent reads and writes.
#![cfg_attr(not(unix), allow(dead_code, unused_imports))]
// Off Unix only the file-permission test is compiled out, so its helpers and imports go unused.
#![cfg_attr(not(unix), allow(dead_code, unused_imports))]

use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use studyfrog_agent::exam::{ExamResult, Verdict};
use studyfrog_agent::provider::{HttpRequest, HttpResponse, Message, Protocol, Provider, Role};
use studyfrog_agent::wiki::Change;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;
use studyfrog_service::agent::{Ask, ask, load_connections, save_providers, set_key};
use studyfrog_service::agent_vault::{apply_changes, exam_items, record_exam, wiki_context};
use studyfrog_service::create::IdSource;
use studyfrog_service::session::open_vault;

mod accepted_changes_are_applied_one_by_one_and_failures_do_not_stop_the_rest;
mod seen;

use seen::*;
