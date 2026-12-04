use super::texture_id;
use studyfrog_pdf::render::Pixels;

fn px(width: u32, height: u32) -> Pixels {
    Pixels {
        width,
        height,
        rgba: Vec::new(),
    }
}

#[test]
fn a_fallback_of_another_size_has_its_own_handle() {
    let thumb = texture_id("a.pdf", 0, &px(250, 330));
    let sharp = texture_id("a.pdf", 0, &px(1250, 1650));
    assert_ne!(thumb, sharp);
}

#[test]
fn the_same_pixels_keep_the_same_handle() {
    assert_eq!(
        texture_id("a.pdf", 3, &px(800, 1000)),
        texture_id("a.pdf", 3, &px(800, 1000))
    );
}
