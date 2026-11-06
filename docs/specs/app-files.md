# Application files and logs

StudyFrog keeps its application files under one folder, `~/.local/share/studyfrog/` (STORY-0122).

| Path | What it holds |
|---|---|
| `config/` | `app.toml`, `profiles.toml`, `secrets.toml` (provider keys, `0600`), `profiles/<name>/` |
| `logs/studyfrog.log` | Human-readable lines: `2026-11-06T10:00:00Z [error] notice: text` |
| `logs/console.jsonl` | One JSON object per line: `at`, `level`, `source`, `text` |
| `models/` | Downloaded local models |
| `run/` | Runtime files of a running instance (reserved for the control protocol, EPIC-038) |

## Choosing the folder
1. `STUDYFROG_HOME`, if set (isolated test runs).
2. `$XDG_DATA_HOME/studyfrog`, if set.
3. `$HOME/.local/share/studyfrog`.

## Moving from the old settings folder
On start-up the files of the old folder (`$XDG_CONFIG_HOME/studyfrog`, else `~/.config/studyfrog`) are
copied into `config/` **where the new file is missing**. Nothing already in `config/` is overwritten,
and the old files are left in place. `secrets.toml` is set to `0600` after the copy.

## Logs
- Every notice shown in the window is written to both log files.
- Each file rotates when it would grow past 5 MB. The live file is kept, and up to three older files
  (`.1` newest, `.3` oldest) are kept beside it.
- Not yet logged: worker events and errors that never reach a notice. Open under STORY-0122.

## Command line
- `studyfrog --print-paths` lists the folders and both log files.
- `studyfrog logs [--tail N]` prints the last `N` lines (default 50) of `console.jsonl`. `--follow` is not implemented.
