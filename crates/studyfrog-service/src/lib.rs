//! Application services: composes the domain crates (store, srs, rehearsal) into use cases. No GUI, no business rules of its own beyond orchestration.

mod contrast_save;
mod create_choice;
mod exam_gen_judge;
mod explore_types;
mod folder_ops_exec;
mod folder_ops_links;
mod folder_ops_path;
mod folder_ops_rollback;
mod folder_ops_walk;
mod format_log;
mod help_pages;
mod inline_sync_apply;
mod match_text;
mod pdf_export_doc;
mod pdf_export_exec;
mod pdf_export_plan;
mod pdf_export_scope;
mod xfer_files;
mod xfer_refs;

#[path = "module_index_a.rs"]
mod index_a;
#[path = "module_index_b.rs"]
mod index_b;

pub use index_a::*;
pub use index_b::*;
