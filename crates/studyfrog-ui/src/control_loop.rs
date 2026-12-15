//! The run loop of a headless instance: it answers jobs until a signal or a `quit` request ends it
//! (GAP-008, DEC-0068). Moved out of `control_engine` to keep that file under its line limit.

use std::sync::mpsc::Receiver;

use crate::control_cmd::Command;
use crate::control_conn::Job;
use crate::control_engine::{Engine, handle, handle_with};
use crate::control_stop::quit_answer;

/// Answer jobs until a `Quit` arrives, an allowed `quit` request is answered, or every sender is gone.
pub fn engine_loop(e: &mut Engine, jobs: &Receiver<Job>) {
    while let Ok(job) = jobs.recv() {
        match job {
            Job::Run(req, reply) if matches!(req.cmd, Command::Quit) => {
                let (line, stop) = quit_answer(&e.policy, &req);
                let _ = reply.send(line);
                if stop {
                    return;
                }
            }
            Job::Run(req, reply) => {
                let _ = reply.send(handle(e, &req));
            }
            Job::RunScoped(req, reply, p) => {
                let _ = reply.send(handle_with(e, &req, &p));
            }
            Job::Quit => return,
        }
    }
}
