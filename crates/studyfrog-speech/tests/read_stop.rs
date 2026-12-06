//! The card's read and stop path through the headless mixer (STORY-0272): the state machine's commands drive the output,
//! and after Stop nothing more is pulled from the mixer. No audio device is needed.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use studyfrog_speech::playback::{headless, is_idle, play, stop};
use studyfrog_speech::read_state::{ReadCommand, ReadEvent, ReadState, next};
use studyfrog_speech::wav::Clip;

fn clip(value: i16, samples: usize) -> Clip {
    Clip {
        samples: vec![value; samples],
        sample_rate: 24_000,
    }
}

#[test]
fn stop_on_the_card_ends_the_output_and_nothing_more_is_queued() {
    let (output, mut source) = headless();

    // A synthesis result arrives for a read in flight: the executor plays the clip it is given.
    let (state, command) = next(
        &ReadState::Reading,
        ReadEvent::Synthesised(Ok(clip(8_000, 48_000))),
    );
    assert_eq!(state, ReadState::Playing);
    let Some(ReadCommand::Play(c)) = command else {
        panic!("expected a Play command");
    };
    play(&output, &c);
    // The first 256 samples are the start lag (playback.rs); the clip is audible after it.
    let before: Vec<f32> = (&mut source).take(2_000).collect();
    assert!(
        before[256..].iter().all(|s| *s > 0.0),
        "the clip is audible before Stop"
    );

    // The Stop control: the executor stops the output.
    let (state, command) = next(&state, ReadEvent::Stop);
    assert_eq!(state, ReadState::Idle);
    assert_eq!(command, Some(ReadCommand::Stop));
    stop(&output);
    let _lag: Vec<f32> = (&mut source).take(240).collect(); // the control's lag: 120 samples, with margin
    let after: Vec<f32> = (&mut source).take(512).collect();
    assert!(after.iter().all(|s| *s == 0.0), "no audio after Stop");
    assert!(is_idle(&output), "nothing stays queued for the card");

    // A clip that was still being synthesised when Stop was pressed is dropped, not queued.
    let (state, command) = next(&state, ReadEvent::Synthesised(Ok(clip(8_000, 48_000))));
    assert_eq!(state, ReadState::Idle);
    assert_eq!(command, None);
    assert!(is_idle(&output));
}
