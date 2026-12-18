#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The supplied help pages, their links and search, and the user's pages in `wiki/`.

use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use studyfrog_service::help::{
    PAGES, PageRef, UserPage, broken_links, resolve, search, supplied, title_of,
};
use studyfrog_service::help_user::{
    delete_user_page, free_name, list_user_pages, name_problem, save_user_page,
};
use studyfrog_service::session::open_vault;

mod help_dir;
mod the_wiki_folder_is_not_indexed_as_items;

use help_dir::*;
