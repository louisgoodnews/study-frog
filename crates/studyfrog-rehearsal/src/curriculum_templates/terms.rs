//! Meaning and term of a definition line in the notes.

/// The meaning of a definition line: the text after its term, without the final full stop.
pub fn meaning_of(line: &str) -> String {
    let rest = match line.split_once(':') {
        Some((_, meaning)) => meaning,
        None => line
            .split_once(" ist ")
            .or_else(|| line.split_once(" is "))
            .map_or(line, |(_, meaning)| meaning),
    };
    let meaning = rest.trim().trim_end_matches('.').trim();
    if meaning.is_empty() {
        line.to_owned()
    } else {
        meaning.to_owned()
    }
}

/// The term of a definition line: the text before the colon, or the first words before " ist "/" is ".
pub fn term_of(line: &str) -> String {
    match line.split_once(':') {
        Some((t, _)) => t.trim().to_owned(),
        None => line
            .split(" ist ")
            .chain(line.split(" is "))
            .next()
            .unwrap_or(line)
            .trim()
            .to_owned(),
    }
}
