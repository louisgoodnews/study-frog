use super::*;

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
    viewport::fit_start(app.start_size, ui.ctx());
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
        let screen = crate::control_state::capture_screen(&app.model.state);
        frame_times::push(rec, screen, frame_us);
    }
}

/// With `--smoke-frames N`, ask the window to close once N frames were drawn.
pub(in super::super) fn close_after_smoke_frames(app: &mut StudyFrogApp, ui: &egui::Ui) {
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
