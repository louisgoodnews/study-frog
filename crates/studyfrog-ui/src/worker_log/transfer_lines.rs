use super::*;

/// Import and export outcomes, with their diagnostics.
pub(in super::super) fn transfer_lines(msg: &Msg, out: &mut Vec<(LogLevel, String)>) {
    let mut push = |level, text: String| {
        if out.len() < MOST_LINES {
            out.push((level, text));
        }
    };
    match msg {
        Msg::Import(MsgImport::Imported(Ok(o))) => {
            let r = &o.report;
            push(
                LogLevel::Info,
                format!(
                    "import: {} card(s) written, {} skipped",
                    r.created,
                    r.skipped.len()
                ),
            );
            r.skipped
                .iter()
                .for_each(|s| push(LogLevel::Warn, format!("import skipped: {s}")));
        }
        Msg::Library(LibraryMsg::Transfer(t)) => match t {
            TransferMsg::Exported(Ok(path)) => {
                push(LogLevel::Info, format!("export written to {path}"))
            }
            TransferMsg::Previewed(Ok(p)) => {
                p.warnings
                    .iter()
                    .for_each(|w| push(LogLevel::Warn, format!("import preview: {w}")));
            }
            TransferMsg::Imported(Ok(i)) => {
                let counts = (i.created, i.replaced, i.skipped);
                push(
                    LogLevel::Info,
                    format!(
                        "import: {} new, {} replaced, {} skipped",
                        counts.0, counts.1, counts.2
                    ),
                );
                i.notes
                    .iter()
                    .for_each(|n| push(LogLevel::Info, format!("import: {n}")));
            }
            _ => {}
        },
        _ => {}
    }
}

/// The log lines for one effect: what it answered and how long it took.
pub fn worker_events(label: &str, msgs: &[Msg], took_ms: u128) -> Vec<(LogLevel, String)> {
    let mut out = Vec::new();
    for msg in msgs {
        if let Some(e) = problem_of(msg) {
            out.push((LogLevel::Warn, format!("{label} failed: {e}")));
        }
        transfer_lines(msg, &mut out);
    }
    if took_ms >= SLOW_MS {
        out.push((LogLevel::Warn, format!("{label} took {took_ms} ms")));
    }
    out
}
