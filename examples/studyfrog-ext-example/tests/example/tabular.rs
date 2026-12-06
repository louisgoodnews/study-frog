//! Tab- and comma-separated import: tags, quoting, headerless files, delimiter detection and errors.

use studyfrog_ext_example::csv::import_csv;
use studyfrog_ext_example::tsv::import_tsv;

#[test]
fn tab_separated_text_becomes_cards_with_tags_and_skips_headers() {
    let text = "#separator:tab\n#html:true\n\nCapital of France?\tParis\tgeography europe\nLine one<br>two\tAnswer\n";
    let cards = import_tsv(text).unwrap();
    assert_eq!(cards.len(), 2);
    assert_eq!(
        (cards[0].front.as_str(), cards[0].back.as_str()),
        ("Capital of France?", "Paris")
    );
    assert_eq!(cards[0].tags, ["geography", "europe"]);
    assert_eq!(cards[1].front, "Line one\ntwo");
    assert!(cards[1].tags.is_empty());
    assert!(import_tsv("").unwrap().is_empty());
}

#[test]
fn csv_with_quotes_and_commas_in_content() {
    let csv = "stack,kind,title,front,back,tags\nfrench,card,,\"Quelle est la règle, en général?\",\"C'est la règle \"\"standard\"\".\",grammaire;base\n";
    let cards = import_csv(csv).unwrap();
    assert_eq!(cards[0].front, "Quelle est la règle, en général?");
    assert_eq!(cards[0].back, "C'est la règle \"standard\".");
    assert_eq!(cards[0].tags, ["grammaire", "base"]);
}

#[test]
fn headerless_tsv_and_csv_import() {
    let tsv = "Term 1\tDefinition 1\nTerm 2\tDefinition 2\ttag1 tag2\n";
    let cards = import_tsv(tsv).unwrap();
    assert_eq!(cards.len(), 2);
    assert_eq!(cards[0].front, "Term 1");
    assert_eq!(cards[0].tags, Vec::<String>::new());
    assert_eq!(cards[1].tags, ["tag1", "tag2"]);

    let csv = "\"Question 1, with comma\",\"Answer 1\"\n\"Question 2\",\"Answer 2\",\"tag;tag2\"\n";
    let cards = import_csv(csv).unwrap();
    assert_eq!(cards.len(), 2);
    assert_eq!(cards[0].front, "Question 1, with comma");
    assert_eq!(cards[1].tags, ["tag", "tag2"]);
}

#[test]
fn cross_format_delimiter_auto_detection() {
    let csv = "front,back,tags\nWhat is 2+2?,4,math\n";
    let cards = import_tsv(csv).unwrap();
    assert_eq!(cards[0].front, "What is 2+2?");

    let tsv = "front\tback\ttags\nWhat is 3+3?\t6\tmath\n";
    let cards = import_csv(tsv).unwrap();
    assert_eq!(cards[0].front, "What is 3+3?");

    let escaped = "stack,kind,title,front,back,tags\nd,card,,Q?,1. Eins\\n2. Zwei,t\n";
    let c = import_csv(escaped).unwrap();
    assert_eq!(c[0].back, "1. Eins\n2. Zwei");
}

#[test]
fn a_bad_line_is_reported_with_its_number() {
    let e = import_tsv("a\tb\nonly one column\nc\td\n").unwrap_err();
    assert!(e.starts_with("line 2:"), "{e}");
    assert!(
        import_tsv("front\t\n").unwrap_err().contains("line 1"),
        "an empty back is refused"
    );
    assert!(
        import_csv("\"unclosed quote,front,back")
            .unwrap_err()
            .contains("unclosed quote")
    );
    assert!(
        import_csv(",back\n")
            .unwrap_err()
            .contains("front of a card cannot be empty")
    );
    assert!(
        import_csv("stack,kind,title\na,b,c\n")
            .unwrap_err()
            .contains("header must contain front and back columns")
    );
}
