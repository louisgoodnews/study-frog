#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Strokes written on a PDF page: drawn, undone, erased, kept beside the file and shown again after a
//! reopen at another zoom. The PDF bytes are compared by SHA-256 throughout.
use studyfrog_ui::effect::EffectVault;

mod common;
#[path = "../../studyfrog-pdf/tests/common/mod.rs"]
mod pdfmake;

use std::fs;

use common::{run_to_idle, temp_dir};
use sha2::{Digest, Sha256};
use studyfrog_config::pdf_ink::{MAX_STROKES_PER_PAGE, parse_ink};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::exec::{Worker, worker_new};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::pdf_types::{PdfMsg, Zoom};
use studyfrog_ui::pdf_ui::ink_types::{InkMode, InkMsg};

fn viewer(label: &str) -> (common::TempDir, Model, Worker) {
    let dir = temp_dir(label);
    fs::write(dir.path.join("a.pdf"), pdfmake::three()).unwrap();
    let mut model = Model::default();
    let mut worker = worker_new(None);
    let path = dir.path.display().to_string();
    run_to_idle(
        &mut model,
        &mut worker,
        vec![Effect::Vault(EffectVault::OpenVault(path))],
    );
    send(&mut model, &mut worker, PdfMsg::Open("a.pdf".into(), 1));
    (dir, model, worker)
}

fn send(model: &mut Model, worker: &mut Worker, m: PdfMsg) {
    let fx = apply(model, Msg::Pdf(m));
    run_to_idle(model, worker, fx);
}

fn ink(model: &mut Model, worker: &mut Worker, m: InkMsg) {
    send(model, worker, PdfMsg::Ink(m));
}

/// Draw one stroke through the points given (in points from the top left of the page).
fn draw(model: &mut Model, worker: &mut Worker, points: &[(f32, f32)]) {
    for (x, y) in points {
        ink(model, worker, InkMsg::Point(*x, *y));
    }
    ink(model, worker, InkMsg::Finish);
}

fn sha(path: &std::path::Path) -> Vec<u8> {
    Sha256::digest(fs::read(path).unwrap()).to_vec()
}

fn stroke_count(model: &Model) -> usize {
    model.state.pdf.as_ref().unwrap().ink.len()
}

fn notice(model: &Model) -> String {
    model
        .state
        .notice
        .as_ref()
        .map(|n| n.text.clone())
        .unwrap_or_default()
}

#[test]
fn strokes_are_drawn_undone_erased_saved_and_the_pdf_bytes_never_change() {
    let (dir, mut model, mut worker) = viewer("ink-ops");
    let pdf = dir.path.join("a.pdf");
    let before = sha(&pdf);
    ink(&mut model, &mut worker, InkMsg::SetMode(InkMode::Write));
    draw(
        &mut model,
        &mut worker,
        &[(72.0, 100.0), (100.0, 120.0), (140.0, 130.0)],
    );
    draw(&mut model, &mut worker, &[(200.0, 300.0), (260.0, 320.0)]);
    assert_eq!(stroke_count(&model), 2);
    let side = dir.path.join("a.pdf.ink.toml");
    let saved = parse_ink(&fs::read_to_string(&side).unwrap()).unwrap();
    assert_eq!(saved.strokes.len(), 2);
    assert_eq!(saved.strokes[0].page, 1);

    ink(&mut model, &mut worker, InkMsg::Undo);
    assert_eq!(stroke_count(&model), 1, "undo removes the last stroke");

    ink(&mut model, &mut worker, InkMsg::SetMode(InkMode::Write));
    assert_eq!(model.state.pdf.as_ref().unwrap().ink_mode, InkMode::Off);
    ink(&mut model, &mut worker, InkMsg::SetMode(InkMode::Erase));
    ink(&mut model, &mut worker, InkMsg::Erase(100.0, 120.0));
    assert_eq!(stroke_count(&model), 0, "a click on the stroke erases it");
    assert!(!side.exists(), "the ink file goes with the last stroke");

    assert_eq!(sha(&pdf), before, "the PDF changed");
}

#[test]
fn strokes_show_again_after_a_reopen_at_two_zoom_levels_in_the_same_place() {
    let (dir, mut model, mut worker) = viewer("ink-reopen");
    let pdf = dir.path.join("a.pdf");
    let before = sha(&pdf);
    ink(&mut model, &mut worker, InkMsg::SetMode(InkMode::Write));
    draw(&mut model, &mut worker, &[(72.0, 100.0), (150.5, 140.25)]);
    let drawn = model.state.pdf.as_ref().unwrap().ink.clone();
    send(&mut model, &mut worker, PdfMsg::SetZoom(Zoom::Percent(100)));
    send(&mut model, &mut worker, PdfMsg::SetZoom(Zoom::Percent(200)));

    let (dir2, mut again, mut worker2) = (dir, Model::default(), worker_new(None));
    let root = dir2.path.display().to_string();
    run_to_idle(
        &mut again,
        &mut worker2,
        vec![Effect::Vault(EffectVault::OpenVault(root))],
    );
    send(&mut again, &mut worker2, PdfMsg::Open("a.pdf".into(), 1));
    let reopened = again.state.pdf.as_ref().unwrap().ink.clone();
    assert_eq!(reopened, drawn, "the same points come back");
    assert_eq!(sha(&pdf), before, "the PDF changed");
}

#[test]
fn a_page_holds_only_its_limit_and_the_message_names_it() {
    let (_dir, mut model, mut worker) = viewer("ink-limit");
    ink(&mut model, &mut worker, InkMsg::SetMode(InkMode::Write));
    for _ in 0..MAX_STROKES_PER_PAGE {
        draw(&mut model, &mut worker, &[(10.0, 10.0), (20.0, 20.0)]);
    }
    assert_eq!(stroke_count(&model), MAX_STROKES_PER_PAGE);
    draw(&mut model, &mut worker, &[(10.0, 10.0), (20.0, 20.0)]);
    assert_eq!(stroke_count(&model), MAX_STROKES_PER_PAGE);
    assert!(notice(&model).contains("500"), "{}", notice(&model));
}

#[test]
fn a_damaged_ink_file_is_reported_with_its_line_and_the_viewer_still_opens() {
    let (dir, _model, _worker) = viewer("ink-damaged");
    fs::write(dir.path.join("a.pdf.ink.toml"), "version = 1\n[[stroke]\n").unwrap();
    let (dir3, mut again, mut w2) = (dir, Model::default(), worker_new(None));
    let root = dir3.path.display().to_string();
    run_to_idle(
        &mut again,
        &mut w2,
        vec![Effect::Vault(EffectVault::OpenVault(root))],
    );
    send(&mut again, &mut w2, PdfMsg::Open("a.pdf".into(), 1));
    assert!(
        again.state.pdf.as_ref().unwrap().info.is_some(),
        "viewer opens"
    );
    assert!(notice(&again).contains("line"), "{}", notice(&again));
}
