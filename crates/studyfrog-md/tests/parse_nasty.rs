#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Scalars that look like YAML syntax, and separators inside bodies, must survive a round trip.

use studyfrog_core::meta::Meta;
use studyfrog_core::uid::Uid;
use studyfrog_md::doc::{CardDoc, Doc, NoteDoc};
use studyfrog_md::error::RenderError;
use studyfrog_md::parse::parse_doc;
use studyfrog_md::render::render_doc;

fn meta(title: &str, tags: &[&str]) -> Meta {
    Meta {
        uid: Uid(7),
        title: title.to_owned(),
        tags: tags.iter().map(|t| (*t).to_owned()).collect(),
        aliases: Vec::new(),
        created: None,
        updated: None,
    }
}

#[test]
fn scalars_that_look_like_yaml_syntax_survive() {
    let titles = [
        "yes",
        "null",
        "~",
        "true",
        "1e3",
        "0x1F",
        "123",
        "- dash",
        ": colon",
        "a: b",
        "#hash",
        "  padded  ",
        "'quoted'",
        "\"dq\"",
        "---",
        "...",
        "key: [x]",
        "{a}",
        "é\u{1F438}",
        "a # b",
        "!tag",
        "&anchor",
        "*alias",
        "|",
        ">",
        "@at",
        "%pct",
        "`tick`",
    ];
    for title in titles {
        let doc = Doc::Note(NoteDoc {
            meta: meta(title, &[title]),
            rehearse_title: false,
            body: String::new(),
            extra: Vec::new(),
        });
        let text = render_doc(&doc).unwrap();
        assert_eq!(parse_doc(&text), Ok(doc), "title {title:?}\n{text}");
    }
}

#[test]
fn separator_inside_front_is_detected_not_corrupted() {
    for front in ["a\n???\nb", "```\nopen fence", "~~~~\nx\n~~~"] {
        let doc = Doc::Card(CardDoc {
            meta: meta("t", &[]),
            reversible: false,
            front: front.into(),
            back: "b".into(),
            extra: Vec::new(),
        });
        assert_eq!(
            render_doc(&doc),
            Err(RenderError::AmbiguousSeparator),
            "{front:?}"
        );
    }
    let fine = Doc::Card(CardDoc {
        meta: meta("t", &[]),
        reversible: true,
        front: "```\n???\n```".into(),
        back: "???".into(),
        extra: Vec::new(),
    });
    assert_eq!(parse_doc(&render_doc(&fine).unwrap()), Ok(fine));
}
