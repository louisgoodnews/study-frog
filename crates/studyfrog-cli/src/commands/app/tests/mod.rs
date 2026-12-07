use crate::commands::app::{GREETING, greet, greeting};

#[test]
fn greeting_is_the_documented_text() {
    assert_eq!(greeting(), "Hello, world!");
    assert_eq!(GREETING, greeting());
}

#[test]
fn greet_returns_the_greeting_as_text_and_data() {
    let outcome = greet();
    assert_eq!(outcome.text, GREETING);
    assert_eq!(outcome.data["greeting"], GREETING);
}
