use super::*;
use crate::pdf_types::THUMB_SCALE_MILLI;

fn pic(page: usize, scale_milli: u32) -> (PageKey, Arc<Pixels>) {
    let px = Pixels {
        width: 1,
        height: 1,
        rgba: vec![0; 4],
    };
    (PageKey { page, scale_milli }, Arc::new(px))
}

fn thumb(page: usize) -> PageKey {
    PageKey {
        page,
        scale_milli: THUMB_SCALE_MILLI,
    }
}

#[test]
fn scrolling_thumbnails_never_pushes_out_the_pages_being_read() {
    let mut pictures = vec![pic(0, 1250), pic(1, 1250)];
    for page in 0..200 {
        pictures.push(pic(page, THUMB_SCALE_MILLI));
        trim(&mut pictures);
    }
    let pages = pictures.iter().filter(|(k, _)| !is_thumb(*k)).count();
    assert_eq!(pages, 2);
    assert_eq!(pictures.len() - pages, MAX_THUMB_PICTURES);
}

#[test]
fn the_least_recently_used_page_goes_first_not_the_oldest() {
    let mut pictures: Pictures = (0..MAX_PAGE_PICTURES).map(|p| pic(p, 1000)).collect();
    // Page 0 is the oldest, but it is read again, so page 1 is now the least recently used.
    touch(
        &mut pictures,
        PageKey {
            page: 0,
            scale_milli: 1000,
        },
    );
    pictures.push(pic(99, 1000));
    trim(&mut pictures);
    let pages: Vec<usize> = pictures.iter().map(|(k, _)| k.page).collect();
    assert!(pages.contains(&0), "the page used again stays: {pages:?}");
    assert!(
        !pages.contains(&1),
        "the least recently used goes: {pages:?}"
    );
    assert_eq!(pictures.len(), MAX_PAGE_PICTURES);
}

#[test]
fn only_pictures_in_the_older_half_count_as_stale() {
    let view = PdfView {
        mark_to_delete: None,
        pictures: (0..MAX_THUMB_PICTURES)
            .map(|p| pic(p, THUMB_SCALE_MILLI))
            .collect(),
        ..PdfView::default()
    };
    assert!(stale(&view, thumb(0)));
    assert!(!stale(&view, thumb(MAX_THUMB_PICTURES - 1)));
    assert!(!stale(&view, thumb(MAX_THUMB_PICTURES / 2)));
    assert!(stale(&view, thumb(MAX_THUMB_PICTURES / 2 - 1)));
    assert!(!stale(&view, thumb(500)), "a picture not held is not stale");
}

#[test]
fn a_thumbnail_kept_in_view_survives_any_amount_of_scrolling_elsewhere() {
    let mut view = PdfView::default();
    view.pictures.push(pic(7, THUMB_SCALE_MILLI));
    for page in 100..400 {
        view.pictures.push(pic(page, THUMB_SCALE_MILLI));
        trim(&mut view.pictures);
        if stale(&view, thumb(7)) {
            touch(&mut view.pictures, thumb(7));
        }
    }
    assert!(view.pictures.iter().any(|(k, _)| *k == thumb(7)));
    assert_eq!(view.pictures.len(), MAX_THUMB_PICTURES);
}
