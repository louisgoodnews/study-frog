//! The `rehearse speech` control words (STORY-0322, STORY-0323): press and release the push-to-talk button of the
//! open run, or hold it for a number of seconds and report the transcript with its timings.

use std::time::{Duration, Instant};

use serde_json::{Value, json};
use studyfrog_speech::ptt_state::PttEvent;

use crate::control_cmd::{Command, RehearseCmd, Request};
use crate::control_conn::ConnCtx;
use crate::control_plan::Plan;
use crate::control_reply::ok_line;
use crate::msg::{Msg, MsgRehearsal};
use crate::state::State;

/// One `rehearse speech` word.
#[derive(Debug, Clone, PartialEq)]
pub enum SpeechCmd {
    /// Press the button and hold it: the microphone starts recording.
    Press,
    /// Release it: the recording stops and is transcribed with the chosen model.
    Release,
    /// Press, hold for this many seconds, release, and answer with the transcript and its timings.
    Record(f64),
}

/// Reads the words after `rehearse speech`: `press`, `release`, or `record <seconds>` (0.5 to 60 seconds).
pub fn parse(words: &[String]) -> Result<SpeechCmd, String> {
    match words.first().map(String::as_str).unwrap_or("") {
        "press" => Ok(SpeechCmd::Press),
        "release" => Ok(SpeechCmd::Release),
        "record" => {
            let text = words.get(1).ok_or("missing seconds")?;
            let secs: f64 = text
                .parse()
                .map_err(|_| format!("seconds must be a number, not {text}"))?;
            if !(0.5..=60.0).contains(&secs) {
                return Err("seconds must be between 0.5 and 60".to_owned());
            }
            Ok(SpeechCmd::Record(secs))
        }
        other => Err(format!(
            "unknown speech step {other:?} (press, release, record <seconds>)"
        )),
    }
}

/// The message for a press or a release. A press is refused while the button is disabled (no speech model is present),
/// the same rule the button applies.
pub fn plan(state: &State, cmd: &SpeechCmd) -> Result<Plan, String> {
    if state.rehearse.run.is_none() {
        return Err("no rehearsal run is open".to_owned());
    }
    let event = match cmd {
        SpeechCmd::Release => PttEvent::Released,
        SpeechCmd::Press | SpeechCmd::Record(_) => {
            if crate::speech_choice::notice::needed(&state.app) {
                return Err("the voice notice is not acknowledged yet: the learner must accept it on the run screen".to_owned());
            }
            if !crate::speech_choice::ptt::ready(state) {
                return Err(
                    "the push-to-talk button is disabled: no speech model is present".to_owned(),
                );
            }
            PttEvent::Pressed
        }
    };
    Ok(vec![vec![Msg::Rehearsal(MsgRehearsal::Speech(event))]])
}

/// Whether a reply line says `"ok": true`.
fn is_ok(line: &str) -> bool {
    serde_json::from_str::<Value>(line)
        .ok()
        .and_then(|v| v["ok"].as_bool())
        == Some(true)
}

/// Sends one `rehearse speech` step through the owner of the model and returns its reply line.
fn step(ctx: &ConnCtx, id: &Value, cmd: SpeechCmd) -> String {
    let request = Request {
        id: id.clone(),
        cmd: Command::Rehearse(RehearseCmd::Speech(cmd)),
    };
    crate::control_conn::ask(ctx, request)
}

/// Presses, holds for `secs`, releases, waits until the transcript is written, and answers with the state, the time
/// held, and the time from release to the settled state. A refused press or release is returned as it was.
pub fn record(ctx: &ConnCtx, id: &Value, secs: f64) -> String {
    crate::speech_choice::ptt_level::clear();
    let pressed = step(ctx, id, SpeechCmd::Press);
    if !is_ok(&pressed) {
        return pressed;
    }
    hold(secs);
    let released_at = Instant::now();
    let released = step(ctx, id, SpeechCmd::Release);
    if !is_ok(&released) {
        return released;
    }
    let settle = crate::control_conn::ask(
        ctx,
        Request {
            id: id.clone(),
            cmd: Command::Settle,
        },
    );
    let settled_ms = released_at.elapsed().as_millis();
    if !is_ok(&settle) {
        return settle;
    }
    let state = crate::control_conn::ask(
        ctx,
        Request {
            id: id.clone(),
            cmd: Command::State,
        },
    );
    let state: Value = serde_json::from_str(&state).unwrap_or(Value::Null);
    ok_line(
        id,
        json!({
            "held_seconds": secs,
            "release_to_settled_ms": settled_ms,
            "level": level_json(crate::speech_choice::ptt_level::last()),
            "state": state["result"],
        }),
    )
}

/// Waits while the button is held. The one blocking call of the speech words: a command-line edge, like `cli::pause`.
#[allow(clippy::disallowed_methods)]
fn hold(secs: f64) {
    std::thread::sleep(Duration::from_secs_f64(secs));
}

/// The level of the recording as JSON: samples, peak and rms, or null when no file was measured.
fn level_json(level: Option<crate::speech_choice::ptt_level::Level>) -> Value {
    match level {
        Some(l) => json!({"samples": l.samples, "peak": l.peak, "rms": l.rms}),
        None => Value::Null,
    }
}
