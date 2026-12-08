//! The eframe application: glue between the model, the worker and the window.

pub mod frame_times;
use eframe::egui;

use crate::effect::{Effect, EffectVault};
use crate::host::{Host, extensions_of};
use crate::model::{Model, apply, frame};
use crate::notify::log_new;
use crate::runtime::{Runtime, send_effect, spawn};

/// The window's state.
pub struct StudyFrogApp {
    /// UI state and frame bookkeeping.
    pub model: Model,
    /// The worker thread.
    pub runtime: Runtime,
    /// When set, close the window after this many frames (smoke tests).
    pub smoke_frames: Option<u32>,
    /// When set, take a picture of a screen and exit (`--screenshot`).
    pub shot: Option<crate::app_shot::Shot>,
    /// The control protocol over `run/control.sock`, when it is served.
    pub control: Option<crate::control_window::WindowControl>,
    /// Lifecycle events, published for `subscribe` and the scripts.
    pub events: crate::control_events::EventBus,
    /// What the Console screen talks to.
    pub console: crate::console_link::ConsoleLink,
    /// Frame-time capture, when `--frame-times` was given; `None` costs nothing per frame.
    pub frame_times: Option<frame_times::Recorder>,
}

/// How the window is opened.
#[derive(Debug, Clone, Default)]
pub struct RunOptions {
    /// Close the window after this many frames.
    pub smoke_frames: Option<u32>,
    /// Take a picture of a screen and exit.
    pub shot: Option<crate::app_shot::Shot>,
    /// The window's inner size in points; `None`: 960 by 640.
    pub size: Option<(f32, f32)>,
    /// Serve the control protocol on `run/control.sock` with this policy (`None`: do not serve).
    pub control: Option<crate::control_cmd::ControlPolicy>,
    /// Write a CSV of the frame times (`frame,screen,frame_us`) to this path on exit (`--frame-times`).
    pub frame_times: Option<std::path::PathBuf>,
    /// The level rules of this instance, for the `log` control command (`None`: logging did not start).
    pub log: Option<studyfrog_logging::LogHandle>,
}

/// Create the app and ask the worker for the saved settings.
pub fn app_new(ctx: egui::Context, smoke_frames: Option<u32>, host: Host) -> StudyFrogApp {
    app_new_with(
        ctx,
        RunOptions {
            smoke_frames,
            ..RunOptions::default()
        },
        host,
    )
}

/// Create the app with all the options.
pub fn app_new_with(ctx: egui::Context, options: RunOptions, host: Host) -> StudyFrogApp {
    // The saved look is installed before the first frame, so there is no flash of the default one.
    let saved = crate::window_watch::saved_appearance();
    crate::theme_apply::install(&ctx, &saved);
    egui_extras::install_image_loaders(&ctx);
    let mut model = Model::default();
    model.state.app.appearance = saved;
    model.state.extensions = extensions_of(&host.registry);
    let events = crate::control_events::bus_new();
    let control = options.control.and_then(|policy| {
        crate::control_window::window_control_new(&ctx, policy, events.clone(), options.log.clone())
    });
    let window_ctx = control.as_ref().and_then(|c| c.ctx.clone());
    #[cfg(unix)]
    let runner = window_ctx
        .as_ref()
        .and_then(crate::control_stdio::start_scripts);
    let console = crate::console_link::link_new(
        window_ctx,
        #[cfg(unix)]
        runner,
    );
    let runtime = spawn(ctx, host);
    send_effect(&runtime, Effect::Vault(EffectVault::LoadAppSettings));
    StudyFrogApp {
        model,
        runtime,
        smoke_frames: options.smoke_frames,
        shot: options.shot,
        control,
        events,
        console,
        frame_times: options.frame_times.map(frame_times::start),
    }
}

/// One frame: apply finished work, draw, hand new effects to the worker.
pub fn app_ui(app: &mut StudyFrogApp, ui: &mut egui::Ui) {
    let started = app.frame_times.is_some().then(std::time::Instant::now);
    let mut effects: Vec<Effect> = Vec::new();
    let mut idle = app
        .runtime
        .pending
        .load(std::sync::atomic::Ordering::SeqCst)
        == 0;
    let probe = crate::script_events::probe(&app.model.state);
    let mut events = Vec::new();
    while let Ok(msg) = app.runtime.msgs.try_recv() {
        idle = false;
        events.extend(crate::script_events::from_msg(&msg, &app.model.state));
        let before = app.model.state.notice.clone();
        effects.extend(apply(&mut app.model, msg));
        effects.extend(log_new(&before, &app.model.state));
    }
    for line in std::mem::take(&mut app.model.state.console.outbox) {
        crate::console_link::submit(&app.console, &line);
    }
    for msg in crate::console_link::poll(&app.console) {
        effects.extend(apply(&mut app.model, msg));
    }
    let before = app.model.state.notice.clone();
    effects.extend(frame(&mut app.model, ui));
    effects.extend(log_new(&before, &app.model.state));
    if let Some(shot) = app.shot.as_mut() {
        effects.extend(crate::app_shot::step(shot, &mut app.model, ui));
    }
    if let Some(control) = app.control.as_mut() {
        let before = app.model.state.notice.clone();
        effects.extend(crate::control_window::pump(
            control,
            &mut app.model,
            ui.ctx(),
            idle,
        ));
        effects.extend(log_new(&before, &app.model.state));
    }
    events.extend(crate::script_events::from_change(&probe, &app.model.state));
    crate::control_events::publish(&app.events, &events, app.model.state.wall_ms);
    for effect in effects {
        send_effect(&app.runtime, effect);
    }
    close_after_smoke_frames(app, ui);
    if app.model.state.chrome.quit {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
    }
    if let (Some(rec), Some(started)) = (app.frame_times.as_mut(), started) {
        let frame_us = u64::try_from(started.elapsed().as_micros()).unwrap_or(u64::MAX);
        let screen = crate::control_state::screen_name(app.model.state.screen);
        frame_times::push(rec, screen, frame_us);
    }
}

/// With `--smoke-frames N`, ask the window to close once N frames were drawn.
fn close_after_smoke_frames(app: &mut StudyFrogApp, ui: &egui::Ui) {
    if let Some(left) = &mut app.smoke_frames {
        *left = left.saturating_sub(1);
        if *left == 0 {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        } else {
            ui.ctx().request_repaint(); // do not wait a second between smoke frames
        }
    }
}

impl eframe::App for StudyFrogApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        app_ui(self, ui);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Some(rec) = self.frame_times.take() {
            frame_times::finish(rec);
        }
    }
}

/// Open the window and run until it is closed. `smoke_frames` closes it after that many frames.
pub fn run(smoke_frames: Option<u32>, host: Host) -> eframe::Result {
    run_with(
        RunOptions {
            smoke_frames,
            ..RunOptions::default()
        },
        host,
    )
}

/// Open the window with `options` and run until it is closed.
pub fn run_with(options: RunOptions, host: Host) -> eframe::Result {
    let native = eframe::NativeOptions {
        viewport: viewport_for(&options),
        ..Default::default()
    };
    eframe::run_native(
        "StudyFrog",
        native,
        Box::new(move |cc| Ok(Box::new(app_new_with(cc.egui_ctx.clone(), options, host)))),
    )
}

/// The window to open: the size asked for, else the remembered one (when remembering is on and it can be read), else the
/// screen (maximised); the remembered place and maximised state go with it.
fn viewport_for(options: &RunOptions) -> egui::ViewportBuilder {
    let saved = crate::window_watch::saved_appearance();
    let remembered = options
        .size
        .is_none()
        .then_some(saved.window)
        .flatten()
        .filter(|_| saved.remember_window);
    let (w, h) = match (options.size, remembered) {
        (Some(size), _) => size,
        (None, Some(r)) => (r.width as f32, r.height as f32),
        (None, None) => (960.0, 640.0),
    };
    let mut view = egui::ViewportBuilder::default()
        .with_inner_size([w, h])
        .with_min_inner_size([640.0, 420.0])
        .with_decorations(false)
        .with_title("StudyFrog");
    if let Ok(icon) =
        eframe::icon_data::from_png_bytes(include_bytes!("../../../packaging/studyfrog.png"))
    {
        view = view.with_icon(icon);
    }
    match remembered {
        Some(r) => {
            if let (Some(x), Some(y)) = (r.x, r.y) {
                view = view.with_position([x as f32, y as f32]);
            }
            view = view.with_maximized(r.maximized);
        }
        // First start, or no size remembered: fill the screen, unless a size was asked for on the command line.
        None if options.size.is_none() => view = view.with_maximized(true),
        None => {}
    }
    view
}
