#![allow(clippy::unwrap_used)]
use super::*;

#[test]
fn take_prefix_cuts_on_a_character_boundary() {
    let (part, used) = take_prefix("héllo", 2);
    assert_eq!(part, "hé");
    assert_eq!(used, 2);
}
