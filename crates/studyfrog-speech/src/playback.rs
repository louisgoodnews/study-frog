//! Plays a [`Clip`] from memory through rodio. Nothing is written to disk here.
//!
//! The output is held by the application for as long as the window is open. [`stop`] ends the current clip at once and
//! leaves nothing queued; [`is_idle`] reports whether the output has nothing to play.

use std::sync::Mutex;

use rodio::buffer::SamplesBuffer;
use rodio::mixer::{Mixer, MixerSource};
use rodio::{DeviceSinkBuilder, MixerDeviceSink, Player};

use crate::wav::Clip;

/// The Kokoro output: mono, 24 000 Hz. The clip is played as it is, without resampling.
const OUTPUT_CHANNELS: rodio::ChannelCount = rodio::nz!(1);
/// The sample rate the speech output is played at, in hertz.
const OUTPUT_SAMPLE_RATE: rodio::SampleRate = rodio::nz!(24_000);

/// The mixer of one audio output, and the player that plays the current clip.
///
/// Each clip gets a fresh player: dropping the old one stops its audio without waiting for it, and a new player has
/// no stop flag to wait on. `_device` keeps the OS audio stream open when there is one.
pub struct Output {
    mixer: Mixer,
    player: Mutex<Player>,
    _device: Option<MixerDeviceSink>,
}

/// Why no output could be opened.
#[derive(Debug)]
pub enum OutputError {
    /// No default audio output could be opened; the caller shows the read-aloud control as unavailable.
    NoDevice(String),
}

/// Opens the default audio output. Fails when the system has no usable device.
pub fn open_default() -> Result<Output, OutputError> {
    let device =
        DeviceSinkBuilder::open_default_sink().map_err(|e| OutputError::NoDevice(e.to_string()))?;
    let mixer = device.mixer().clone();
    let player = Player::connect_new(&mixer);
    Ok(Output {
        mixer,
        player: Mutex::new(player),
        _device: Some(device),
    })
}

/// An output with no device, for tests and for driving the mixer by hand. The second value is the mixer's source:
/// pulling samples from it plays the queued audio.
pub fn headless() -> (Output, MixerSource) {
    let (mixer, source): (Mixer, MixerSource) =
        rodio::mixer::mixer(OUTPUT_CHANNELS, OUTPUT_SAMPLE_RATE);
    let player = Player::connect_new(&mixer);
    (
        Output {
            mixer,
            player: Mutex::new(player),
            _device: None,
        },
        source,
    )
}

/// Replaces whatever is playing with `clip`. The samples are converted to the output's format (mono, 24 kHz).
pub fn play(output: &Output, clip: &Clip) {
    let samples: Vec<f32> = clip
        .samples
        .iter()
        .map(|s| f32::from(*s) / 32_768.0)
        .collect();
    let fresh = Player::connect_new(&output.mixer);
    fresh.append(SamplesBuffer::new(
        OUTPUT_CHANNELS,
        OUTPUT_SAMPLE_RATE,
        samples,
    ));
    fresh.play();
    // Replacing the player drops the old one, which stops its queued audio.
    let mut current = output
        .player
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    *current = fresh;
}

/// Stops the current clip and drops whatever is queued for it. Non-blocking.
pub fn stop(output: &Output) {
    let current = output
        .player
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    current.stop();
}

/// True when nothing is queued or playing.
pub fn is_idle(output: &Output) -> bool {
    let current = output
        .player
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    current.empty()
}
