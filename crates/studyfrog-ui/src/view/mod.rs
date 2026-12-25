//! Views: plain functions from `&State` to the messages the user's input produced.

/// Declares the modules in the list, several to a line, so the file stays short.
macro_rules! modules {
    ($($vis:vis mod $name:ident;)*) => { $($vis mod $name;)* };
}
modules! {
    pub(crate) mod mirror;
}
modules! {
    mod achievements; mod achievements_filter; mod agent; mod agent_chat; pub mod agent_chat_stream; mod agent_conn_test; mod agent_describe;
}
modules! {
    mod agent_exam; mod agent_mcp; pub mod agent_progress; mod agent_prompt_run; mod agent_prompts; mod agent_servers;
}
modules! {
    mod agent_staged; mod agent_wiki; mod backup; mod trash; mod bars; mod board; mod burger_menu; pub(crate) mod calendar;
}
modules! {
    mod calendar_day; mod calendar_grid; mod calendar_header; mod calendar_reviews; mod calendar_side;
}
modules! {
    mod calendar_timetable; mod calendar_week; pub mod canvas; pub mod canvas_edge; pub mod canvas_header;
}
modules! {
    pub mod canvas_paint; pub mod canvas_preview; mod case_view; pub mod choice_body; mod choice_editor; mod classroom;
}
modules! {
    mod classroom_chat; mod classroom_drawer; mod classroom_grade; mod classroom_saved; mod classroom_setup;
}
modules! {
    mod classroom_tasks; mod console; pub mod contrast; pub(crate) mod date_picker; pub mod diary; mod editor;
}
modules! {
    pub mod exam_card; pub mod exam_mcq; pub mod exam_mcq_view; pub mod exam_result; mod exam_scheduler; mod explorer;
}
modules! {
    mod explorer_charts; pub mod extract_panel; pub mod focus_bar; pub mod folders; mod games; mod grade_line;
}
modules! {
    pub mod help;
}
modules! {
    mod gradient_panel; mod graph; mod help_edit; mod help_tree; mod home; mod home_cards; mod home_hero;
}
modules! {
    mod home_ring; mod home_tour; pub(crate) mod homework; mod homework_form_view; mod homework_header;
}
modules! {
    pub(crate) mod homework_marks; mod icons; pub(crate) mod image; pub(crate) mod crop_view; pub(crate) mod resize_view; pub(crate) mod image_marks_view; pub(crate) mod image_marks_paint; mod item_details; mod item_fam;
}
modules! {
    pub mod item_stacks; mod items; pub(crate) mod kit; pub mod kit_card; pub mod learn_editor; mod library;
}
modules! {
    pub mod library_bulk; pub mod library_keys; mod library_pdfs; pub mod library_search; pub mod library_table;
}
modules! {
    mod match_controls; pub mod match_grid; mod match_victory; mod math_view; mod md_editor; mod memory; mod menus;
}
modules! {
    mod menus_search; mod mock_exam_view; mod modal; mod modal_answer_row; mod modal_create; mod modal_csv;
}
modules! {
    mod modal_edit_item; mod modal_fields; mod modal_formats; mod modal_found; pub mod modal_import;
}
modules! {
    mod modal_mock_format; pub mod modal_pdf_export; pub mod modal_pdf_preview; pub mod modal_size; mod modal_transfer;
}
modules! {
    mod modal_transfer_import; mod modal_transfer_preview; mod modal_unmark; mod navbar; mod navbar_history;
}
modules! {
    pub(crate) mod navbar_logo; pub mod notifications; pub mod occlusion_edit; pub mod occlusion_paint; mod pdf;
}
modules! {
    mod pdf_arrange; mod pdf_extract; pub mod pdf_highlight; mod pdf_notes; mod pdf_page; mod pdf_paint; mod pdf_side;
}
modules! {
    pub mod pdf_split; mod pdf_texture; mod pdf_touch; mod popup; mod preview; mod preview_rich; mod profiles;
}
modules! {
    mod prompt_builder; mod prompts_header; pub mod prompts_screen; pub mod rail; mod redesign_parts; mod report_cmrr; mod report_pacer;
}
modules! {
    mod report_rows; mod reports; mod reports_calibration; mod reports_cognitive; mod reports_cognitive_charts;
}
modules! {
    mod reports_fam; mod reports_habits; mod reports_header; pub(crate) mod reports_leeches; mod reports_runs;
}
modules! {
    mod reports_survival; mod reports_workload; mod run; mod run_card; pub(crate) mod run_comments;
}
modules! {
    mod run_diary_prompt; mod run_slow; mod run_strip; mod run_timer; mod screen_title; mod screens;
}
modules! {
    pub mod search_focus; mod session_form; pub mod settings; mod settings_appearance; pub mod settings_choice;
}
modules! {
    mod settings_files; pub mod settings_reading; pub mod settings_rehearsal_fsrs; mod settings_replay;
}
modules! {
    mod settings_tabs; mod setup; mod setup_how; mod setup_pacing; mod setup_review; mod setup_what; mod sidebar;
}
modules! {
    mod stack_achievements; mod stack_backlog_view; mod stack_board_view; mod stack_goals_view; mod stack_reports_view;
}
modules! {
    mod stack_roadmap_view; mod stack_summary_view; mod stack_tree_view; mod stack_view; pub mod status_ui;
}
modules! {
    mod studio_reference; mod subjects; mod summary; mod summary_items; pub mod tips; mod toast; mod tutorial;
}
modules! {
    pub(crate) mod vault_menu; mod welcome; pub(crate) mod widgets; pub(crate) mod window_frame; pub(crate) mod wizard;
}
modules! {
    mod zen; mod draw;
}
use crate::{appearance_ui::AppearanceMsg, msg::Msg, state::State};
use eframe::egui;

pub use draw::*;
