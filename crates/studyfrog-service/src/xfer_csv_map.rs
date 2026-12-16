//! Reading CSV and TSV with a column mapping (TASK-0208): the delimiter, the encoding, a header or none and the
//! meaning of each column are detected and can be set. Every problem of the file is collected, with its row and
//! column, so the user (or an AI) can fix them all at once.

mod cells;
mod guess;
mod read;
mod repair;
mod row;
mod text;
mod words;

pub use self::read::{SHOWN_ROWS, read_csv};
pub use self::text::decode;
pub use crate::xfer_csv_types::{
    CsvOptions, CsvRead, Mapping, Problem, Sheet, ai_message, problem_text,
};
