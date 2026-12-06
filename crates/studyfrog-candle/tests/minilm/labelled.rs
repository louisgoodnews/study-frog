//! Ten labelled answers: the ones a correct runtime must accept or reject.

/// (reference, answer, should be accepted as correct)
pub(super) const LABELLED: [(&str, &str, bool); 10] = [
    (
        "The mitochondria is the powerhouse of the cell",
        "it produces most of the cell's energy",
        true,
    ),
    (
        "Paris is the capital of France",
        "France's capital city is Paris",
        true,
    ),
    (
        "Water boils at 100 degrees Celsius at sea level",
        "at sea level water reaches its boiling point at 100 C",
        true,
    ),
    (
        "Photosynthesis converts light into chemical energy",
        "plants turn sunlight into stored sugar energy",
        true,
    ),
    (
        "The heart pumps blood around the body",
        "it moves blood through the body",
        true,
    ),
    (
        "The mitochondria is the powerhouse of the cell",
        "the capital of France is Paris",
        false,
    ),
    (
        "Paris is the capital of France",
        "Berlin is the capital of Germany",
        false,
    ),
    (
        "Water boils at 100 degrees Celsius at sea level",
        "ice melts at zero degrees",
        false,
    ),
    (
        "Photosynthesis converts light into chemical energy",
        "the heart pumps blood",
        false,
    ),
    (
        "The heart pumps blood around the body",
        "bananas are yellow",
        false,
    ),
];
