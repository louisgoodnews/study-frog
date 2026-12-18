#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Hover explanations for text buttons (STORY-0189), checked by scanning the source. A button call is
//! explained when its chain gives it `on_hover_text` (or a `view::tips` text), or when it is bound to a
//! name that is added with such a chain. A new button without an explanation fails the test.

use std::fs;
use std::path::{Path, PathBuf};

mod caller_hover;
mod used_with_hover;
#[allow(unused_imports)]
use used_with_hover::*;

use caller_hover::*;
