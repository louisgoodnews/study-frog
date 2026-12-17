use super::*;

pub const PAGES: usize = 500;

pub const SIZE: egui::Vec2 = egui::vec2(1200.0, 800.0);

/// Where the pointer rests over the thumbnail list (the side panel right of the navigation rail).
pub const OVER_SIDE: egui::Pos2 = egui::pos2(200.0, 450.0);

pub struct Frames {
    pub dir: TempDir,
    pub model: Model,
    pub worker: Worker,
    pub ctx: egui::Context,
    pub time: f64,
    /// The window size in points.
    pub size: egui::Vec2,
    /// The graphics card's largest texture side (8192 is common; egui's own default is 2048).
    pub max_side: usize,
}

/// The frame budget the tests hold to: 60 fps (16.7 ms) in an optimised build; an unoptimised
/// test build is several times slower, so it gets three times as long.
pub fn budget_ms() -> f64 {
    if cfg!(debug_assertions) { 75.0 } else { 16.7 }
}

pub(super) fn big_pdf() -> Vec<u8> {
    let page: pdfmake::Page = (0..40)
        .map(|l| {
            let y = 760.0 - l as f32 * 18.0;
            (
                "Retrieval practice beats rereading and spacing slows forgetting",
                72.0,
                y,
            )
        })
        .collect();
    pdfmake::make(&vec![page; PAGES], Some("Big"))
}

/// A vault with `bio/big.pdf` (500 pages of text) open in the viewer at its first page.
pub fn open_big(label: &str) -> Frames {
    let dir = temp_dir(label);
    fs::create_dir_all(dir.path.join("bio")).unwrap();
    fs::write(dir.path.join("bio/big.pdf"), big_pdf()).unwrap();
    let mut model = Model::default();
    model.state.app.tutorial_offered = true;
    let mut worker = worker_new(None);
    let open = Effect::Vault(EffectVault::OpenVault(dir.path.display().to_string()));
    run_to_idle(&mut model, &mut worker, vec![open]);
    let mut f = Frames {
        dir,
        model,
        worker,
        ctx: egui::Context::default(),
        time: 0.0,
        size: SIZE,
        max_side: 8192,
    };
    send(&mut f, PdfMsg::Open("bio/big.pdf".into(), 0));
    assert_eq!(view(&f).info.as_ref().unwrap().page_count, PAGES);
    f
}

/// Where the pointer rests over the page being read.
pub const OVER_PAGE: egui::Pos2 = egui::pos2(800.0, 500.0);

pub fn wheel_over_side(dy: f32) -> Vec<Event> {
    wheel_at(OVER_SIDE, egui::vec2(0.0, dy))
}

/// A wheel turn at `at`: `delta` moves the content (negative y scrolls down).
pub fn wheel_at(at: egui::Pos2, delta: egui::Vec2) -> Vec<Event> {
    vec![
        Event::PointerMoved(at),
        Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta,
            phase: TouchPhase::Move,
            source: MouseWheelSource::Unknown,
            modifiers: Modifiers::NONE,
        },
    ]
}

/// The pictures the effects ask the worker for.
pub fn renders(fx: &[Effect]) -> Vec<PageKey> {
    fx.iter()
        .filter_map(|e| match e {
            Effect::Pdf(PdfEffect::Render { key, .. }) => Some(*key),
            _ => None,
        })
        .collect()
}

pub fn thumb_renders(fx: &[Effect]) -> Vec<usize> {
    renders(fx)
        .into_iter()
        .filter(|k| is_thumb(*k))
        .map(|k| k.page)
        .collect()
}

pub fn view(f: &Frames) -> &PdfView {
    f.model.state.pdf.as_ref().unwrap()
}

pub fn send(f: &mut Frames, m: PdfMsg) {
    let fx = apply(&mut f.model, Msg::Pdf(m));
    run_to_idle(&mut f.model, &mut f.worker, fx);
}

/// Let the worker carry out the effects and deliver what it made.
pub fn run(f: &mut Frames, fx: Vec<Effect>) {
    run_to_idle(&mut f.model, &mut f.worker, fx);
}

pub fn frame_of(f: &mut Frames, events: Vec<Event>) -> Vec<Effect> {
    timed_frame(f, events).0
}
