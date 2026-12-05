//! Whether the last token typed in the editor is finished, for the save flow.

/// True when typing turned `old` into `new` and the last character put in is a whitespace or a line break, so a
/// token (a word) is finished. A deletion never finishes one.
pub fn token_done(old: &str, new: &str) -> bool {
    let (old_len, new_len) = (old.chars().count(), new.chars().count());
    let prefix = old
        .chars()
        .zip(new.chars())
        .take_while(|(a, b)| a == b)
        .count();
    let room = old_len.min(new_len) - prefix;
    let suffix = old
        .chars()
        .rev()
        .zip(new.chars().rev())
        .take(room)
        .take_while(|(a, b)| a == b)
        .count();
    let end = new_len - suffix;
    end > prefix && new.chars().nth(end - 1).is_some_and(char::is_whitespace)
}
