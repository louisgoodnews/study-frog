#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Marquee stroke selection, `Convert selection`, `recogniser` metadata, and 200-stroke ink paint.

#[path = "common/mod.rs"]
mod common;
#[path = "../../studyfrog-pdf/tests/common/mod.rs"]
mod pdfmake;

use std::{fs, path::Path, sync::Arc, time::Instant};

use common::{run_to_idle, temp_dir};
use eframe::egui;
use egui_kittest::{Harness, kittest::Queryable};
use studyfrog_config::pdf_ink::{InkPoint, Stroke};
use studyfrog_slm::recogniser::{InputLine, RecogniseError, Recogniser};
use studyfrog_slm::verified::VerifiedRecord;
use studyfrog_ui::effect::{Effect, EffectVault};
use studyfrog_ui::exec::{Worker, worker_new};
use studyfrog_ui::model::{Model, apply, frame};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::pdf_extract_types::ExtractMsg;
use studyfrog_ui::pdf_types::{PdfMsg, PdfView};
use studyfrog_ui::pdf_ui::{ink_types::*, review_types::ReviewMsg};

type H = Harness<'static, (Model, Vec<Effect>)>;

struct FakeRec;
impl Recogniser for FakeRec {
    fn name(&self) -> &str {
        "TestTrOCR"
    }
    fn recognise_line(&self, l: &InputLine) -> Result<String, RecogniseError> {
        Ok(format!("sel:{}", l.strokes.len()))
    }
}

fn open_rec(
    _: &Path,
    _: &mut Option<VerifiedRecord>,
) -> Result<Box<dyn Recogniser>, RecogniseError> {
    Ok(Box::new(FakeRec))
}

fn send(m: &mut Model, w: &mut Worker, msg: PdfMsg) {
    let fx = apply(m, Msg::Pdf(msg));
    run_to_idle(m, w, fx);
}

fn pdf(h: &H) -> &PdfView {
    h.state().0.state.pdf.as_ref().unwrap()
}

fn mk(id: u32, x: f32, y: f32) -> Stroke {
    let pt = |x, y| InkPoint { x, y, ms: None };
    Stroke {
        id,
        page: 1,
        color: "black".into(),
        width: 1.5,
        points: vec![pt(x, y), pt(x + 20.0, y + 8.0)],
        pointer: None,
    }
}

#[test]
fn marquee_selection_convert_and_200_stroke_paint() {
    let dir = temp_dir("sel-save");
    fs::create_dir_all(dir.path.join("bio")).unwrap();
    let stack = "---\nid: 00000000000000000000000001\nkind: stack\ntitle: Bio\n---\n";
    fs::write(dir.path.join("bio/_stack.md"), stack).unwrap();
    fs::write(dir.path.join("bio/three.pdf"), pdfmake::three()).unwrap();
    let (mut m, mut w) = (Model::default(), worker_new(None));
    w.recogniser = Some(open_rec);
    w.models_dir = Some(dir.path.clone());
    let open = Effect::Vault(EffectVault::OpenVault(dir.path.display().to_string()));
    run_to_idle(&mut m, &mut w, vec![open]);
    send(&mut m, &mut w, PdfMsg::Open("bio/three.pdf".into(), 1));
    let s = vec![mk(1, 60.0, 80.0), mk(2, 60.0, 260.0)];
    studyfrog_service::pdf_ink::save_ink(w.session.as_ref().unwrap(), "bio/three.pdf", &s, 3)
        .unwrap();
    m.state.pdf.as_mut().unwrap().ink = Arc::new(s);
    let fx = apply(&mut m, Msg::Pdf(PdfMsg::Review(ReviewMsg::OpenSelection)));
    assert!(!fx.iter().any(|e| matches!(e, Effect::Pdf(_))));
    assert!(m.state.pdf.as_ref().unwrap().review.is_none());
    let notice = &m.state.notice.as_ref().unwrap().text;
    assert_eq!(notice, "Select one or more strokes first.");

    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(1280.0, 800.0))
        .build_ui_state(
            |ui, (m, fx): &mut (Model, Vec<Effect>)| fx.extend(frame(m, ui)),
            (m, Vec::new()),
        );
    h.run_steps(2);
    h.get_by_label("Select").click();
    h.run_steps(2);
    assert_eq!(pdf(&h).ink_mode, InkMode::Select);
    let prev = InkMsg::SelectPreview(Some([40.0, 60.0, 100.0, 110.0]));
    apply(&mut h.state_mut().0, Msg::Pdf(PdfMsg::Ink(prev)));
    h.run_steps(1);
    let rect = InkMsg::SelectRect(40.0, 60.0, 100.0, 110.0);
    apply(&mut h.state_mut().0, Msg::Pdf(PdfMsg::Ink(rect)));
    h.run_steps(2);
    assert_eq!(pdf(&h).selected_strokes, vec![1]);

    h.get_by_label("Convert selection").click();
    h.run_steps(1);
    let fx = std::mem::take(&mut h.state_mut().1);
    run_to_idle(&mut h.state_mut().0, &mut w, fx);
    let rev = pdf(&h).review.as_ref().unwrap();
    assert_eq!(
        (rev.text.as_str(), rev.recogniser.as_deref()),
        ("sel:1", Some("TestTrOCR"))
    );
    let m = &mut h.state_mut().0;
    send(m, &mut w, PdfMsg::Extract(ExtractMsg::Folder("bio".into())));
    send(m, &mut w, PdfMsg::Review(ReviewMsg::Save));
    let md = fs::read_to_string(dir.path.join(&pdf(&h).sourced[0].path)).unwrap();
    for s in [
        "source: \"bio/three.pdf#page=2\"",
        "recogniser: TestTrOCR",
        "sel:1",
    ] {
        assert!(md.contains(s), "missing {s} in:\n{md}");
    }
    let strokes = (0..200_u32)
        .map(|i| {
            mk(
                i + 1,
                30.0 + (i % 10) as f32 * 45.0,
                40.0 + (i / 10) as f32 * 28.0,
            )
        })
        .collect();
    let v = h.state_mut().0.state.pdf.as_mut().unwrap();
    (v.ink, v.selected_strokes, v.ink_select_rect) = (
        Arc::new(strokes),
        (1..=50).collect(),
        Some([20.0, 30.0, 300.0, 200.0]),
    );
    let start = Instant::now();
    h.run_steps(3);
    eprintln!(
        "200-stroke 3-frame: {:.2} ms",
        start.elapsed().as_secs_f64() * 1000.0
    );
}
