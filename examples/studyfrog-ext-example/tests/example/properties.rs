//! Property test: the importers and the cloze expander never panic, and a front never shows its own gap.

use proptest::prelude::*;
use studyfrog_ext_example::cloze::expand_cloze;
use studyfrog_ext_example::csv::import_csv;
use studyfrog_ext_example::tsv::import_tsv;

proptest! {
    #[test]
    fn nothing_panics_and_a_front_never_leaks_its_own_gap(src in "[a-z {}:c0-9]{0,40}") {
        let _ = import_tsv(&src);
        let _ = import_csv(&src);
        if let Ok(cards) = expand_cloze(&src) {
            prop_assert!(!cards.is_empty());
            prop_assert!(cards.iter().all(|c| !c.front.contains("**")));
        }
    }
}
