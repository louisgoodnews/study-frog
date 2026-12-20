//! The approved handwriting model (DEC-0094): its folder under the models folder, its Hugging Face revision and the
//! SHA-256 of its weights, as the owner approved them. These are the only values the application opens a model with.

use std::path::Path;

use studyfrog_slm::recogniser::{RecogniseError, Recogniser};
use studyfrog_slm::verified::VerifiedRecord;

use super::{ModelSpec, trocr_open};

/// The folder of the approved model, relative to the models folder (`models/handwriting/...`).
pub const FOLDER: &str = "handwriting/trocr-german-handwritten";

/// The Hugging Face revision the files are read from (`fhswf/TrOCR_german_handwritten`, DEC-0094).
pub const REVISION: &str = "f43d8831af99105e9dbb718fcfc8373c0010174d";

/// The approved SHA-256 of the weights file, in lower-case hex (DEC-0094).
pub const SHA256: &str = "de633614afb8b25f625c7c9d8596e33cb6eb71a4854bd5e3d1acd767483f5bae";

/// Opens the approved model from the models folder `models` as a recogniser. `record` is the verified check the worker
/// keeps for the app session (DEC-0103). Refused, before the weights are read, when its files are missing or no hash
/// is approved; refused after the read when the weights do not match [`SHA256`].
pub fn open_approved(
    models: &Path,
    record: &mut Option<VerifiedRecord>,
) -> Result<Box<dyn Recogniser>, RecogniseError> {
    let spec = ModelSpec {
        dir: models.join(FOLDER),
        sha256: Some(SHA256.to_owned()),
    };
    trocr_open(Some(&spec), record).map(|t| Box::new(t) as Box<dyn Recogniser>)
}
