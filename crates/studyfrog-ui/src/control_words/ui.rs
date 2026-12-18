//! The words of `ui ...`: `ui` or `ui tree`, `ui find LABEL`, `ui click LABEL`, `ui scroll LABEL down|up
//! [POINTS]` and `ui resize WIDTHxHEIGHT`.

use crate::control_cmd::Command;
use crate::control_cmd::ui::UiCmd;

/// The points a scroll turns when no amount is given.
const DEFAULT_POINTS: i32 = 200;

/// The label the words after the verb name (the rest of the line, so quoting is optional).
fn label(words: &[String], verb: &str) -> Result<String, String> {
    let text = words.get(1..).unwrap_or_default().join(" ");
    if text.trim().is_empty() {
        return Err(format!("ui {verb} needs the label of a widget"));
    }
    Ok(text)
}

/// `ui scroll LABEL down|up [POINTS]`: the last word is the amount when it is a number, then the
/// direction, and the rest is the label.
fn scroll(words: &[String]) -> Result<UiCmd, String> {
    const USAGE: &str = "ui scroll LABEL down|up [POINTS]";
    let mut rest: Vec<&str> = words.iter().skip(1).map(String::as_str).collect();
    let points = match rest.last().and_then(|w| w.parse::<i32>().ok()) {
        Some(n) => {
            rest.pop();
            n
        }
        None => DEFAULT_POINTS,
    };
    let sign = match rest.pop() {
        Some("down") => 1,
        Some("up") => -1,
        _ => return Err(format!("{USAGE} (the direction is down or up)")),
    };
    if rest.is_empty() {
        return Err(format!("{USAGE} (give the label first)"));
    }
    Ok(UiCmd::Scroll {
        label: rest.join(" "),
        points: sign * points,
    })
}

/// `ui resize WIDTHxHEIGHT`, in points (`1600x900`).
fn resize(words: &[String]) -> Result<UiCmd, String> {
    let text = words.get(1).map_or("", String::as_str);
    let (w, h) = text
        .split_once(['x', 'X'])
        .and_then(|(w, h)| Some((w.parse::<u32>().ok()?, h.parse::<u32>().ok()?)))
        .filter(|(w, h)| *w > 0 && *h > 0)
        .ok_or_else(|| format!("ui resize needs WIDTHxHEIGHT in points (not {text:?})"))?;
    Ok(UiCmd::Resize(w, h))
}

/// Parse the words after `ui`.
pub fn parse(rest: &[String]) -> Result<Command, String> {
    let cmd = match rest.first().map(String::as_str) {
        None | Some("tree") => UiCmd::Tree,
        Some("find") => UiCmd::Find(label(rest, "find")?),
        Some("click") => UiCmd::Click(label(rest, "click")?),
        Some("scroll") => scroll(rest)?,
        Some("resize") => resize(rest)?,
        Some(other) => {
            return Err(format!(
                "ui has tree, find LABEL, click LABEL, scroll LABEL down|up and resize WxH (not {other})"
            ));
        }
    };
    Ok(Command::Ui(cmd))
}
