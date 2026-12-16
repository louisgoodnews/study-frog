//! `studyfrog script ...` (ADR 0013): `run FILE|JOB [--access read|write|destructive] [--timeout S]
//! [-- ARGS]`, `list`, `daemon [--vault PATH]` and `install-client [DIR]`.

mod args;
mod headless;
mod launch;
mod run;

pub use args::{RunArgs, parse_run_args};
pub use launch::launch_for;

use std::io::Write;
use std::path::PathBuf;

use self::run::run;
use crate::host::Host;
use crate::runtime::paths;

/// Run `studyfrog script <words>`; the exit code.
pub fn run_cli(words: &[String], host: fn() -> Host) -> u8 {
    let Some(p) = paths() else {
        eprintln!("studyfrog script: no application home is known");
        return 2;
    };
    let rest = words.get(1..).unwrap_or_default();
    let result = match words.first().map(String::as_str) {
        Some("run") => run(&p, rest),
        Some("list") => {
            let (text, ok) = crate::script_runner::list_text(&p);
            print!("{text}");
            Ok(u8::from(!ok))
        }
        Some("daemon") => {
            let mut args = vec!["studyfrog".to_owned(), "--control-stdio".to_owned(), "--daemon".to_owned()];
            args.extend(rest.iter().cloned());
            Ok(crate::control_stdio::run(&args, host(), None))
        }
        Some("install-client") => {
            let dir = rest.first().map_or_else(|| crate::script_client::lib_dir(&p.scripts), PathBuf::from);
            crate::script_client::install_client(&dir)
                .map(|n| {
                    let _ = writeln!(std::io::stdout(), "{} ({n} files written)", dir.join("studyfrog").display());
                    0
                })
                .map_err(|e| e.to_string())
        }
        _ => Err("studyfrog script run FILE|JOB [--access read|write|destructive] [--timeout S] [-- ARGS] | list | daemon [--vault PATH] | install-client [DIR]".into()),
    };
    result.unwrap_or_else(|e| {
        eprintln!("studyfrog script: {e}");
        2
    })
}
