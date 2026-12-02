#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Converting a page's handwriting into a reviewed note (STORY-0267, step 1): Cancel writes nothing and
//! keeps the strokes, Save writes a note with the page's source key, and a failed write keeps the text.
use studyfrog_ui::effect::EffectVault;

mod common;
#[path = "../../studyfrog-pdf/tests/common/mod.rs"]
mod pdfmake;

use std::fs;
use std::path::Path;

use common::{run_to_idle, temp_dir};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::exec::{Worker, worker_new};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::pdf_extract_types::ExtractMsg;
use studyfrog_ui::pdf_types::PdfMsg;
use studyfrog_ui::pdf_ui::ink_types::{InkMode, InkMsg};
use studyfrog_ui::pdf_ui::review_types::ReviewMsg;

fn send(model: &mut Model, worker: &mut Worker, m: PdfMsg) {
    let fx = apply(model, Msg::Pdf(m));
    run_to_idle(model, worker, fx);
}

fn notice(model: &Model) -> String {
    model
        .state
        .notice
        .as_ref()
        .map_or(String::new(), |n| n.text.clone())
}

/// Notes in the stack folder (the stack's own `_stack.md` does not count).
fn notes_in(dir: &Path) -> usize {
    fs::read_dir(dir.join("bio"))
        .unwrap()
        .filter(|e| {
            e.as_ref().is_ok_and(|e| {
                e.path().extension().is_some_and(|x| x == "md")
                    && !e.file_name().to_string_lossy().starts_with('_')
            })
        })
        .count()
}

/// A vault with a stack Bio and three.pdf, the PDF open on page 2 (0-based 1) with one stroke on it.
fn opened(label: &str) -> (common::TempDir, Model, Worker) {
    let dir = temp_dir(label);
    fs::create_dir_all(dir.path.join("bio")).unwrap();
    fs::write(
        dir.path.join("bio/_stack.md"),
        "---\nid: 00000000000000000000000001\nkind: stack\ntitle: Bio\n---\n",
    )
    .unwrap();
    fs::write(dir.path.join("bio/three.pdf"), pdfmake::three()).unwrap();
    let mut model = Model::default();
    let mut worker = worker_new(None);
    run_to_idle(
        &mut model,
        &mut worker,
        vec![Effect::Vault(EffectVault::OpenVault(
            dir.path.display().to_string(),
        ))],
    );
    send(
        &mut model,
        &mut worker,
        PdfMsg::Open("bio/three.pdf".into(), 1),
    );
    send(
        &mut model,
        &mut worker,
        PdfMsg::Ink(InkMsg::SetMode(InkMode::Write)),
    );
    for (x, y) in [(90.0, 170.0), (130.0, 120.0), (170.0, 170.0)] {
        send(&mut model, &mut worker, PdfMsg::Ink(InkMsg::Point(x, y)));
    }
    send(&mut model, &mut worker, PdfMsg::Ink(InkMsg::Finish));
    (dir, model, worker)
}

fn strokes_on_page(model: &Model) -> usize {
    let view = model.state.pdf.as_ref().unwrap();
    view.ink.iter().filter(|s| s.page == view.page).count()
}

#[test]
fn a_page_without_handwriting_says_so_and_opens_no_review() {
    let (_dir, mut model, mut worker) = opened("review-empty");
    send(&mut model, &mut worker, PdfMsg::GoTo(2));
    send(&mut model, &mut worker, PdfMsg::Review(ReviewMsg::Open));
    assert!(
        notice(&model).contains("no handwriting to convert"),
        "{}",
        notice(&model)
    );
    assert!(model.state.pdf.as_ref().unwrap().review.is_none());
}

#[test]
fn cancel_writes_nothing_and_leaves_the_strokes_unchanged() {
    let (dir, mut model, mut worker) = opened("review-cancel");
    let strokes_before = strokes_on_page(&model);
    let ink_before = fs::read(dir.path.join("bio/three.pdf.ink.toml")).ok();
    send(&mut model, &mut worker, PdfMsg::Review(ReviewMsg::Open));
    send(
        &mut model,
        &mut worker,
        PdfMsg::Review(ReviewMsg::Text("Die Zelle teilt sich.".into())),
    );
    send(&mut model, &mut worker, PdfMsg::Review(ReviewMsg::Cancel));
    assert!(model.state.pdf.as_ref().unwrap().review.is_none());
    assert_eq!(notes_in(&dir.path), 0);
    assert_eq!(strokes_on_page(&model), strokes_before);
    assert_eq!(
        fs::read(dir.path.join("bio/three.pdf.ink.toml")).ok(),
        ink_before
    );
}

#[test]
fn save_writes_a_note_with_the_page_source_and_the_viewer_lists_it() {
    let (dir, mut model, mut worker) = opened("review-save");
    send(&mut model, &mut worker, PdfMsg::Review(ReviewMsg::Open));
    send(
        &mut model,
        &mut worker,
        PdfMsg::Review(ReviewMsg::Text(
            "Die Zelle teilt sich.\n\nCell division.".into(),
        )),
    );
    send(
        &mut model,
        &mut worker,
        PdfMsg::Extract(ExtractMsg::Folder("bio".into())),
    );
    assert_eq!(notes_in(&dir.path), 0, "nothing is written before Save");
    send(&mut model, &mut worker, PdfMsg::Review(ReviewMsg::Save));
    assert!(model.state.pdf.as_ref().unwrap().review.is_none());
    assert_eq!(notes_in(&dir.path), 1);
    let note = fs::read_dir(dir.path.join("bio"))
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .find(|p| {
            p.extension().is_some_and(|x| x == "md") && !p.to_string_lossy().contains("_stack")
        })
        .unwrap();
    let text = fs::read_to_string(note).unwrap();
    assert!(text.contains("source: \"bio/three.pdf#page=2\""), "{text}");
    assert!(text.contains("Cell division."), "{text}");
    let listed = &model.state.pdf.as_ref().unwrap().sourced;
    assert!(
        listed.iter().any(|s| s.page == Some(1)),
        "the viewer lists the note on its page: {listed:?}"
    );
}

#[test]
fn save_without_a_stack_or_text_is_refused() {
    let (dir, mut model, mut worker) = opened("review-refuse");
    send(&mut model, &mut worker, PdfMsg::Review(ReviewMsg::Open));
    send(&mut model, &mut worker, PdfMsg::Review(ReviewMsg::Save));
    assert!(
        notice(&model).contains("Choose the stack"),
        "{}",
        notice(&model)
    );
    send(
        &mut model,
        &mut worker,
        PdfMsg::Extract(ExtractMsg::Folder("bio".into())),
    );
    send(&mut model, &mut worker, PdfMsg::Review(ReviewMsg::Save));
    assert!(
        notice(&model).contains("Type the text"),
        "{}",
        notice(&model)
    );
    assert_eq!(notes_in(&dir.path), 0);
}

#[test]
fn a_failed_write_says_so_and_keeps_the_text_for_another_try() {
    let (dir, mut model, mut worker) = opened("review-fail");
    send(&mut model, &mut worker, PdfMsg::Review(ReviewMsg::Open));
    send(
        &mut model,
        &mut worker,
        PdfMsg::Review(ReviewMsg::Text("Eine Zeile.".into())),
    );
    send(
        &mut model,
        &mut worker,
        PdfMsg::Extract(ExtractMsg::Folder("bio".into())),
    );
    // A directory where the note's temporary file goes makes the write fail for every user, root included.
    fs::create_dir_all(
        dir.path
            .join("bio/.handwriting-from-three-pdf-page-2.md.tmp"),
    )
    .unwrap();
    send(&mut model, &mut worker, PdfMsg::Review(ReviewMsg::Save));
    assert!(
        notice(&model).contains("could not be saved"),
        "{}",
        notice(&model)
    );
    let review = model.state.pdf.as_ref().unwrap().review.clone().unwrap();
    assert_eq!((review.text.as_str(), review.busy), ("Eine Zeile.", false));
    assert_eq!(notes_in(&dir.path), 0);
}
