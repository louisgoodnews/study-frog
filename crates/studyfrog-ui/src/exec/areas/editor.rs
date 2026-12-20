use super::*;

/// The `Editor` effects (see `effect/editor.rs`).
pub fn editor(w: &mut Worker, e: EffectEditor, now_ns: i64) -> Vec<Msg> {
    let msg = match e {
        EffectEditor::LoadGraph => exec_doc::load_graph_msg(w),
        EffectEditor::LoadDocument(uid) => exec_doc::load_document_msg(w, uid),
        EffectEditor::SaveDocument { path, doc, hash } => {
            exec_doc::save_document_msg(w, &path, &doc, hash, now_ns)
        }
        EffectEditor::ResolveLink(target) => exec_doc::resolve_link_msg(w, target),
    };
    vec![msg]
}

/// The `Rehearsal` effects (see `effect/rehearsal.rs`).
pub fn rehearsal(w: &mut Worker, e: EffectRehearsal, now_ns: i64) -> Vec<Msg> {
    let msg = match e {
        EffectRehearsal::RecordView(v) => return crate::exec_items::record_view(w, v, now_ns),
        EffectRehearsal::PreviewQueue { plan, mode } => preview(w, plan, mode, now_ns),
        EffectRehearsal::StartRun { plan, mode } => exec_run::start(w, plan, mode, now_ns),
        EffectRehearsal::Rerate { item, expected, to } => exec_run::rerate(w, item, expected, to),
        EffectRehearsal::LoadItem(uid) => exec_run::load_item(w, uid),
        EffectRehearsal::LogConversion {
            item,
            run,
            from,
            to,
        } => exec_run::log_conversion(w, item, run, from, to, now_ns),
        EffectRehearsal::RecordStep { ctx, out } => exec_run::record(w, &ctx, &out, now_ns),
    };
    vec![msg]
}

/// The `Planner` effects (see `effect/planner.rs`).
pub fn planner(w: &mut Worker, e: EffectPlanner, now_ns: i64) -> Vec<Msg> {
    let msg = match e {
        EffectPlanner::LoadSessions => return exec_plan::load_sessions(w, now_ns),
        EffectPlanner::SaveSession(s) => exec_plan::save(w, s, now_ns),
        EffectPlanner::DeleteSession(id) => exec_plan::delete(w, id),
        EffectPlanner::CancelOccurrence(id, date) => exec_plan::skip(w, id, date),
        EffectPlanner::SaveTimetable(entry) => exec_plan::save_timetable(w, entry, now_ns),
        EffectPlanner::DeleteTimetable(id) => exec_plan::delete_timetable(w, id),
        EffectPlanner::LoadBoard => exec_plan::load_board(w, now_ns),
        EffectPlanner::BoardCommand(op) => exec_plan::board_command(w, &op, now_ns),
        EffectPlanner::ExamSched(e) => super::super::exam_sched::run(w, e, now_ns),
    };
    vec![msg]
}

/// The `Reports` effects (see `effect/reports.rs`).
pub fn reports(w: &mut Worker, e: EffectReports, now_ns: i64) -> Vec<Msg> {
    let msg = match e {
        EffectReports::BuildReports => exec_run::reports(w, now_ns),
        EffectReports::Explore { scope, period } => exec_run::explorer(w, (scope, period), now_ns),
        EffectReports::CheckAchievements => exec_run::achievements(w, now_ns),
        EffectReports::RunFormatSuggestion(run) => exec_run::format_suggestion(w, run),
    };
    vec![msg]
}
