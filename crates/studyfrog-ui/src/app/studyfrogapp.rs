use super::*;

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
    /// The size asked for with `--size`, put back for the first frames (see `viewport::fit_start`).
    pub start_size: Option<(f32, f32)>,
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
    crate::fonts::ensure(&ctx);
    let saved = crate::window_watch::saved_appearance();
    crate::theme_apply::install(&ctx, &saved);
    egui_extras::install_image_loaders(&ctx);
    let mut model = Model::default();
    model.state.app.appearance = saved;
    model.state.lang.os_locale = crate::model::ui_language::system_locale();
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
        start_size: options.size,
    }
}
