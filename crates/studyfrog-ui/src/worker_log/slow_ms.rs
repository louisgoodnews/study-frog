use super::*;

/// An effect slower than this is logged as a warning.
pub const SLOW_MS: u128 = 2_000;

/// Diagnostics kept per outcome, so one large import cannot flood the log.
pub(in super::super) const MOST_LINES: usize = 20;

/// A writer that keeps the first `left` bytes and then refuses, so naming an effect never formats
/// all of a large one.
pub(in super::super) struct Capped {
    pub(super) text: String,
    pub(super) left: usize,
}

impl std::fmt::Write for Capped {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        let take: String = s.chars().take(self.left).collect();
        self.left -= take.chars().count();
        self.text.push_str(&take);
        if self.left == 0 {
            Err(std::fmt::Error)
        } else {
            Ok(())
        }
    }
}

/// The effect's name: its variant, and the inner variants of the grouped ones (`Pdf.Render`).
pub fn effect_label(effect: &Effect) -> String {
    let mut c = Capped {
        text: String::new(),
        left: 48,
    };
    let _ = write!(c, "{effect:?}");
    let end = c
        .text
        .find(|ch: char| !(ch.is_alphanumeric() || ch == '(' || ch == '_'))
        .unwrap_or(c.text.len());
    let parts = c.text[..end].split('(');
    let mut names: Vec<&str> = parts
        .take_while(|p| p.starts_with(|ch: char| ch.is_ascii_uppercase()))
        .collect();
    // The per-area wrappers (`Vault(OpenVault)`) are not part of the name: it stays the variant's own.
    if names.len() > 1 && AREA_WRAPPERS.contains(&names[0]) {
        names.remove(0);
    }
    names.join(".")
}

/// The per-area wrapper variants of [`Effect`] (see `effect.rs`).
pub(in super::super) const AREA_WRAPPERS: [&str; 9] = [
    "Vault",
    "Import",
    "Backup",
    "Browse",
    "Editor",
    "Rehearsal",
    "Planner",
    "Assistant",
    "Reports",
];

/// The error a message carries, for the messages that answer an effect with a `Result`.
pub(in super::super) fn problem_of(msg: &Msg) -> Option<&str> {
    let e = match msg {
        Msg::Import(MsgImport::Imported(Err(e)))
        | Msg::Vault(MsgVault::VaultOpened(Err(e)))
        | Msg::Vault(MsgVault::VaultPolled(Err(e)))
        | Msg::Vault(MsgVault::AppSettingsSaved(Err(e)))
        | Msg::Browse(MsgBrowse::ItemsLoaded(Err(e)))
        | Msg::Browse(MsgBrowse::Created(Err(e)))
        | Msg::Rehearsal(MsgRehearsal::RunReady(Err(e)))
        | Msg::Rehearsal(MsgRehearsal::ItemLoaded(_, Err(e)))
        | Msg::Rehearsal(MsgRehearsal::Rerated(_, Err(e)))
        | Msg::Rehearsal(MsgRehearsal::StepRecorded(Err(e)))
        | Msg::Editor(MsgEditor::DocumentLoaded(_, Err(e)))
        | Msg::Editor(MsgEditor::Saved(Err(e)))
        | Msg::Graph(MsgGraph::GraphLoaded(Err(e)))
        | Msg::Reports(MsgReports::ReportsBuilt(Err(e)))
        | Msg::Reports(MsgReports::AchievementsChecked(Err(e)))
        | Msg::Pdf(
            PdfMsg::Opened(_, Err(e))
            | PdfMsg::Rendered(_, _, Err(e))
            | PdfMsg::TextLoaded(_, _, Err(e)),
        ) => e,
        Msg::Library(LibraryMsg::Transfer(
            TransferMsg::Exported(Err(e))
            | TransferMsg::ExampleSaved(Err(e))
            | TransferMsg::Previewed(Err(e))
            | TransferMsg::Imported(Err(e)),
        )) => e,
        _ => return None,
    };
    Some(e.as_str())
}
