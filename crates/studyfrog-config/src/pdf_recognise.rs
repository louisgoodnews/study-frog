//! The recogniser's side of handwriting conversion (STORY-0267, ADR 0018): the input form the strokes of a
//! page or selection are collected into, the line grouping, the recogniser trait and the model's layout.
//! Pure; no file or model access. The model itself is run by `studyfrog-candle`.

mod input;
mod lines;
mod model;
mod recogniser;

pub use input::{
    InputLine, InputPoint, InputStroke, RecogniserInput, collect_page, collect_selection,
};
pub use lines::{LINE_GAP_FACTOR, group_lines};
pub use model::{ModelSpec, TROCR_FILES, WEIGHTS_FILE};
pub use recogniser::{RecogniseError, Recogniser};
