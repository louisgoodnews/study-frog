//! Registering the extension adds its importers and card type, once.

use studyfrog_ext::registry::{find_card_type, importer_for_file, registry_new};
use studyfrog_ext_example::register;

#[test]
fn registering_adds_both_extension_points_once() {
    let mut r = registry_new();
    register(&mut r).unwrap();
    assert_eq!(
        importer_for_file(&r, "deck.tsv").unwrap().id,
        "tab-separated"
    );
    assert_eq!(importer_for_file(&r, "deck.csv").unwrap().id, "csv");
    assert_eq!(
        find_card_type(&r, "cloze").unwrap().name,
        "Cloze (fill in the gaps)"
    );
    assert!(
        register(&mut r).unwrap_err().contains("already registered"),
        "twice is refused"
    );
}
