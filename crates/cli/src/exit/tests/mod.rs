use crate::exit::{Exit, code};

#[test]
fn exit_classes_map_to_the_documented_codes() {
    assert_eq!(code(Exit::Success), 0);
    assert_eq!(code(Exit::Failure), 1);
    assert_eq!(code(Exit::Usage), 2);
}
