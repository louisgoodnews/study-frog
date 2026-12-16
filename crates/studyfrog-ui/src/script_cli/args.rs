//! The words of `studyfrog script run`: which job or file they name, and the access, timeout and arguments they set.

use studyfrog_service::scripting::config::Access;

/// What `script run` was asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunArgs {
    /// A job's name or a script file.
    pub what: String,
    /// `--access`.
    pub access: Option<Access>,
    /// `--timeout`.
    pub timeout: Option<u64>,
    /// The words after `--`.
    pub args: Vec<String>,
}

/// Read the words after `script run`.
pub fn parse_run_args(words: &[String]) -> Result<RunArgs, String> {
    let (mine, args) = match words.iter().position(|w| w == "--") {
        Some(i) => (&words[..i], words[i + 1..].to_vec()),
        None => (words, Vec::new()),
    };
    let mut out = RunArgs {
        what: String::new(),
        access: None,
        timeout: None,
        args,
    };
    let mut rest = mine.iter();
    while let Some(w) = rest.next() {
        match w.as_str() {
            "--access" => {
                out.access = Some(match rest.next().map(String::as_str) {
                    Some("read") => Access::Read,
                    Some("write") => Access::Write,
                    Some("destructive") => Access::Destructive,
                    other => {
                        return Err(format!(
                            "--access {} (read, write, destructive)",
                            other.unwrap_or("")
                        ));
                    }
                });
            }
            "--timeout" => {
                let t = rest.next().ok_or("--timeout needs seconds")?;
                out.timeout = Some(
                    t.parse()
                        .map_err(|_| format!("--timeout {t}: not a number"))?,
                );
            }
            other if out.what.is_empty() => other.clone_into(&mut out.what),
            other => out.args.push(other.to_owned()),
        }
    }
    if out.what.is_empty() {
        return Err("give a script file or a job of scripts.toml".into());
    }
    Ok(out)
}
