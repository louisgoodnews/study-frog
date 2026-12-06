#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Windows paths in the two places that read them as text: the control line and the picture address.

use studyfrog_ui::control_parse::tokenize;
use studyfrog_ui::images::image_uri;

#[test]
fn a_windows_path_in_a_control_line_keeps_its_backslashes() {
    assert_eq!(
        tokenize(r"vault open C:\Users\me\My Vault").unwrap(),
        ["vault", "open", r"C:\Users\me\My", "Vault"]
    );
    assert_eq!(
        tokenize(r#"export csv "C:\out dir" --stack french"#).unwrap(),
        ["export", "csv", r"C:\out dir", "--stack", "french"]
    );
}

#[test]
fn a_drive_path_becomes_a_file_address_with_a_slash_before_the_letter() {
    assert_eq!(
        image_uri(r"C:\Users\me\vault\", "assets/a.png").as_deref(),
        Some("file:///C:/Users/me/vault/assets/a.png")
    );
    assert_eq!(
        image_uri("/home/me/vault", "assets/a.png").as_deref(),
        Some("file:///home/me/vault/assets/a.png")
    );
}
