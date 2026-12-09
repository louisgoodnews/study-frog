//! Negotiation from a requested locale to a catalogue: the same language, then English.
use studyfrog_i18n::{load_catalogue, requested_tag, t};

const EN: &str = "common-ok = OK\n";
const DE: &str = "common-ok = Gut\n";

#[test]
fn a_german_locale_without_a_german_catalogue_resolves_to_english() {
    let tag = requested_tag("auto", Some("de-DE"));
    let catalogue = load_catalogue(&tag, &[("en", EN)]).expect("english loads");
    assert_eq!(t(&catalogue, "common-ok"), "OK");
}

#[test]
fn a_regional_german_locale_falls_back_to_the_german_catalogue() {
    let sources = [("en", EN), ("de", DE)];
    let at = load_catalogue(&requested_tag("auto", Some("de-AT")), &sources).expect("loads");
    assert_eq!(t(&at, "common-ok"), "Gut");
    let de = load_catalogue(&requested_tag("auto", Some("de_DE.UTF-8")), &sources).expect("loads");
    assert_eq!(t(&de, "common-ok"), "Gut");
}

#[test]
fn an_unsupported_locale_resolves_to_english_even_with_other_catalogues() {
    let sources = [("en", EN), ("de", DE)];
    let fr = load_catalogue(&requested_tag("auto", Some("fr-FR")), &sources).expect("loads");
    assert_eq!(t(&fr, "common-ok"), "OK");
}
