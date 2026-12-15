//! Views: plain functions from `&State` to the messages the user's input produced.
mod achievements;
mod agent;
mod agent_chat;
pub mod agent_chat_stream;
mod agent_conn_test;
mod agent_describe;
mod agent_exam;
mod agent_mcp;
pub mod agent_progress;
mod agent_prompt_run;
mod agent_prompts;
mod agent_servers;
mod agent_staged;
mod agent_wiki;
mod backup;
mod bars;
mod board;
mod burger_menu;
pub(crate) mod calendar;
mod calendar_day;
mod calendar_grid;
mod calendar_header;
mod calendar_reviews;
mod calendar_side;
mod calendar_timetable;
mod calendar_week;
pub mod canvas;
pub mod canvas_edge;
pub mod canvas_header;
pub mod canvas_paint;
pub mod canvas_preview;
mod case_view;
pub mod choice_body;
mod choice_editor;
mod classroom;
mod classroom_chat;
mod classroom_drawer;
mod classroom_grade;
mod classroom_saved;
mod classroom_setup;
mod classroom_tasks;
mod console;
pub mod contrast;
pub(crate) mod date_picker;
pub mod diary;
mod editor;
pub mod exam_card;
pub mod exam_mcq;
pub mod exam_mcq_view;
pub mod exam_result;
mod exam_scheduler;
mod explorer;
mod explorer_charts;
pub mod extract_panel;
pub mod focus_bar;
pub mod folders;
mod games;
mod grade_line;
mod gradient_panel;
mod graph;
mod help;
mod help_edit;
mod help_tree;
mod home;
mod home_cards;
mod home_hero;
mod home_ring;
mod home_tour;
pub(crate) mod homework;
mod homework_form_view;
mod homework_header;
pub(crate) mod homework_marks;
mod icons;
pub(crate) mod image;
mod item_details;
mod item_fam;
pub mod item_stacks;
mod items;
pub(crate) mod kit;
pub mod kit_card;
pub mod learn_editor;
mod library;
pub mod library_bulk;
pub mod library_keys;
mod library_pdfs;
pub mod library_search;
pub mod library_table;
mod match_controls;
pub mod match_grid;
mod match_victory;
mod math_view;
mod md_editor;
mod memory;
mod menus;
mod menus_search;
mod mock_exam_view;
mod modal;
mod modal_answer_row;
mod modal_create;
mod modal_csv;
mod modal_edit_item;
mod modal_fields;
mod modal_formats;
mod modal_found;
pub mod modal_import;
mod modal_mock_format;
pub mod modal_pdf_export;
pub mod modal_pdf_preview;
pub mod modal_size;
mod modal_transfer;
mod modal_transfer_import;
mod modal_transfer_preview;
mod modal_unmark;
mod navbar;
mod navbar_history;
pub(crate) mod navbar_logo;
pub mod notifications;
pub mod occlusion_edit;
pub mod occlusion_paint;
mod pdf;
mod pdf_arrange;
mod pdf_extract;
pub mod pdf_highlight;
mod pdf_notes;
mod pdf_page;
mod pdf_paint;
mod pdf_side;
pub mod pdf_split;
mod pdf_texture;
mod pdf_touch;
mod popup;
mod preview;
mod preview_rich;
mod profiles;
mod prompts_header;
pub mod prompts_screen;
pub mod rail;
mod redesign_parts;
mod report_cmrr;
mod report_pacer;
mod report_rows;
mod reports;
mod reports_calibration;
mod reports_cognitive;
mod reports_cognitive_charts;
mod reports_fam;
mod reports_habits;
mod reports_header;
pub(crate) mod reports_leeches;
mod reports_runs;
mod reports_survival;
mod reports_workload;
mod run;
mod run_card;
pub(crate) mod run_comments;
mod run_diary_prompt;
mod run_slow;
mod run_strip;
mod run_timer;
mod screen_title;
mod screens;
pub mod search_focus;
mod session_form;
pub mod settings;
mod settings_appearance;
pub mod settings_choice;
mod settings_files;
pub mod settings_reading;
pub mod settings_rehearsal_fsrs;
mod settings_replay;
mod settings_tabs;
mod setup;
mod setup_how;
mod setup_pacing;
mod setup_review;
mod setup_what;
mod sidebar;
mod stack_achievements;
mod stack_backlog_view;
mod stack_board_view;
mod stack_goals_view;
mod stack_reports_view;
mod stack_roadmap_view;
mod stack_summary_view;
mod stack_tree_view;
mod stack_view;
pub mod status_ui;
mod studio_reference;
mod subjects;
mod summary;
mod summary_items;
pub mod tips;
mod toast;
mod tutorial;
pub(crate) mod vault_menu;
mod welcome;
pub(crate) mod widgets;
pub(crate) mod window_frame;
pub(crate) mod wizard;
mod zen;
use crate::{appearance_ui::AppearanceMsg, msg::Msg, state::State};
use eframe::egui;
/// Draw the whole window for `state`.
pub fn draw(state: &State, ui: &mut egui::Ui) -> Vec<Msg> {
    let mut out = Vec::new();
    image::set_vault_root(ui.ctx(), state.vault.as_ref().map(|v| v.root.as_str()));
    window_frame::frame(ui);
    navbar::draw(state, ui, &mut out);
    zen::keys(ui, &mut out);
    // Zen mode leaves out the sidebar and the status bar; the page takes their room.
    if !crate::zen::active(state) {
        sidebar::draw(state, ui, &mut out);
        bars::status(state, ui, &mut out);
    }
    let page = egui::Frame::central_panel(ui.style()).inner_margin(egui::Margin::symmetric(20, 14));
    egui::CentralPanel::default()
        .frame(page)
        .show(ui, |ui| screens::draw_screen(state, ui, &mut out));
    if ui.input(|i| i.key_pressed(egui::Key::F1)) {
        out.push(Msg::Help(crate::help_types::HelpMsg::ForScreen));
    }
    let zoom = |key| ui.input(|i| i.modifiers.command && !i.modifiers.alt && i.key_pressed(key));
    for (key, m) in [
        (egui::Key::Plus, AppearanceMsg::ZoomStep(1)),
        (egui::Key::Equals, AppearanceMsg::ZoomStep(1)),
        (egui::Key::Minus, AppearanceMsg::ZoomStep(-1)),
        (egui::Key::Num0, AppearanceMsg::ZoomReset),
    ] {
        if zoom(key) {
            out.push(Msg::Appearance(m));
        }
    }
    let alt = |key| ui.input(|i| i.modifiers.alt && i.key_pressed(key));
    for (key, m) in [
        (egui::Key::ArrowLeft, crate::history::HistoryMsg::Back),
        (egui::Key::ArrowRight, crate::history::HistoryMsg::Forward),
    ] {
        if alt(key) {
            out.push(Msg::Chrome(crate::chrome::ChromeMsg::History(m)));
        }
    }
    tutorial::panel(state, ui, &mut out);
    toast::draw(state, ui, &mut out);
    focus_bar::done_card(state, ui, &mut out);
    contrast::window(state, ui, &mut out);
    modal::draw(state, ui, &mut out);
    burger_menu::draw(state, ui, &mut out);
    out
}
