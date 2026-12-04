#![allow(clippy::unwrap_used)]
use super::*;

#[test]
fn headings_make_the_topics_and_code_fences_do_not() {
    let md = "# Gütekriterien\nObjektivität is the independence of results from the tester, and more.\n\n## Reliabilität\nReliabilität: consistency of measurement over time.\n```\n# not a heading\n```\n";
    let chunks = chunk_markdown(md);
    let topics: Vec<&str> = chunks.iter().map(|c| c.topic.as_str()).collect();
    assert_eq!(topics, ["Gütekriterien", "Reliabilität"]);
    assert!(
        chunks[1]
            .definitions
            .iter()
            .any(|d| d.starts_with("Reliabilität: consistency"))
    );
}

#[test]
fn formulas_are_found() {
    let (_, f) = terms("s_e = s_x * sqrt(1 - r_xx)\nplain sentence here");
    assert_eq!(f, ["s_e = s_x * sqrt(1 - r_xx)"]);
}

#[test]
fn long_topics_are_cut_into_pieces_under_the_limit() {
    let para = "word ".repeat(200);
    let md = format!("# Long\n{para}\n\n{para}\n\n{para}\n");
    let chunks = chunk_markdown(&md);
    assert!(chunks.len() >= 2);
    assert!(
        chunks
            .iter()
            .all(|c| c.text.chars().count() <= MAX_CHUNK_CHARS)
    );
}
