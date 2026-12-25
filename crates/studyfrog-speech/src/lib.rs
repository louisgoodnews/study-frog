//! Read-aloud for English cards (STORY-0272, DEC-0014, DEC-0020, ADR 0016).
//!
//! The voice is the pinned Kokoro-82M English voice (`af_heart`), run by the official sherpa-onnx release binary.
//! Synthesis writes a WAV file in a private work directory; the samples are read into memory and the file is deleted
//! before anything is played. No audio file is kept in the vault, in git or in the work directory after a read.
//!
//! No network call is made here: the crate has no network dependency, and the runtime and the model are local files.

pub mod choice;
pub mod choice_text;
pub mod control;
pub mod lib_path;
pub mod model;
pub mod playback;
pub mod ptt_mic;
pub mod ptt_perform;
pub mod ptt_state;
pub mod ptt_transcriber;
pub mod read_fault;
pub mod read_language;
pub mod read_paths;
pub mod read_state;
pub mod record_background;
pub mod record_error;
pub mod record_fault;
pub mod record_format;
pub mod record_outcome;
pub mod record_resample;
pub mod record_wav;
pub mod runner;
pub mod runtime_failure;
pub mod runtime_layout;
pub mod stt_args;
pub mod stt_background;
pub mod stt_error;
pub mod stt_fault;
pub mod stt_model;
pub mod stt_parse;
pub mod stt_run;
pub mod wav;

mod record_capture;
mod record_stream;

pub use model::{ModelState, check_installed};
pub use runner::{SpeechError, SpeechPaths, synthesise};
pub use wav::Clip;
