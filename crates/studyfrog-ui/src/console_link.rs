//! The Console's glue in the window (STORY-0133): its lines go to the window's own control protocol
//! (on a thread, since the window answers them in later frames), `script run|list` go to the script
//! runner, and every answer, followed log line and lifecycle event comes back through one channel.
mod rest;
pub use rest::*;

use std::io::{self, Write};
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};

use serde_json::json;

use crate::console_ui::ConsoleMsg;
use crate::control_conn::{ConnCtx, answer};
use crate::control_logs::SharedOut;
use crate::msg::Msg;

/// What the Console talks to.
pub struct ConsoleLink {
    /// The window's control protocol, when it is served.
    pub ctx: Option<ConnCtx>,
    /// Where answers and events are written; each line arrives in `lines`.
    pub out: SharedOut,
    /// Lines coming back.
    pub lines: Receiver<String>,
    /// The Console's connection is open (for followed logs and events).
    pub alive: Arc<AtomicBool>,
    /// The script runner of this window.
    #[cfg(unix)]
    pub runner: Option<crate::script_runner::Runner>,
}

/// A writer that hands each complete line to a channel.
pub struct LineSink {
    /// Where lines go.
    pub tx: Sender<String>,
    /// What came after the last line break.
    pub buf: Vec<u8>,
    /// Called after each line (the window repaints).
    pub wake: Option<crate::control_conn::Wake>,
}

/// Appends written bytes to the line sink and reports how many were written.
fn sink_write(s: &mut LineSink, data: &[u8]) -> io::Result<usize> {
    s.buf.extend_from_slice(data);
    while let Some(end) = s.buf.iter().position(|b| *b == b'\n') {
        let line: Vec<u8> = s.buf.drain(..=end).collect();
        let text = String::from_utf8_lossy(&line).trim_end().to_owned();
        s.tx.send(text)
            .map_err(|_| io::Error::other("the console is gone"))?;
        if let Some(wake) = &s.wake {
            wake();
        }
    }
    Ok(data.len())
}

impl Write for LineSink {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        sink_write(self, data)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
