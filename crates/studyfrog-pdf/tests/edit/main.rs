#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Page operations, properties and annotations in a copy.

#[path = "../common/mod.rs"]
mod common;
mod marks;
mod pages;
mod props;
mod ranges;

use common::bytes;
use studyfrog_pdf::edit::PageSpec;
use studyfrog_pdf::text::pdf_page_text;

fn first_word(b: &[u8], page: usize) -> String {
    pdf_page_text(&bytes(b.to_vec()), page).unwrap().words[0]
        .text
        .clone()
}

fn spec(source: usize, page: usize, rotate: i32) -> PageSpec {
    PageSpec {
        source,
        page,
        rotate,
    }
}
