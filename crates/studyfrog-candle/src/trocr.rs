//! The first recogniser: the German TrOCR fine-tune (`fhswf/TrOCR_german_handwritten`, DEC-0090) run by candle
//! on the CPU. The model is opened only after the gate: the files are present and the weights match the
//! SHA-256 the owner approved. Without a model, [`trocr_open`] refuses and the caller offers manual entry.

pub mod approved;
mod decode;
mod gate;
mod load;
mod model;
mod raster;
mod stat;
mod verify;

use std::sync::Mutex;

use candle_core::{Device, Tensor};
use candle_transformers::models::trocr::TrOCRModel;
use studyfrog_slm::recogniser::{InputLine, RecogniseError, Recogniser};
use studyfrog_slm::verified::VerifiedRecord;

use gate::check_layout;
use model::WEIGHTS_FILE;

pub use model::ModelSpec;
pub use verify::read_verified;

/// The recogniser's name, recorded with the note.
pub const TROCR_NAME: &str = "TrOCR German handwritten (fhswf/TrOCR_german_handwritten)";

/// A loaded TrOCR model. Decoding needs the model mutably (its key-value cache), so it sits behind a lock.
pub struct Trocr {
    model: Mutex<TrOCRModel>,
    tokenizer: tokenizers::Tokenizer,
    device: Device,
    start: u32,
    end: u32,
}

/// Maps any failure of a step to a recogniser error that carries its cause.
fn failed(cause: impl std::fmt::Display) -> RecogniseError {
    RecogniseError::Failed(cause.to_string())
}

/// Open the model, with the approved hash checked once per app session (DEC-0103). `record` carries the check from
/// an earlier Convert. Any refusal or error clears it, so the next Convert checks again.
pub fn trocr_open(
    spec: Option<&ModelSpec>,
    record: &mut Option<VerifiedRecord>,
) -> Result<Trocr, RecogniseError> {
    let opened = open_checked(spec, record);
    if opened.is_err() {
        *record = None;
    }
    opened
}

/// The steps of [`trocr_open`] in order: the layout, then the one checked read of the weights, then the model built
/// from those bytes. Refused before any weights are read when no folder is configured or no hash is approved.
fn open_checked(
    spec: Option<&ModelSpec>,
    record: &mut Option<VerifiedRecord>,
) -> Result<Trocr, RecogniseError> {
    let spec = spec
        .ok_or_else(|| RecogniseError::ModelMissing("no model folder is configured".to_owned()))?;
    check_layout(spec)?;
    let approved = spec
        .sha256
        .as_deref()
        .ok_or(RecogniseError::ModelNotApproved)?;
    let (bytes, _hashed) = verify::read_verified(&spec.dir.join(WEIGHTS_FILE), approved, record)?;
    let loaded = load::load(&spec.dir, bytes)?;
    Ok(Trocr {
        model: Mutex::new(loaded.model),
        tokenizer: loaded.tokenizer,
        device: loaded.device,
        start: loaded.start,
        end: loaded.end,
    })
}

/// The line as the encoder's input: three equal channels of the rasterised square.
fn image_tensor(line: &InputLine, device: &Device) -> Result<Tensor, RecogniseError> {
    let plane = raster::rasterise(line);
    Tensor::from_vec(plane.repeat(3), (1, 3, raster::SIDE, raster::SIDE), device).map_err(failed)
}

/// Reads one line with the loaded model: the image is encoded, decoded greedily, and the tokens become text.
fn read_line(trocr: &Trocr, line: &InputLine) -> Result<String, RecogniseError> {
    if line.strokes.is_empty() {
        return Err(RecogniseError::NoInk);
    }
    let image = image_tensor(line, &trocr.device)?;
    let mut guard = trocr
        .model
        .lock()
        .map_err(|_| failed("the model lock is poisoned"))?;
    let model = &mut *guard;
    let encoded = model.encoder().forward(&image).map_err(failed)?;
    let ids = decode::greedy(model, &encoded, trocr.start, trocr.end).map_err(failed)?;
    trocr.tokenizer.decode(&ids, true).map_err(failed)
}

impl Recogniser for Trocr {
    fn name(&self) -> &str {
        TROCR_NAME
    }

    fn recognise_line(&self, line: &InputLine) -> Result<String, RecogniseError> {
        read_line(self, line)
    }
}
