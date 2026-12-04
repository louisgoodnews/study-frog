use super::*;

#[test]
fn names_carry_the_path_the_zoom_and_the_side_panel() {
    let shot = parse("pdf:bio/small.pdf@fit-width+pages").unwrap();
    assert_eq!(shot.path, "bio/small.pdf");
    assert_eq!(shot.zoom, Some(Zoom::FitWidth));
    assert_eq!(shot.side, Some(Side::Pages));
    let plain = parse("pdf:a b/c.pdf").unwrap();
    assert_eq!((plain.zoom, plain.side), (None, None));
    assert_eq!(
        parse("pdf:x.pdf@150%").unwrap().zoom,
        Some(Zoom::Percent(150))
    );
    assert_eq!(
        parse("pdf:x.pdf@fit-page").unwrap().zoom,
        Some(Zoom::FitPage)
    );
    assert!(parse("pdf:").is_none());
    assert!(parse("library").is_none());
}
