use super::{counted, noun};

#[test]
fn one_takes_the_singular_and_every_other_count_the_plural() {
    assert_eq!(counted(1_u32, "day", "days"), "1 day");
    assert_eq!(counted(0_usize, "page", "pages"), "0 pages");
    assert_eq!(counted(2_i64, "day", "days"), "2 days");
    assert_eq!(noun(1_i64, "run", "runs"), "run");
    assert_eq!(noun(3_usize, "item", "items"), "items");
}
