use super::*;

#[test]
fn a_picture_inside_the_limit_keeps_its_size() {
    assert_eq!(fit_size(1600, 1067), (1600, 1067));
    assert_eq!(fit_size(1, 1), (1, 1));
}

#[test]
fn a_larger_picture_is_scaled_to_fit_its_longer_side_and_never_upscaled() {
    assert_eq!(fit_size(4000, 3000), (1600, 1200));
    assert_eq!(fit_size(3200, 1600), (1600, 800));
    assert_eq!(fit_size(1, 5000), (1, 1600));
    assert_eq!(fit_size(1600, 2000), (1280, 1600));
}

#[test]
fn a_picture_at_the_pixel_limit_is_accepted_and_one_above_it_is_refused() {
    assert!(!refused(6000, 4000));
    assert!(refused(6001, 4000));
    assert!(!refused(4032, 3024));
}

#[test]
fn the_largest_decoded_picture_is_within_the_per_picture_bytes() {
    let (w, h) = fit_size(u32::MAX, u32::MAX);
    assert!(texture_bytes(w as usize, h as usize) <= MAX_PICTURE_BYTES);
    assert_eq!(MAX_PICTURE_BYTES, 10_240_000);
}
