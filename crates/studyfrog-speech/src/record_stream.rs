//! Builds one input stream for a known sample type. The callback mixes each frame down to mono `f32` and sends the
//! block over `tx`, so the audio thread never blocks on a lock. Stream errors are not reported after start.

use std::sync::mpsc::Sender;

use cpal::traits::DeviceTrait;
use cpal::{Device, SizedSample, Stream, StreamConfig};

use crate::record_error::RecordError;

/// Opens an input stream on `device` whose samples are of type `T`, sending mono blocks on `tx`.
pub fn build_stream<T>(
    device: &Device,
    config: &StreamConfig,
    tx: Sender<Vec<f32>>,
) -> Result<Stream, RecordError>
where
    T: SizedSample,
    f32: cpal::FromSample<T>,
{
    let channels = usize::from(config.channels.max(1));
    device
        .build_input_stream::<T, _, _>(
            config,
            move |data: &[T], _: &cpal::InputCallbackInfo| {
                let mono: Vec<f32> = data
                    .chunks(channels)
                    .map(|frame| {
                        let sum: f32 = frame.iter().map(|s| s.to_sample::<f32>()).sum();
                        sum / frame.len() as f32
                    })
                    .collect();
                let _ = tx.send(mono);
            },
            |_error| {},
            None,
        )
        .map_err(|e| RecordError::Device(e.to_string()))
}
