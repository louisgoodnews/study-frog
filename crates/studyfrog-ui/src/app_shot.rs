//! `--screenshot FILE [--screen NAME] [--size WxH]`: open the window, go to a screen, save a picture of it as a
//! PNG and exit. For looking at the real rendering without a person at the keyboard.
pub mod canvas;
pub mod exam;
pub mod pdf;
pub mod recall;
pub mod stack_menu;
mod window;
use crate::msg::MsgBrowse;
use crate::msg::MsgRehearsal;
use crate::msg::MsgVault;

use std::path::PathBuf;

use eframe::egui;

use crate::model::{Model, apply};
use crate::msg::Msg;
use crate::state::Screen;

/// Frames to wait for the vault to open and its data to load before going to the screen.
const SETTLE: u32 = 40;
/// Frames to wait on the screen before taking the picture.
const DRAW: u32 = 40;
/// Frames after going to `run` before its run is started (the count of matching items must have arrived).
const START: u32 = 10;

/// What to capture.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Shot {
    /// Where to write the PNG.
    pub path: PathBuf,
    /// The screen: `home`, `library`, `rehearse`, `settings`, `help`, `calendar`, `board`, `reports`, `agent`, or
    /// `run` (opens Rehearse and starts a run of everything), `exam-setup`, `exam` (an exam with a draft answer),
    /// `exam-result` (an exam answered to the end), `reports:<tab>` (a tab of the reports: `performance`, `memory`,
    /// `familiarity`, `calibration`, `cognitive`, `runs`, `habits`, `leeches`, `workload`, `bio`), `stack:<folder>`, `stack-menu:<folder>` (that stack's More actions menu open, STORY-0260) or `item:<ULID>`, `achievements:<folder>|global` (filtered), `prompts:<category>` (the item page), `extract:<ULID>` (a note's sync preview), `run-answer` (a run with the first answer shown), `focus`, `focus-done` (the focus timer), `contrast:<ULID>,<ULID>` and `compare:<ULID>,<ULID>` (a contrastive drill,
    /// fresh or matched and checked), `pdf:<path>[@<zoom>][+pages]` (the PDF viewer, `app_shot_pdf`),
    /// `pdf-ink:<path>[@<zoom>]` (the same in write mode, with one stroke drawn on the page);
    /// `None` keeps the first screen.
    pub screen: Option<String>,
    /// Frames drawn so far.
    pub frames: u32,
    /// Frames the picture was held back for the PDF viewer's renders.
    pub waited: u32,
    /// The theme to take the picture in, whatever the saved settings say (nothing is saved).
    pub theme: Option<studyfrog_core::appearance::ThemeChoice>,
    /// The window's size in points asked for with `--size`, restored when the desktop maximises the new window.
    pub size: Option<(u32, u32)>,
}

/// The theme named on the command line: `dark`, `light` or `system`.
pub fn theme_arg(word: &str) -> Option<studyfrog_core::appearance::ThemeChoice> {
    studyfrog_core::appearance::theme_from_name(word)
}

fn screen_named(name: &str) -> Option<Screen> {
    Some(match name {
        "home" => Screen::Home,
        "library" => Screen::Library,
        "rehearse" => Screen::Rehearse,
        "settings" => Screen::Settings,
        "help" => Screen::Help,
        "calendar" => Screen::Calendar,
        "homework" => Screen::Homework,
        "board" => Screen::Board,
        "reports" => Screen::Reports,
        "diary" => Screen::Diary,
        "agent" => Screen::Agent,
        "prompts" => Screen::Prompts,
        "console" => Screen::Console,
        "achievements" => Screen::Achievements,
        "graph" => Screen::Graph,
        "canvas" => Screen::Canvas,
        "match" => Screen::Match,
        "classroom" => Screen::Classroom,
        "folders" => Screen::Folders,
        "run" | "run-answer" | "run-long" | "learn-editor" => Screen::Rehearse,
        "script-jobs" | "studio-code" => Screen::Console,
        _ => return None,
    })
}

fn go(model: &mut Model, name: &str) -> Vec<crate::effect::Effect> {
    if name == "run-long" {
        return self::recall::mock::long_run(model);
    }
    if name == "studio-code" {
        self::recall::mock::studio_code_demo(model);
        return Vec::new();
    }
    if name == "script-jobs" {
        self::recall::mock::script_jobs_demo(model);
        return Vec::new();
    }
    if name == "learn-editor" {
        self::recall::mock::learn_editor_demo(model);
        return Vec::new();
    }
    if let Some(fx) = self::recall::memory_setup(model, name) {
        return fx;
    }
    if let Some(which) = name.strip_prefix("memory:") {
        let mut fx = apply(model, Msg::Vault(MsgVault::Navigate(Screen::Rehearse)));
        model.state.browser.selection = crate::state::Selection::Stack(which.to_owned());
        fx.extend(apply(
            model,
            Msg::Memory(crate::setup::memory::MemoryMsg::Start),
        ));
        return fx;
    }
    if let Some(fx) = self::recall::setup(model, name) {
        return fx;
    }
    if let Some(fx) = self::pdf::setup(model, name) {
        return fx;
    }
    if let Some(fx) = self::pdf::ink_setup(model, name) {
        return fx;
    }
    if let Some(word) = name.strip_prefix("prompts:") {
        use studyfrog_service::prompts_meta::{CATEGORIES, category_name};
        let mut fx = apply(model, Msg::Vault(MsgVault::Navigate(Screen::Prompts)));
        let c = CATEGORIES
            .iter()
            .copied()
            .find(|c| category_name(*c).eq_ignore_ascii_case(word));
        let m = crate::prompts_ui::PromptsMsg::Category(c);
        fx.extend(apply(model, Msg::Prompts(m)));
        return fx;
    }
    if let Some(which) = name.strip_prefix("achievements:") {
        let mut fx = apply(model, Msg::Vault(MsgVault::Navigate(Screen::Achievements)));
        let stacks = model
            .state
            .vault
            .as_ref()
            .map(|v| v.overview.stacks.clone());
        let uid = stacks
            .unwrap_or_default()
            .into_iter()
            .find(|s| s.folder == which);
        let filter = uid.map_or(crate::achievements::Filter::Global, |s| {
            crate::achievements::Filter::Stack(studyfrog_md::ulid::format_ulid(s.uid))
        });
        let m = crate::achievements::AchievementsMsg::Filter(filter);
        fx.extend(apply(model, Msg::Achievements(m)));
        return fx;
    }
    if let Some(stack) = name.strip_prefix("canvas:") {
        return self::canvas::setup(model, stack);
    }
    if let Some(fx) = self::stack_menu::go(model, name) {
        return fx;
    }
    if let Some(uid) = name
        .strip_prefix("item:")
        .and_then(studyfrog_md::ulid::parse_ulid)
    {
        return apply(model, Msg::Browse(MsgBrowse::OpenItem(uid)));
    }
    if let Some(tab) = name
        .strip_prefix("reports:")
        .and_then(crate::explorer_ui::tab_named)
    {
        let mut fx = apply(model, Msg::Vault(MsgVault::Navigate(Screen::Reports)));
        fx.extend(apply(
            model,
            Msg::Explorer(crate::explorer_ui::ExplorerMsg::Tab(tab)),
        ));
        return fx;
    }
    if name.starts_with("exam") {
        return self::exam::setup(model);
    }
    if name == "create" {
        return apply(model, Msg::Modal(crate::modal_types::ModalMsg::OpenCreate));
    }
    if name == "homework-new" {
        // The homework screen with its create dialog open.
        let mut fx = apply(model, Msg::Vault(MsgVault::Navigate(Screen::Homework)));
        fx.extend(apply(
            model,
            Msg::Homework(crate::homework_msg::HomeworkMsg::New),
        ));
        return fx;
    }
    if name == "wizard" {
        // The first-run setup wizard, opened as Settings opens it ("Run the setup again").
        return apply(
            model,
            Msg::Wizard(crate::view::wizard::types::WizardMsg::Start),
        );
    }
    screen_named(name).map_or_else(Vec::new, |s| {
        apply(model, Msg::Vault(MsgVault::Navigate(s)))
    })
}

pub(crate) fn save(path: &std::path::Path, image: &egui::ColorImage) -> Result<(), String> {
    let [w, h] = image.size;
    let rgba: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_array()).collect();
    let buffer = image::RgbaImage::from_raw(w as u32, h as u32, rgba)
        .ok_or("the picture has a wrong size")?;
    buffer.save(path).map_err(|e| e.to_string())
}

/// One frame of the capture: go to the screen, ask for the picture, write it when it arrives, then close.
pub fn step(shot: &mut Shot, model: &mut Model, ui: &egui::Ui) -> Vec<crate::effect::Effect> {
    shot.frames += 1;
    if let Some(t) = shot.theme {
        model.state.app.appearance.theme = t;
    }
    let ctx = ui.ctx();
    ctx.request_repaint();
    self::window::fit_window(shot, ctx);
    let mut effects = Vec::new();
    if let (SETTLE, Some(name)) = (shot.frames, shot.screen.clone()) {
        effects = go(model, &name);
    }
    let name = shot.screen.as_deref().unwrap_or("");
    if shot.frames == SETTLE + START
        && matches!(name, "run" | "run-answer" | "exam" | "exam-result")
    {
        effects = apply(model, Msg::Rehearsal(MsgRehearsal::StartRunClicked));
    }
    if shot.frames == SETTLE + START {
        effects.extend(self::recall::later(model, name));
    }
    if shot.frames > SETTLE + START && shot.frames < SETTLE + DRAW - 8 {
        effects.extend(self::exam::play(model, name));
        effects.extend(self::recall::play(model, name));
        effects.extend(self::pdf::ink_draw(model, name));
        effects.extend(self::pdf::review_open(model, name));
    }
    if shot.frames == SETTLE + DRAW && self::pdf::waiting(model, shot.waited) {
        shot.frames -= 1; // the PDF's pictures are still being drawn by the worker
        shot.waited += 1;
    } else if shot.frames == SETTLE + DRAW {
        let (path, done) = (shot.path.clone(), ctx.clone());
        let callback = egui::ScreenshotCallback::new(move |image| {
            match save(&path, &image) {
                Ok(()) => eprintln!("screenshot: wrote {}", path.display()),
                Err(e) => eprintln!("screenshot: {e}"),
            }
            done.send_viewport_cmd(egui::ViewportCommand::Close);
        });
        ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(callback));
    }
    effects
}
