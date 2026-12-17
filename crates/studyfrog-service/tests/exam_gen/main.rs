#![allow(clippy::unwrap_used)]
//! Tests for format-aware exam generation and grounding (STORY-0186, STORY-0207).

use studyfrog_rehearsal::curriculum_build::ExamItemFormat;
use studyfrog_rehearsal::exam_format::{
    MixMode, default_format_mix, format_index, section_heading,
};
use studyfrog_rehearsal::mock_exam::validate_mock_exam;
use studyfrog_service::exam_gen::{chunks_of_markdown, generate, generate_with_mix};

mod generate_with_mix_accepts_grounded_select_items_from_model;
mod notes;

use notes::*;
