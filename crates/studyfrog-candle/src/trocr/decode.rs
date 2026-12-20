//! Greedy decoding: the next token is the most likely one, until the end token or the length limit. The
//! key-value cache is reset first, and after the first step only the newest token is fed in.

use candle_core::{D, Result as CandleResult, Tensor};
use candle_transformers::models::trocr::TrOCRModel;

/// The most tokens one line may produce (the limit of the candle TrOCR example).
pub const MAX_TOKENS: usize = 1000;

/// The token ids the model produced after the start token, up to the end token (which is not included).
pub fn greedy(
    model: &mut TrOCRModel,
    encoded: &Tensor,
    start: u32,
    end: u32,
) -> CandleResult<Vec<u32>> {
    model.reset_kv_cache();
    let mut ids = vec![start];
    for step in 0..MAX_TOKENS {
        let from = if step == 0 { 0 } else { ids.len() - 1 };
        let input = Tensor::new(&ids[from..], encoded.device())?.unsqueeze(0)?;
        let logits = model.decode(&input, encoded, from)?;
        let next = most_likely_last(&logits)?;
        if next == end {
            break;
        }
        ids.push(next);
    }
    Ok(ids.split_off(1))
}

/// The most likely token at the last position of the logits (batch, sequence, vocabulary).
fn most_likely_last(logits: &Tensor) -> CandleResult<u32> {
    let rows = logits.squeeze(0)?;
    let last = rows.get(rows.dim(0)? - 1)?;
    last.argmax(D::Minus1)?.to_scalar::<u32>()
}
