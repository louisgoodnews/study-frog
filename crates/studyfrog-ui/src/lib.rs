//! GUI layer: renders state and dispatches to domain crates; pure core (`state`, `msg`, `effect`, `update`) knows nothing of egui.
/// Declares the modules in the list, several to a line, so the crate root stays short.
macro_rules! modules {
    ($($vis:vis mod $name:ident;)*) => { $($vis mod $name;)* };
}
modules! {
    pub mod achievements; pub mod agent_chat; pub mod agent_conn; pub mod agent_conn_test; pub mod agent_conn_types;
}
modules! {
    pub mod agent_mcp_types; pub mod agent_run; pub mod agent_types; pub mod agent_ui; pub mod app; pub mod app_settings_ui;
}
modules! {
    pub mod app_shot; pub mod appearance_ui; pub mod backup_ui; pub mod trash_ui; pub mod browse; pub mod calendar_mode; pub mod canvas; pub mod chrome;
}
modules! {
    pub mod classroom_types; pub mod classroom_ui; pub mod classroom_work_ui; pub mod cli; pub mod color_science; pub mod console_link;
}
modules! {
    pub mod console_ui; pub mod contrast; pub mod control_client; pub mod control_cmd; pub mod control_conn; pub mod control_engine;
}
modules! {
    pub mod control_events; pub mod control_exam; pub mod control_help; pub mod control_logs; pub mod control_parse; pub mod control_parts;
}
modules! {
    pub mod control_plan; pub mod control_policy; pub mod control_reply; pub mod control_setup; pub mod control_socket;
}
modules! {
    pub mod control_state; pub mod control_stdio; pub mod control_token; pub mod control_window; pub mod control_words;
}
modules! {
    pub mod control_words_items; pub mod deadline_ui; pub mod diary_apply; pub mod diary_filter; pub mod diary_msg; pub mod diary_prompt;
}
modules! {
    pub mod diary_scales; pub mod diary_scales_more; pub mod diary_settings_apply; pub mod diary_types; pub mod diary_ui;
}
modules! {
    pub mod edit_form; pub mod editor; mod editor_edit; pub mod editor_leave; pub mod editor_save; pub mod effect; pub mod exam_ui;
}
modules! {
    pub mod exec; pub mod explorer_ui; pub mod focus_timer; pub mod focus_ui; pub mod folders_browse; pub mod folders_nav;
}
modules! {
    pub mod folders_tree; pub mod folders_types; pub mod folders_ui; pub mod graph; mod help_edit; pub mod help_types; pub mod help_ui;
}
modules! {
    pub mod history; pub mod home_ui; pub mod homework_apply; pub mod homework_form; pub mod homework_msg; pub mod homework_submit;
}
modules! {
    pub mod homework_update; pub mod hooks; pub mod host; pub mod image_ui; pub mod images; pub mod import_ui; pub mod item_look;
}
modules! {
    pub mod item_look_apca; pub mod kanban; pub mod kanban_msg; pub mod learn_editor; pub mod library_bulk; pub mod library_columns;
}
modules! {
    pub mod library_search; pub mod library_sort; pub mod library_ui; pub mod logs_ui; pub mod match_ui; pub mod mcp_analytics;
}
modules! {
    pub mod mcp_client_ui; pub mod mcp_diary_pdf; pub mod mcp_extract; pub mod mcp_prompts; pub mod mcp_reports; pub mod mcp_search;
}
modules! {
    pub mod mcp_stdio; pub mod mcp_structural; pub mod mcp_tool_calls; pub mod mcp_ui; pub mod mcp_vault; pub mod mcp_vault_read;
}
modules! {
    pub mod mcp_write; pub mod md_edit; pub mod md_edit_table; pub mod md_lists; pub mod md_macros; pub mod md_macros_more; pub mod modal;
}
modules! {
    pub mod modal_apply; mod modal_discard; pub mod modal_form; pub mod modal_mark; pub mod modal_submit; pub mod modal_types;
}
modules! {
    pub mod fonts;
    pub mod model; pub mod msg; pub mod nav; pub mod notify; pub mod notify_types; pub mod occlusion_ui; pub mod pdf_arrange_edit;
}
modules! {
    pub mod pdf_arrange_plan; pub mod pdf_arrange_run; pub mod pdf_arrange_types; pub mod pdf_arrange_ui; pub mod pdf_cache;
}
modules! {
    pub mod pdf_draft_types; pub mod pdf_draft_ui; pub mod pdf_effect; pub mod pdf_export_result; pub mod pdf_export_types;
}
modules! {
    pub mod pdf_export_ui; pub mod pdf_extract_pictures; pub mod pdf_extract_types; pub mod pdf_extract_ui; pub mod pdf_library_types;
}
modules! {
    pub mod pdf_library_ui; pub mod pdf_link; pub mod pdf_link_types; pub mod pdf_link_ui; pub mod pdf_load; pub mod pdf_mark_types;
}
modules! {
    pub mod pdf_marks_make; pub mod pdf_marks_ui; pub mod pdf_names; pub mod pdf_select; pub mod pdf_split_ui; pub mod pdf_types;
}
modules! {
    pub mod crop_geometry; pub mod resize_geometry; pub mod image_marks_ui;
}
modules! {
    pub mod pdf_ui; pub mod picture_budget; pub mod picture_cache; pub mod picture_card; pub mod picture_load; pub mod picture_decode; pub mod picture_schedule; pub mod picture_worker; pub mod plan_msg; pub mod planner; pub mod planner_ops; pub mod planner_rehearse; pub mod planner_reviews;
}
modules! {
    pub mod poll_ui; pub mod profile_ui; pub mod prompt_edit; pub mod prompt_file; pub mod prompt_run; pub mod prompts_ui; pub mod quit_ui; pub mod reading_test;
}
modules! {
    pub mod recall_types; pub mod recall_ui; pub mod rehearsal_edit; pub mod rehearsal_edit_doc; pub mod reminder_ui; pub mod reports;
}
modules! {
    pub mod review; pub mod run_clock; pub mod run_progress; pub mod run_results; pub mod run_state; pub mod run_time; pub mod run_update;
}
modules! {
    pub mod runtime; pub mod script_client; pub mod script_events; pub mod script_socket; pub mod script_studio;
}
modules! {
    pub mod script_studio_exec; pub mod session_form; pub mod setup; pub mod setup_fam; pub mod setup_form; pub mod setup_pacing;
}
modules! {
    pub mod speech_choice; pub mod speech_chooser; pub mod stack_backlog; pub mod stack_goals; pub mod stack_mark_ui;
}
modules! {
    pub mod stack_roadmap; pub mod stack_tabs; pub mod stack_view_ui; pub mod state; pub mod subjects_ui; pub mod summary; pub mod theme;
}
modules! {
    pub mod theme_apply; pub mod theme_hue; pub mod theme_space; pub mod theme_tokens; pub mod timetable_form; pub mod transfer_csv;
}
modules! {
    pub mod transfer_found; pub mod transfer_types; pub mod transfer_ui; pub mod tutorial; pub mod typo; pub mod update; pub mod vault_ui;
}
modules! {
    pub mod view; pub mod view_time; pub mod window_watch; pub mod worker_log; pub mod zen;
}
pub use canvas::{exec as exec_canvas, types as canvas_types, ui as canvas_ui};

modules! {
    pub mod exec_agent; pub mod exec_backup; pub mod exec_trash; pub mod exec_diary; pub mod exec_doc;
    pub mod exec_exam; pub mod exec_folders; pub mod exec_help; pub mod exec_homework;
    pub mod exec_import; pub mod exec_items; pub mod exec_learn; pub mod exec_library;
    pub mod exec_log; pub mod exec_mark; pub mod exec_mcp; pub mod exec_pdf;
    pub mod exec_pdf_export; pub mod exec_pdf_items; pub mod exec_pdf_library; pub mod exec_plan;
    pub mod exec_profile; pub mod exec_prompts; pub mod exec_recall; pub mod exec_report_csv;
    pub mod exec_run; pub mod exec_transfer; pub mod exec_worker; pub mod control_log; pub mod control_stop; pub mod control_loop;
}
#[cfg(unix)]
pub mod script_cli;
#[cfg(unix)]
pub mod script_launch;
#[cfg(unix)]
pub mod script_runner;
pub use app::{RunOptions, run, run_with};
