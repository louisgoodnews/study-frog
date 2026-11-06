//! The PDF viewer's loading side: pictures and words arriving, searching inside the file. Pure.

use std::sync::Arc;

use crate::effect::Effect;
use crate::pdf_types::{
    MAX_PAGE_PICTURES, MAX_THUMBNAILS, PageKey, PdfEffect, PdfView, THUMB_SCALE_MILLI,
};
use crate::pdf_ui::{fail, go_to, with};
use crate::state::State;
use studyfrog_pdf::render::Pixels;

pub(crate) fn need(state: State, key: PageKey) -> (State, Vec<Effect>) {
    let Some(mut view) = state.pdf.clone() else {
        return (state, Vec::new());
    };
    let known = view.pictures.iter().any(|(k, _)| *k == key)
        || view.requested.contains(&key)
        || view.failed.contains(&key);
    if known {
        return (state, Vec::new());
    }
    view.requested.push(key);
    let ask = Effect::Pdf(PdfEffect::Render {
        path: view.path.clone(),
        key,
    });
    (with(state, view), vec![ask])
}

/// Whether a picture is a thumbnail (drawn at or below the thumbnail scale).
fn is_thumb(key: PageKey) -> bool {
    key.scale_milli <= THUMB_SCALE_MILLI
}

/// Remove, from the pictures of one class, the one whose page is furthest from `current`; ties go to
/// the one delivered first. Returns `false` when the class is empty.
fn evict_furthest(
    pictures: &mut Vec<(PageKey, Arc<Pixels>)>,
    thumbs: bool,
    current: usize,
) -> bool {
    let victim = pictures
        .iter()
        .enumerate()
        .filter(|(_, (k, _))| is_thumb(*k) == thumbs)
        .max_by_key(|(i, (k, _))| (k.page.abs_diff(current), std::cmp::Reverse(*i)))
        .map(|(i, _)| i);
    victim.map(|i| pictures.remove(i)).is_some()
}

/// Keep each class within its own budget. The page being read is the last to go.
pub(crate) fn trim(pictures: &mut Vec<(PageKey, Arc<Pixels>)>, current: usize) {
    let count = |thumbs: bool, v: &[(PageKey, Arc<Pixels>)]| {
        v.iter().filter(|(k, _)| is_thumb(*k) == thumbs).count()
    };
    while count(true, pictures) > MAX_THUMBNAILS && evict_furthest(pictures, true, current) {}
    while count(false, pictures) > MAX_PAGE_PICTURES && evict_furthest(pictures, false, current) {}
}

pub(crate) fn rendered(
    state: State,
    path: String,
    key: PageKey,
    result: Result<Arc<studyfrog_pdf::render::Pixels>, String>,
) -> (State, Vec<Effect>) {
    let Some(mut view) = state.pdf.clone().filter(|v| v.path == path) else {
        return (state, Vec::new());
    };
    view.requested.retain(|k| *k != key);
    match result {
        Ok(px) => {
            view.pictures.retain(|(k, _)| *k != key);
            view.pictures.push((key, px));
            trim(&mut view.pictures, view.page);
            (with(state, view), Vec::new())
        }
        Err(e) => {
            view.failed.push(key);
            view.error = (key.scale_milli > THUMB_SCALE_MILLI).then_some(e);
            (with(state, view), Vec::new())
        }
    }
}

pub(crate) fn text_loaded(
    state: State,
    path: String,
    page: usize,
    result: Result<Arc<studyfrog_pdf::text::PageText>, String>,
) -> (State, Vec<Effect>) {
    let Some(view) = state
        .pdf
        .clone()
        .filter(|v| v.path == path && v.page == page)
    else {
        return (state, Vec::new());
    };
    match result {
        Ok(text) => (
            with(
                state,
                PdfView {
                    text: Some(text),
                    ..view
                },
            ),
            Vec::new(),
        ),
        Err(e) => fail(
            state,
            format!("Could not read the text of page {}: {e}", page + 1),
        ),
    }
}

pub(crate) fn query(state: State, text: String) -> (State, Vec<Effect>) {
    let Some(view) = state.pdf.clone() else {
        return (state, Vec::new());
    };
    let q = text.trim().to_owned();
    let ask = (!q.is_empty()).then(|| {
        Effect::Pdf(PdfEffect::Find {
            path: view.path.clone(),
            query: q.clone(),
        })
    });
    let found = if q.is_empty() {
        Vec::new()
    } else {
        view.found.clone()
    };
    (
        with(
            state,
            PdfView {
                query: text,
                found,
                ..view
            },
        ),
        ask.into_iter().collect(),
    )
}

pub(crate) fn found(
    state: State,
    path: String,
    q: String,
    result: Result<Vec<usize>, String>,
) -> (State, Vec<Effect>) {
    let Some(view) = state
        .pdf
        .clone()
        .filter(|v| v.path == path && v.query.trim() == q)
    else {
        return (state, Vec::new());
    };
    match result {
        Ok(pages) => {
            let jump = pages
                .iter()
                .copied()
                .find(|p| *p >= view.page)
                .or(pages.first().copied());
            let state = with(
                state,
                PdfView {
                    found: pages,
                    ..view
                },
            );
            jump.map_or((state.clone(), Vec::new()), |p| go_to(state, p))
        }
        Err(e) => fail(state, format!("Search failed: {e}")),
    }
}

pub(crate) fn hit(state: State, forward: bool) -> (State, Vec<Effect>) {
    let Some(view) = state.pdf.clone() else {
        return (state, Vec::new());
    };
    let target = if forward {
        view.found
            .iter()
            .copied()
            .find(|p| *p > view.page)
            .or(view.found.first().copied())
    } else {
        view.found
            .iter()
            .rev()
            .copied()
            .find(|p| *p < view.page)
            .or(view.found.last().copied())
    };
    target.map_or((state.clone(), Vec::new()), |p| go_to(state, p))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pic(page: usize, scale_milli: u32) -> (PageKey, Arc<Pixels>) {
        let px = Pixels {
            width: 1,
            height: 1,
            rgba: vec![0; 4],
        };
        (PageKey { page, scale_milli }, Arc::new(px))
    }

    #[test]
    fn page_pictures_evict_the_one_furthest_from_the_page_read() {
        let mut v: Vec<_> = (0..MAX_PAGE_PICTURES + 1).map(|p| pic(p, 1000)).collect();
        trim(&mut v, 0);
        assert_eq!(v.len(), MAX_PAGE_PICTURES);
        assert!(v.iter().any(|(k, _)| k.page == 0), "the page read is kept");
        assert!(!v.iter().any(|(k, _)| k.page == MAX_PAGE_PICTURES));
    }

    #[test]
    fn thumbnails_never_evict_page_pictures() {
        let mut v = vec![pic(5, 1000)];
        v.extend((0..MAX_THUMBNAILS + 10).map(|p| pic(p, 250)));
        trim(&mut v, 5);
        assert_eq!(
            v.iter().filter(|(k, _)| is_thumb(*k)).count(),
            MAX_THUMBNAILS
        );
        assert!(v.iter().any(|(k, _)| k.page == 5 && !is_thumb(*k)));
    }
}
