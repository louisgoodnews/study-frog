//! Loading the TrOCR files: the two sections of `config.json` (encoder and decoder), the tokenizer and the
//! weights, on the CPU in f32. The weights are the bytes the checked read returned (DEC-0103), so they are not read
//! a second time, and not mapped (the workspace forbids `unsafe`).

use std::path::Path;

use candle_core::{DType, Device};
use candle_nn::VarBuilder;
use candle_transformers::models::trocr::{TrOCRConfig, TrOCRModel};
use candle_transformers::models::vit::Config as VitConfig;
use studyfrog_slm::recogniser::RecogniseError;
use tokenizers::Tokenizer;

use super::model::WEIGHTS_FILE;

/// The parts a recogniser needs, and the decoder's start and end token ids.
/// The loaded model, its tokenizer and device, and the start and end token ids of the decoder.
pub struct Loaded {
    pub model: TrOCRModel,
    pub tokenizer: Tokenizer,
    pub device: Device,
    pub start: u32,
    pub end: u32,
}

/// Maps a failure of one step to a recogniser error that names the step.
fn failed(what: &str, cause: impl std::fmt::Display) -> RecogniseError {
    RecogniseError::Failed(format!("{what}: {cause}"))
}

/// One section of the vision encoder-decoder configuration, by key.
fn section<T: serde::de::DeserializeOwned>(
    root: &serde_json::Value,
    key: &str,
) -> Result<T, RecogniseError> {
    let value = root
        .get(key)
        .cloned()
        .ok_or_else(|| failed("config.json", format!("no {key} section")))?;
    serde_json::from_value(value).map_err(|e| failed(key, e))
}

/// Load the model in `dir`, from the weights `bytes` that the checked read returned. Assumes the layout in
/// `TROCR_FILES`; the gate has checked it.
pub fn load(dir: &Path, bytes: Vec<u8>) -> Result<Loaded, RecogniseError> {
    let text = std::fs::read(dir.join("config.json")).map_err(|e| failed("config.json", e))?;
    let root: serde_json::Value =
        serde_json::from_slice(&text).map_err(|e| failed("config.json", e))?;
    let encoder: VitConfig = section(&root, "encoder")?;
    let decoder: TrOCRConfig = section(&root, "decoder")?;
    let tokenizer = Tokenizer::from_file(dir.join("tokenizer.json"))
        .map_err(|e| failed("tokenizer.json", e))?;
    let device = Device::Cpu;
    let vb = VarBuilder::from_buffered_safetensors(bytes, DType::F32, &device)
        .map_err(|e| failed(WEIGHTS_FILE, e))?;
    let model = TrOCRModel::new(&encoder, &decoder, vb).map_err(|e| failed("the model", e))?;
    Ok(Loaded {
        model,
        tokenizer,
        device,
        start: decoder.decoder_start_token_id,
        end: decoder.eos_token_id,
    })
}
