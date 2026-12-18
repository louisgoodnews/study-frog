use super::*;

pub(super) fn expanded(text: &str) -> Option<(String, (usize, usize))> {
    let caret = text.chars().count();
    let (range, e) = macro_before(text, caret)?;
    Some(expand_in(text, range, &e))
}

#[test]
pub(super) fn table_makes_a_default_table_and_a_size_makes_that_many_columns_and_rows() {
    let (t, (a, b)) = expanded("{table}").unwrap();
    assert!(
        t.starts_with("| Column 1 | Column 2 |\n|---|---|\n|"),
        "{t}"
    );
    assert_eq!(
        t.chars().skip(a).take(b - a).collect::<String>(),
        "Column 1",
        "the cursor is in the first cell"
    );
    let (t, _) = expanded("{table:3x4}").unwrap();
    assert_eq!(t.lines().count(), 6, "a header, the rule and four rows");
    assert_eq!(t.lines().next().unwrap().matches("Column").count(), 3);
    for tex in [t.as_str(), expanded("{table}").unwrap().0.as_str()] {
        assert!(matches!(parse_blocks(tex)[0], Block::Table { .. }), "{tex}");
    }
    assert!(
        expanded("{table:0x2}").is_none()
            && expanded("{table:99x99}").is_none()
            && expanded("{table:big}").is_none()
    );
}

#[test]
pub(super) fn the_other_macros_write_the_markdown_the_preview_reads() {
    assert_eq!(expanded("{toc}").unwrap().0, "[TOC]");
    let (t, (a, b)) = expanded("{code:python}").unwrap();
    assert_eq!(t, "```python\ncode\n```");
    assert_eq!(t.chars().skip(a).take(b - a).collect::<String>(), "code");
    assert_eq!(expanded("{code}").unwrap().0, "```\ncode\n```");
    assert_eq!(expanded("{quote}").unwrap().0, "> quote");
    let (t, _) = expanded("{color:Red}").unwrap();
    assert_eq!(t, "<span style=\"color:#c0392b\">coloured</span>");
    assert!(expanded("{color:pink}").is_none());
    let (range, e) = macro_before("{image}", 7).unwrap();
    assert!(e.picture && range == (0, 7));
}

#[test]
pub(super) fn unknown_or_unfinished_macros_stay_as_typed() {
    for text in [
        "{nothing}",
        "{toc",
        "toc}",
        "{toc:extra}",
        "a {b {toc}x",
        "{to\nc}",
    ] {
        let caret = text.chars().count();
        if text.ends_with('}') && text.contains("{toc}") {
            continue;
        }
        assert!(macro_before(text, caret).is_none(), "{text:?}");
    }
    assert!(
        macro_before("{toc}", 3).is_none(),
        "the caret must be right after the brace"
    );
}

#[test]
pub(super) fn a_block_macro_in_the_middle_of_a_line_gets_lines_of_its_own() {
    let text = "see {toc} here";
    let (range, e) = macro_before(&text[..9], 9).unwrap();
    let (out, _) = expand_in(text, range, &e);
    assert_eq!(out, "see \n\n[TOC]\n here");
    let (out, _) = expand_in("a\n{toc}", (2, 7), &e);
    assert_eq!(out, "a\n[TOC]");
}

#[test]
pub(super) fn the_list_of_macros_is_data_with_a_help_text_each() {
    let names: Vec<_> = MACROS.iter().map(|m| m.name).collect();
    for required in [
        "table",
        "toc",
        "code",
        "quote",
        "image",
        "color",
        "rule",
        "header",
        "arrow_right",
        "arrow_left",
        "hide",
        "panel",
        "link",
        "bold",
        "italic",
        "graph",
    ] {
        assert!(names.contains(&required), "missing macro: {required}");
    }
    assert!(
        MACROS
            .iter()
            .all(|m| m.usage.starts_with('{') && !m.help.is_empty())
    );
}

#[test]
pub(super) fn hash_prefixed_macros_are_escaped_and_not_expanded() {
    for text in ["{#code}", "{#table}", "{#rule}", "{#toc}", "{#bold:test}"] {
        assert!(
            macro_before(text, text.len()).is_none(),
            "should not expand escaped: {text}"
        );
    }
}
