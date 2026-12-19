#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! TASK-0205: every standard prompt is complete and its worked example is accepted by the importer.

use studyfrog_core::plan::ItemKind;
use studyfrog_service::prompts::{
    PROMPTS, example_of, file_name, file_text, prompt_of, prompt_with, prompts,
};
use studyfrog_service::prompts_meta::{
    CATEGORIES, PromptCategory, category_name, category_of, params_of,
};
use studyfrog_service::xfer_adapters::CSV_LAYOUT;
use studyfrog_service::xfer_csv_map::{CsvOptions, read_csv};

mod choice_examples;
mod every_prompt_has_a_category_and_every_category_has_prompts;
mod intake;
mod there_are_thirteen_prompts_with_a_title_and_a_summary;
