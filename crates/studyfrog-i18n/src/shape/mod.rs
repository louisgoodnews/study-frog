//! Contextual forms of Arabic letters, so that joined letters join when the text is drawn left to right.
//! `epaint` shapes text but does not choose these forms, so they are chosen here, from the logical order.

mod table;

use table::FORMS;

/// Lam, which forms a ligature with the alef letters below.
const LAM: char = '\u{644}';

/// The lam-alef ligatures as `(alef, isolated, final)`.
const LAM_ALEFS: [(char, u32, u32); 4] = [
    ('\u{622}', 0xFEF5, 0xFEF6),
    ('\u{623}', 0xFEF7, 0xFEF8),
    ('\u{625}', 0xFEF9, 0xFEFA),
    ('\u{627}', 0xFEFB, 0xFEFC),
];

/// The forms of a letter in `table`, `[isolated, final, initial, medial]`; `None` for other characters.
fn forms(c: char) -> Option<[u32; 4]> {
    FORMS.iter().find(|(l, _)| *l == c).map(|(_, f)| *f)
}

/// Combining marks do not break a join, so the letters on either side of them still join.
fn transparent(c: char) -> bool {
    matches!(c, '\u{64B}'..='\u{65F}' | '\u{670}')
}

/// Index of the nearest letter before (`back`) or after `at`, skipping combining marks.
fn neighbour(chars: &[char], at: usize, back: bool) -> Option<usize> {
    let mut i = at;
    loop {
        i = if back { i.checked_sub(1)? } else { i + 1 };
        match chars.get(i) {
            None => return None,
            Some(c) if !transparent(*c) => return Some(i),
            Some(_) => {}
        }
    }
}

/// Whether the letter joins the letter after it: it has an initial form.
fn joins_forward(c: char) -> bool {
    forms(c).is_some_and(|f| f[2] != 0)
}

/// Whether the letter joins the letter before it: it has a final form.
fn joins_back(c: char) -> bool {
    forms(c).is_some_and(|f| f[1] != 0)
}

/// The text with each Arabic letter replaced by its contextual form. Other characters are kept.
pub fn shape(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let before = neighbour(&chars, i, true).map(|j| chars[j]);
        let after = neighbour(&chars, i, false);
        if c == LAM
            && let Some(j) = after
        {
            if let Some((_, iso, fin)) = LAM_ALEFS.iter().find(|(a, _, _)| *a == chars[j]) {
                let back = before.is_some_and(joins_forward);
                out.push(char::from_u32(if back { *fin } else { *iso }).unwrap_or(c));
                i = j + 1;
                continue;
            }
        }
        let back = before.is_some_and(joins_forward) && joins_back(c);
        let fwd = joins_forward(c) && after.is_some_and(|j| joins_back(chars[j]));
        let index = usize::from(back) + 2 * usize::from(fwd);
        let form = forms(c).map_or(0, |f| f[index]);
        out.push(char::from_u32(if form == 0 { u32::from(c) } else { form }).unwrap_or(c));
        i += 1;
    }
    out
}
