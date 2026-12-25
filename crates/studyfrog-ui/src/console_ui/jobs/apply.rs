use super::*;
use crate::view::help::{tr, tr_args};

/// Applies one message to the jobs editor's state and returns the effects the executor must run next.
pub(in super::super) fn apply(e: &mut JobsEditor, m: JobsMsg) -> Vec<JobsEffect> {
    match m {
        JobsMsg::Open => {}
        JobsMsg::Loaded(Ok(l)) => {
            e.rows = l.rows;
            e.errors = l.errors;
            e.python = l.python;
            e.scripts = l.scripts;
            e.adhoc_script = e.scripts.first().cloned().unwrap_or_default();
            e.dirty = false;
            e.notice = None;
            if let Some(i) = e.selected.filter(|i| *i < e.rows.len()) {
                return vec![JobsEffect::History(e.rows[i].name.clone())];
            }
        }
        JobsMsg::Loaded(Err(why)) => {
            e.notice = Some(tr_args("ui-misc-jobs-load-failed", &[("error", &why)]))
        }
        JobsMsg::Select(i) => {
            if i < e.rows.len() {
                e.selected = Some(i);
                return vec![JobsEffect::History(e.rows[i].name.clone())];
            }
        }
        JobsMsg::Enabled(i, on) => {
            if let Some(r) = e.rows.get_mut(i) {
                r.enabled = on;
                e.dirty = true;
            }
        }
        JobsMsg::Schedule(i, text) => {
            if let Some(r) = e.rows.get_mut(i) {
                r.schedule = text;
                e.dirty = true;
            }
        }
        JobsMsg::EventOn(i, event, on) => {
            if let Some(r) = e.rows.get_mut(i) {
                r.on.retain(|x| x != &event);
                if on {
                    r.on.push(event);
                }
                e.dirty = true;
            }
        }
        JobsMsg::Save => {
            return vec![JobsEffect::Save(e.rows.clone(), e.python.clone())];
        }
        JobsMsg::Saved(Ok(())) => {
            e.dirty = false;
            e.notice = Some(tr("ui-misc-jobs-saved"));
            return vec![JobsEffect::Load];
        }
        JobsMsg::Saved(Err(why)) => {
            e.notice = Some(tr_args("ui-editor-status-not-saved", &[("error", &why)]))
        }
        JobsMsg::HistoryLoaded(lines) => e.history = lines,
        JobsMsg::AdhocScript(s) => e.adhoc_script = s,
        JobsMsg::AdhocArgs(a) => e.adhoc_args = a,
        JobsMsg::NewName(n) => e.new_name = n,
        JobsMsg::NewScript(s) => e.new_script = s,
        JobsMsg::AddJob => {
            let name = e.new_name.trim().to_owned();
            if name.is_empty() || e.new_script.is_empty() {
                e.notice = Some(tr("ui-misc-jobs-need-name-script"));
            } else if e.rows.iter().any(|r| r.name == name) {
                e.notice = Some(tr_args("ui-misc-jobs-duplicate", &[("name", &name)]));
            } else {
                e.rows.push(JobRow {
                    name,
                    script: e.new_script.clone(),
                    args: Vec::new(),
                    schedule: String::new(),
                    on: Vec::new(),
                    timeout_secs: 60,
                    access: Access::Read,
                    enabled: true,
                    next_run: None,
                });
                e.selected = Some(e.rows.len() - 1);
                e.new_name.clear();
                e.dirty = true;
                e.notice = Some(tr("ui-misc-jobs-added"));
            }
        }
    }
    Vec::new()
}
