//! Greedy decoding of one 30-second window with Whisper, without timestamps (the candle example's loop,
//! reduced to the single-window case that every clip here fits in).

use candle_core::{Device, Tensor};
use candle_transformers::models::whisper::{model::Whisper, EOT_TOKEN, NO_TIMESTAMPS_TOKEN, SOT_TOKEN, TRANSCRIBE_TOKEN};
use std::error::Error;

/// The most tokens the decoder will produce for one segment.
const MAX_TOKENS: usize = 224;

/// The id of a named token in the tokenizer, or an error when the tokenizer does not know it.
fn token_id(tok: &tokenizers::Tokenizer, name: &str) -> Result<u32, Box<dyn Error + Send + Sync>> {
    tok.token_to_id(name)
        .ok_or_else(|| format!("tokenizer has no token {name}").into())
}

/// Index of the largest logit that is not suppressed.
fn argmax_allowed(logits: &[f32], suppress: &[u32]) -> u32 {
    let mut best = (0usize, f32::NEG_INFINITY);
    for (i, &v) in logits.iter().enumerate() {
        if v > best.1 && !suppress.contains(&(i as u32)) {
            best = (i, v);
        }
    }
    best.0 as u32
}

/// Transcribes an audio clip with the Whisper model and returns the decoded text.
pub fn transcribe(
    model: &mut Whisper,
    tok: &tokenizers::Tokenizer,
    mel: &Tensor,
    lang_token: &str,
    device: &Device,
) -> Result<String, Box<dyn Error + Send + Sync>> {
    let audio = model.encoder.forward(mel, true)?;
    let eot = token_id(tok, EOT_TOKEN)?;
    let suppress = model.config.suppress_tokens.clone();
    let mut tokens = vec![
        token_id(tok, SOT_TOKEN)?,
        token_id(tok, lang_token)?,
        token_id(tok, TRANSCRIBE_TOKEN)?,
        token_id(tok, NO_TIMESTAMPS_TOKEN)?,
    ];
    let prompt_len = tokens.len();
    for step in 0..MAX_TOKENS {
        let input = Tensor::new(tokens.as_slice(), device)?.unsqueeze(0)?;
        let ys = model.decoder.forward(&input, &audio, step == 0)?;
        let seq = ys.dim(1)?;
        let last = ys.narrow(1, seq - 1, 1)?;
        let logits = model.decoder.final_linear(&last)?.flatten_all()?.to_vec1::<f32>()?;
        let next = argmax_allowed(&logits, &suppress);
        if next == eot {
            break;
        }
        tokens.push(next);
    }
    model.reset_kv_cache();
    Ok(tok.decode(&tokens[prompt_len..], true)?.trim().to_string())
}
