//! The picture worker (DEC-0102): one thread that decodes the queued pictures in order, so a decode never runs
//! on the UI thread and one decode buffer is held at a time. Each finished decode is sent back, and the window
//! is asked to repaint. The addresses queued and not yet finished are kept here too.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

use eframe::egui::{self, ColorImage};

use crate::picture_decode::decode;

/// One picture to decode: its address, its file and the context to ask for a repaint.
pub struct Job {
    /// The picture's address, which is also its texture name.
    pub uri: String,
    /// The file the picture is read from.
    pub file: PathBuf,
    /// The context of the window that asked, repainted when the decode is done.
    pub ctx: egui::Context,
}

/// A finished decode: the address and its pixels, `None` when the picture is refused or cannot be read.
pub struct Done {
    /// The picture's address, as the job had it.
    pub uri: String,
    /// The decoded pixels, scaled to the size rule, or `None` for a miss.
    pub image: Option<ColorImage>,
}

/// The worker's ends and its queue: jobs go in, finished decodes come out.
pub struct Worker {
    /// Where the jobs are sent; the worker thread ends once it is dropped.
    jobs: Sender<Job>,
    /// Where the finished decodes arrive.
    done: Receiver<Done>,
    /// The addresses queued and not yet finished, so a picture is never decoded twice at once.
    pub pending: HashSet<String>,
}

/// Start the worker thread, with an empty queue.
pub fn start() -> Worker {
    let (jobs, job_rx) = channel::<Job>();
    let (done_tx, done) = channel::<Done>();
    // A failed spawn drops the job receiver, so every later submit reports the worker as gone.
    let _ = thread::Builder::new()
        .name("studyfrog-picture".to_owned())
        .spawn(move || run(&job_rx, &done_tx));
    Worker {
        jobs,
        done,
        pending: HashSet::new(),
    }
}

/// The worker's loop: decode each job in turn, send the result back and ask the window to repaint.
fn run(jobs: &Receiver<Job>, done: &Sender<Done>) {
    while let Ok(job) = jobs.recv() {
        let image = decode(&job.file);
        let sent = done.send(Done { uri: job.uri, image }).is_ok();
        job.ctx.request_repaint();
        if !sent {
            break;
        }
    }
}

/// Queue a decode. `false` when the worker is gone, so the picture cannot be decoded.
pub fn submit(worker: &Worker, job: Job) -> bool {
    worker.jobs.send(job).is_ok()
}

/// The decodes that have finished since the last call, without waiting for any.
pub fn collect(worker: &Worker) -> Vec<Done> {
    worker.done.try_iter().collect()
}

#[cfg(test)]
mod tests;
