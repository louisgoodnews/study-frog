use super::*;

#[test]
pub(super) fn a_stroke_drawn_at_one_zoom_is_painted_at_the_same_page_point_at_another_zoom() {
    use studyfrog_ui::pdf_ui::ink::{to_page, to_screen};
    let (_dir, mut model, mut worker) = viewer("ink-zoom");
    ink(&mut model, &mut worker, InkMsg::SetMode(InkMode::Write));
    // At 100 % the page's top left is at (40, 60) on screen, one logical pixel per point.
    let (origin_100, logical_100) = ((40.0, 60.0), 1.0);
    let pointer = [(120.0, 160.0), (200.0, 210.0), (260.0, 180.0)];
    let page: Vec<(f32, f32)> = pointer
        .iter()
        .map(|s| to_page(*s, origin_100, logical_100))
        .collect();
    draw(&mut model, &mut worker, &page);
    let stored: Vec<(f32, f32)> = model.state.pdf.as_ref().unwrap().ink[0]
        .points
        .iter()
        .map(|p| (p.x, p.y))
        .collect();
    assert_eq!(stored, page, "the stroke is stored in points of the page");
    let painted_100: Vec<(f32, f32)> = page
        .iter()
        .map(|p| to_screen(*p, origin_100, logical_100))
        .collect();
    assert_eq!(
        painted_100, pointer,
        "at 100 % it is painted where the pointer was"
    );

    // Zoom to 200 %: the stored points do not change, and the paint lands on the same page points,
    // twice as far from the page's top left.
    send(&mut model, &mut worker, PdfMsg::SetZoom(Zoom::Percent(200)));
    let zoomed: Vec<(f32, f32)> = model.state.pdf.as_ref().unwrap().ink[0]
        .points
        .iter()
        .map(|p| (p.x, p.y))
        .collect();
    assert_eq!(zoomed, stored, "zooming does not move the stored points");
    let (origin_200, logical_200) = ((40.0, 60.0), 2.0);
    for ((p, at_100), q) in stored.iter().zip(&painted_100).zip(&zoomed) {
        let at_200 = to_screen(*q, origin_200, logical_200);
        assert_eq!(
            to_page(at_200, origin_200, logical_200),
            *p,
            "same page point"
        );
        assert_eq!(
            (at_200.0 - origin_200.0, at_200.1 - origin_200.1),
            (
                2.0 * (at_100.0 - origin_100.0),
                2.0 * (at_100.1 - origin_100.1)
            ),
            "the same place on the page, scaled with the page"
        );
    }
}
