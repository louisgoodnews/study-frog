# Control protocol (STORY-0124)

A headless StudyFrog session that AI agents can drive: one JSON command per line on standard input,
one JSON reply per line on standard output. No window is opened.

```sh
studyfrog --control-stdio
```

## Commands (implemented)

| Command | Reply |
|---|---|
| `{"cmd":"open","path":"/abs/vault"}` | `state` after the vault is opened |
| `{"cmd":"nav","screen":"settings"}` | `state` after navigating (names in `control::SCREENS`) |
| `{"cmd":"state"}` | `state`: `screen`, `vault` (`root`, `name`), `notice` (`kind`, `text`), `pdf` |
| `{"cmd":"logs","tail":20}` | `logs`: the last entries of `logs/console.jsonl` as JSON objects |
| `{"cmd":"quit"}` | `{"ok":true}`, then the session ends |

Every reply has `"ok"`. A failed command replies `{"ok":false,"error":"..."}` and the session continues.

## Not yet implemented (EPIC-038 / STORY-0124 remain in progress)
- `studyfrog ctl <command>` and the live socket `run/control.sock` for a running window.
- Item and stack operations, rehearsal and exam steps, queries, imports and exports, screenshots.
- Live streaming of logs (`--follow`).
- Accessibility-tree snapshots.

## Design
- The headless loop uses the same `apply` (state transitions) and `execute` (effects) functions as the
  window, so a command does exactly what the same user action does.
- Effects are run until none is left, with a step limit of 10 000 so a loop of effects cannot hang the session.
