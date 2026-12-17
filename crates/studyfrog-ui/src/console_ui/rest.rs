use super::*;

/// Appends an entry to the console output, dropping the oldest entries beyond the maximum.
pub(in crate::console_ui) fn push(c: &mut ConsoleState, e: Entry) {
    c.entries.push(e);
    let over = c.entries.len().saturating_sub(MAX_ENTRIES);
    c.entries.drain(..over);
}

/// Moves through the command history, older or newer, and fills the input with the entry reached, clearing it past the newest.
pub(in crate::console_ui) fn step_history(c: &mut ConsoleState, older: bool) {
    let n = c.history.len();
    let at = match (c.history_at, older) {
        (None, true) if n > 0 => Some(n - 1),
        (Some(i), true) => Some(i.saturating_sub(1)),
        (Some(i), false) if i + 1 < n => Some(i + 1),
        _ => None,
    };
    c.history_at = at;
    c.input = at
        .and_then(|i| c.history.get(i).cloned())
        .unwrap_or_default();
}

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
                text: format!("The console log was written to {path}."),
            });
        }
        ConsoleMsg::Exported(Err(why)) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Error,
                text: format!("Could not write the console log: {why}"),
            });
        }
        _ => apply_console(&mut state.console, m, now),
    }
    Vec::new()
}
