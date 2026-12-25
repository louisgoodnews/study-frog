use super::*;

/// Everything the views render.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct State {
    /// Current screen.
    pub screen: Screen,
    /// Per-user settings (last and recent vaults).
    pub app: AppSettings,
    /// Text in the vault path field.
    pub path_input: String,
    /// The open vault, if any.
    pub vault: Option<VaultInfo>,
    /// Status-bar message.
    pub notice: Option<Notice>,
    /// Active picture edit state (crop, resize, annotate) and pending edited copy (EPIC-094).
    pub picture_edit: crate::image_ui::PictureEditState,
    /// The item the notice with this text opens (the notice shows an Open button while it is the one showing).
    pub notice_link: Option<(String, studyfrog_core::uid::Uid)>,
    /// A vault is being opened.
    pub opening: bool,
    /// A change check is running in the background.
    pub polling: bool,
    /// Ticks since the vault opened, to space out the reminder checks.
    pub reminder_ticks: u32,
    /// The stack browser.
    pub browser: Browser,
    /// The rehearse screen.
    pub rehearse: Box<Rehearse>,
    /// Seconds on the shell's monotonic clock, refreshed every frame.
    pub now: f64,
    /// The wall clock in Unix milliseconds, set from the system clock at the start of each frame.
    pub wall_ms: i64,
    /// The document open for editing.
    pub editor: Option<Box<Editor>>,
    /// The physical filesystem explorer.
    pub folders: crate::folders_types::FoldersState,
    /// The list of the library.
    pub library: crate::library_ui::LibraryState,
    /// The visit to the item on the page that is being timed.
    pub view: Option<crate::view_time::ViewTracker>,
    /// The link graph.
    pub graph: Option<GraphState>,
    /// The calendar.
    pub planner: Box<Planner>,
    /// The help screen.
    pub help: crate::help_types::HelpState,
    /// Where the user has been.
    pub history: crate::history::History,
    /// The import and export dialog.
    pub transfer: crate::transfer_ui::TransferState,
    /// The kanban board.
    pub kanban: Kanban,
    /// The open dialog.
    pub modal: Option<Modal>,
    /// Clickable in-app notifications.
    pub toasts: Vec<Toast>,
    /// A message to apply right after the one being handled.
    pub replay: Option<Box<crate::msg::Msg>>,
    /// A standard prompt being run through the assistant.
    pub prompt_run: Box<crate::prompt_run::PromptRun>,
    /// The Prompts tab: category, search and picked options.
    pub prompts_view: crate::prompts_ui::PromptsView,
    /// The Builder's editing: moved nodes and the last refused change (EPIC-095 slice 4).
    pub prompt_edit: crate::prompt_edit::EditView,
    /// The Builder's saved prompts: the name, the open prompt and the last notice (EPIC-095 slice 7).
    pub prompt_file: crate::prompt_file::PromptFile,
    /// Sidebar, menus, search and notifications.
    pub chrome: Chrome,
    /// The registered importers and card types.
    pub extensions: Extensions,
    /// The home screen's numbers (also the stack badges in the library).
    pub home: Option<HomeSummary>,
    /// The assistant screen.
    pub agent: Box<crate::agent_types::AgentState>,
    /// The user profiles.
    pub profiles: crate::profile_ui::ProfileState,
    /// Backing up and restoring.
    pub backup: crate::backup_ui::BackupState,
    /// The trash of the open vault (STORY-0327).
    pub trash: crate::trash_ui::TrashState,
    /// The teachers and subjects of the vault.
    pub subjects: crate::subjects_ui::SubjectsState,
    /// The latest reports.
    pub reports: Option<ReportBundle>,
    /// The performance explorer of the reports screen.
    pub explorer: crate::explorer_ui::ExplorerState,
    /// The latest achievement check.
    pub achievements: Option<AchievementReport>,
    /// Which achievements the achievements screen lists.
    pub achievements_filter: crate::achievements::Filter,
    /// The report was asked for by a view (the stack page) and not yet delivered.
    pub achievements_wanted: bool,
    /// The reading-speed test on the settings screen.
    pub reading_test: ReadingTest,
    /// The PDFs of the vault, for the library list.
    pub pdf_library: crate::pdf_library_types::PdfLibrary,
    /// The PDF open in the viewer.
    pub pdf: Option<Box<crate::pdf_types::PdfView>>,
    /// The diary screen and configuration.
    pub diary: crate::diary_types::DiaryState,
    /// The Console screen.
    pub console: crate::console_ui::ConsoleState,
    /// The active-recall workflows (EPIC-035).
    pub recall: Box<crate::recall_types::RecallState>,
    /// FrogCanvas 2D spatial concept board.
    pub canvas: Option<crate::canvas_types::CanvasState>,
    /// Split-screen PDF navigation and highlight overlay (EPIC-051).
    pub split_pdf: crate::pdf_types::SplitPdfView,
    /// Match Mode tile pairing recall drill (EPIC-053).
    pub match_state: Option<Box<crate::match_ui::MatchUiState>>,
    /// The Classroom screen: the session form and the lecture chat.
    pub classroom: crate::classroom_types::ClassroomState,
    /// The first-run setup wizard: open or not, its step and what its MiniLM step has read (STORY-0212).
    pub wizard: crate::view::wizard::types::WizardState,
    /// Personalized retained-complexity baseline for WIP authoring hints (EPIC-077, STORY-0252).
    pub complexity_profile: Option<types::ComplexityProfile>,
    /// Queued celebratory achievement unlock reveals (`STORY-0255`).
    pub unlock_queue: crate::achievements::UnlockQueue,
    /// Bio recording timeline, 24h summary, and check-in prompt state (`EPIC-078`, `STORY-0253`).
    pub bio: crate::setup::bio::BioUiState,
    /// The interface language: the catalogue in use (TASK-0371).
    pub lang: crate::model::ui_language::LangState,
}
