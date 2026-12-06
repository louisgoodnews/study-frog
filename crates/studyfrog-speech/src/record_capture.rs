//! Opens the default microphone and starts it. The stream runs until its guard is dropped.
//! Holds no state: the caller owns the stream and the channel, and decides when to stop.

use std::sync::mpsc::Sender;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream};

use crate::record_error::RecordError;
use crate::record_stream::build_stream;

/// Starts the default input device, sending mono `f32` blocks on `tx`. Returns the running stream and the
/// device's sample rate. Fails with `NoInputDevice` when the system has no microphone.
pub fn open_default_input(tx: Sender<Vec<f32>>) -> Result<(Stream, u32), RecordError> {
    let device = cpal::default_host()
        .default_input_device()
        .ok_or(RecordError::NoInputDevice)?;
    let supported = device
        .default_input_config()
        .map_err(|e| RecordError::Device(e.to_string()))?;
    let format = supported.sample_format();
    let config = supported.config();
    let stream = match format {
        SampleFormat::F32 => build_stream::<f32>(&device, &config, tx)?,
        SampleFormat::I16 => build_stream::<i16>(&device, &config, tx)?,
        SampleFormat::U16 => build_stream::<u16>(&device, &config, tx)?,
        other => {
            return Err(RecordError::Device(format!(
                "unsupported sample format {other:?}"
            )));
        }
    };
    stream
        .play()
        .map_err(|e| RecordError::Device(e.to_string()))?;
    Ok((stream, config.sample_rate))
}
