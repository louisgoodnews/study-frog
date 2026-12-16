//! Generating a mock exam from course notes (STORY-0186, STORY-0207): topic chunks, optional SLM
//! prompting across selected formats, grounding checks, template fallback, and assembly.

mod generate;
mod plan;
mod source;
mod types;

pub use generate::{generate, generate_with_mix, generate_with_plan};
pub use source::{chunks_of_markdown, chunks_of_pdf};
pub use types::{Ask, Generated};
