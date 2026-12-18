#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The MCP server's reports, diary, due queue, PDF pages and item schedules on a real vault, and that
//! none of them changes a file or a row of the index.

#[path = "../common/mod.rs"]
mod common;
#[path = "../mcp_common/mod.rs"]
mod mcp_common;
#[path = "../../../studyfrog-pdf/tests/common/mod.rs"]
mod pdfmake;
use mcp_common::*;

mod pdf_pages_come_with_their_text_and_nothing_anywhere_changes;
mod with_schedule;
#[allow(unused_imports)]
use pdf_pages_come_with_their_text_and_nothing_anywhere_changes::*;

use with_schedule::*;
