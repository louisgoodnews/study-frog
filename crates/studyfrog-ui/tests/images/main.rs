#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Pictures in Markdown: parsing, which paths may be shown, and the helper text edits.

use studyfrog_md::blocks::{Block, Link, parse_blocks};
use studyfrog_ui::images::{append_line, image_markdown, image_uri};

#[test]
fn an_image_becomes_a_span_with_its_description_and_path() {
    let blocks = parse_blocks("Look: ![A map](assets/map.png) and ![](b.jpg)");
    let Block::Paragraph(spans) = &blocks[0] else {
        panic!("{blocks:?}")
    };
    let images: Vec<(&str, &Link)> = spans
        .iter()
        .filter_map(|s| s.link.as_ref().map(|l| (s.text.as_str(), l)))
        .collect();
    assert_eq!(
        images,
        [
            ("A map", &Link::Image("assets/map.png".into())),
            ("", &Link::Image("b.jpg".into()))
        ]
    );
}

#[test]
fn only_plain_relative_picture_paths_are_shown() {
    let root = "/home/me/vault/";
    assert_eq!(
        image_uri(root, "assets/a.PNG").as_deref(),
        Some("file:///home/me/vault/assets/a.PNG")
    );
    for bad in [
        "../x.png",
        "/etc/x.png",
        "a/../../x.png",
        "http://x/y.png",
        "C:\\x.png",
        "assets/a.svg",
        "assets/a",
        "",
        "./a.png",
    ] {
        assert_eq!(image_uri(root, bad), None, "{bad}");
    }
}

#[test]
fn the_inserted_markdown_names_the_picture_and_sits_on_its_own_line() {
    assert_eq!(
        image_markdown("assets/my-map-1a2b3c4d.png"),
        "![my-map-1a2b3c4d](assets/my-map-1a2b3c4d.png)"
    );
    assert_eq!(append_line("", "X"), "X\n");
    assert_eq!(append_line("text", "X"), "text\n\nX\n");
    assert_eq!(append_line("text\n", "X"), "text\n\nX\n");
    assert_eq!(append_line("text\n\n", "X"), "text\n\nX\n");
}

mod crop;
mod flow;
#[allow(unused_imports)]
use flow::*;
