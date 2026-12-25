//! Performing the library's own effects: bulk edits, undo and the saved filters.

use studyfrog_core::time::UnixMs;
use studyfrog_service::bulk::{bulk_apply, bulk_undo};
use studyfrog_service::filters::{delete_filter, load_filters, save_filter};

use crate::exec::Worker;
use crate::library_bulk::{BulkMsg, LibraryEffect};
use crate::library_ui::LibraryMsg;
use crate::msg::Msg;
use crate::stack_view_ui::StackViewMsg;

/// Wraps a bulk library message as a library message.
fn msg(m: BulkMsg) -> Msg {
    Msg::Library(LibraryMsg::Bulk(m))
}

/// Perform one effect of the library and report what happened.
pub fn run(w: &mut Worker, effect: LibraryEffect, now_ns: i64) -> Msg {
    let now = UnixMs(now_ns / 1_000_000);
    let Some(s) = w.session.as_mut() else {
        return msg(BulkMsg::FiltersLoaded(Err(crate::view::help::tr(
            "ui-exec-no-vault",
        ))));
    };
    match effect {
        LibraryEffect::Recall(e) => crate::exec_recall::run(s, e, now_ns),
        LibraryEffect::Drill(items) => crate::exec_run::drill(s, &items, now_ns),
        LibraryEffect::ApplyRetention(folder, permille) => {
            let r = f32::from(permille) / 1000.0;
            let done = studyfrog_service::analytics_cmrr::apply_retention(s, folder.as_deref(), r)
                .map(Box::new)
                .map_err(|e| studyfrog_service::session::describe_service_error(&e));
            Msg::Explorer(crate::explorer_ui::ExplorerMsg::RetentionApplied(done))
        }
        LibraryEffect::LoadFilters => msg(BulkMsg::FiltersLoaded(Ok(load_filters(s)))),
        LibraryEffect::SaveFilter(f) => msg(BulkMsg::FiltersSaved(
            save_filter(s, f).map_err(|e| e.to_string()),
        )),
        LibraryEffect::DeleteFilter(name) => msg(BulkMsg::FiltersSaved(
            delete_filter(s, &name).map_err(|e| e.to_string()),
        )),
        LibraryEffect::Bulk(uids, edit) => msg(BulkMsg::Done(
            bulk_apply(s, &uids, &edit, now)
                .map(Box::new)
                .map_err(|e| e.to_string()),
        )),
        LibraryEffect::LoadSummary(folder, generation) => {
            let summary = studyfrog_service::stack_summary::stack_summary(&s.conn, &folder, now)
                .map(Box::new)
                .map_err(|e| e.to_string());
            Msg::Library(LibraryMsg::Stack(StackViewMsg::Loaded(
                folder, generation, summary,
            )))
        }
        LibraryEffect::Transfer(job) => crate::exec_transfer::run(w, job, now_ns),
        LibraryEffect::LoadGoals(folder, uid) => {
            let text = studyfrog_service::goals::load_goals(s, uid).map_err(|e| e.to_string());
            Msg::Library(LibraryMsg::Stack(StackViewMsg::GoalsLoaded(folder, text)))
        }
        LibraryEffect::SaveGoals(uid, text) => {
            let done = studyfrog_service::goals::save_goals(s, uid, &text, now)
                .map(Box::new)
                .map_err(|e| e.to_string());
            Msg::Library(LibraryMsg::Stack(StackViewMsg::GoalsSaved(done)))
        }
        LibraryEffect::SetStatus(uid, status) => {
            let done = studyfrog_service::set_status::set_status(s, uid, status, now)
                .map(Box::new)
                .map_err(|e| e.to_string());
            Msg::Library(LibraryMsg::Stack(StackViewMsg::StatusSet(done)))
        }
        LibraryEffect::MoveStack(src, dst_folder) => {
            let done = studyfrog_service::folder_ops::move_path(s, &src, &dst_folder)
                .map(|(info, _, plan)| Box::new((info, plan.src, plan.dst)))
                .map_err(|e| e.to_string());
            Msg::Library(LibraryMsg::Stack(StackViewMsg::Moved(done)))
        }
        LibraryEffect::AssignKeys => msg(BulkMsg::Done(
            studyfrog_service::item_keys::assign_missing_keys(s, now)
                .map(Box::new)
                .map_err(|e| e.to_string()),
        )),
        LibraryEffect::Undo(snapshot) => msg(BulkMsg::Undone(
            bulk_undo(s, &snapshot)
                .map(Box::new)
                .map_err(|e| e.to_string()),
        )),
    }
}

/// Write the calibrated-start switch into the vault's settings file and return the refreshed vault.
pub fn set_calibrated_start(w: &mut Worker, on: bool) -> Msg {
    let done = match w.session.as_mut() {
        None => Err(crate::view::help::tr("ui-exec-no-vault")),
        Some(s) => studyfrog_service::srs_setting::apply_calibrated_start(s, on)
            .map(Box::new)
            .map_err(|e| studyfrog_service::session::describe_service_error(&e)),
    };
    Msg::Srs(crate::app_settings_ui::SrsMsg::CalibratedStartApplied(done))
}

/// Write a deck's presentation into its `_stack.toml` and return the refreshed vault.
pub fn set_presentation(
    w: &mut Worker,
    folder: &str,
    p: studyfrog_core::presentation::Presentation,
) -> Msg {
    let done = match w.session.as_mut() {
        None => Err(crate::view::help::tr("ui-exec-no-vault")),
        Some(s) => studyfrog_service::stack_presentation::set_presentation(s, folder, p)
            .map(Box::new)
            .map_err(|e| studyfrog_service::session::describe_service_error(&e)),
    };
    Msg::Library(LibraryMsg::Stack(StackViewMsg::Presentation(
        crate::stack_view_ui::presentation::PresentationMsg::Applied(done),
    )))
}

/// Turn a deck's format comparison on or off in its `_stack.toml` and return the refreshed vault.
pub fn set_format_comparison(w: &mut Worker, folder: &str, on: bool) -> Msg {
    let done = match w.session.as_mut() {
        None => Err(crate::view::help::tr("ui-exec-no-vault")),
        Some(s) => studyfrog_service::format_compare::set_format_comparison(s, folder, on)
            .map(Box::new)
            .map_err(|e| studyfrog_service::session::describe_service_error(&e)),
    };
    Msg::Library(LibraryMsg::Stack(StackViewMsg::FormatSwitch(
        crate::stack_view_ui::format_switch::FormatMsg::Applied(done),
    )))
}

/// Read the case studies of a stack for the case-study view.
pub fn load_cases(w: &mut Worker, folder: Option<String>) -> Msg {
    let done = match w.session.as_ref() {
        None => Err(crate::view::help::tr("ui-exec-no-vault")),
        Some(s) => studyfrog_service::case_items::load_case_studies(s, folder.as_deref())
            .map_err(|e| studyfrog_service::session::describe_service_error(&e)),
    };
    Msg::Case(crate::setup::case::CaseMsg::Loaded(done))
}
