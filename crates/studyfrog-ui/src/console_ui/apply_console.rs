use super::*;
use crate::model::ui_language::label_args;

/// Apply one message to the console.
pub fn apply_console(c: &mut ConsoleState, m: ConsoleMsg, now: f64) {
    match m {
        ConsoleMsg::Edit(text) => c.input = text,
        ConsoleMsg::Submit => {
            let line = std::mem::take(&mut c.input).trim().to_owned();
            c.history_at = None;
            if line.is_empty() {
                return;
            }
            if c.history.last() != Some(&line) {
                c.history.push(line.clone());
            }
            push(
                c,
                Entry {
                    at: now,
                    kind: EntryKind::Command,
                    text: line.clone(),
                },
            );
            c.outbox.push(line);
        }
        ConsoleMsg::Older => step_history(c, true),
        ConsoleMsg::Newer => step_history(c, false),
        ConsoleMsg::Clear => c.entries.clear(),
        ConsoleMsg::Line(line) => {
            for e in entries_of(&line, now) {
                push(c, e);
            }
        }
        ConsoleMsg::Search(query) => c.search = query,
        _ => {}
    }
}

/// The console's part of `update`: the state is changed in place.
pub fn update(state: &mut State, m: ConsoleMsg) -> Vec<Effect> {
    let now = state.now;
    match m {
        ConsoleMsg::StudioSelectTab(_)
        | ConsoleMsg::StudioCloseTab(_)
        | ConsoleMsg::StudioNewTab
        | ConsoleMsg::StudioEditCode(_)
        | ConsoleMsg::StudioOpenScript(_)
        | ConsoleMsg::StudioSaveScript(_)
        | ConsoleMsg::StudioRunScript
        | ConsoleMsg::StudioSetFilter(_)
        | ConsoleMsg::StudioToggleExpanded
        | ConsoleMsg::StudioRefreshList => {
            crate::script_studio_exec::apply_studio_msg(state, m);
        }
        ConsoleMsg::Wiki(w) => crate::script_studio::wiki_panel::apply(&mut state.console, w),
        ConsoleMsg::OpenJobs => return jobs::open(state),
        ConsoleMsg::Jobs(j) => return jobs::update(state, j),
        ConsoleMsg::ExportLog => {
            let text = crate::console_ui::lines::export_text(&state.console);
            return vec![Effect::Console(ConsoleEffect::Export(text))];
        }
        ConsoleMsg::Exported(Ok(path)) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Info,
                text: label_args(&state.lang, "ui-misc-console-exported", &[("path", &path)]),
            });
        }
        ConsoleMsg::Exported(Err(why)) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Error,
                text: label_args(
                    &state.lang,
                    "ui-misc-console-export-failed",
                    &[("error", &why)],
                ),
            });
        }
        _ => apply_console(&mut state.console, m, now),
    }
    Vec::new()
}
