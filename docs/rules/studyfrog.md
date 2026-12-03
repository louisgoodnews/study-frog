# StudyFrog rules

Project rules that add to the general rules. They come from StudyFrog's design principles (P1 to
P10, now retired as a separate file) and apply on top of [principles.md](principles.md),
[rust.md](rust.md) and [testing.md](testing.md). Where one of these seems to conflict with a
general rule, the general rule wins (DEC-0021).

## No inherent `impl` blocks (P1)

- Code MUST NOT contain inherent `impl` blocks, including macro-generated ones. Trait impls
  (`impl X for Y`) are allowed, and their bodies delegate to a free function. *(script)*
- A reviewed exception needs the comment `// allow-impl: <reason>` directly above it. *(review)*
- This is stricter than principle 4, which allows constructors in an `impl` block; it does not
  conflict with it. `scripts/check-impls.sh` enforces it with `tools/repo-lint`.
- Traits are used where a contract has several implementations (SLM runtime, clock, store
  backend, extension points). A trait declares signatures only.

## Dependency direction (P8)

- Crates depend in one direction: `app → ui → domain crates → core`. Domain crates
  never depend on `ui`. *(script)* `scripts/check-deps.sh` enforces it; ADR 0001 has the layout.

## Safety (P9)

- `unsafe` is forbidden workspace-wide (`unsafe_code = "forbid"`). Lifting it for one crate
  needs an ADR. *(CI)*

## Build vs buy (P10)

- If we can write a better implementation than an external crate for our needs (smaller, faster,
  safer, or fitted to our data model), we write it. Crates are kept for hard, general problems:
  SQLite, the GUI, ML runtimes, CommonMark. *(review)*
- The comparison is recorded in the task's `## Notes` or in an ADR. *(review)*

## Performance (P7)

- No allocation in render loops. `smallvec`, `ahash` and `bumpalo` are used only where a
  benchmark justifies them. *(review)*
- Benchmarks, budgets and regression floors are in [docs/guides/BENCHMARKING.md](../guides/BENCHMARKING.md).
  Wall-clock budget tests are `#[ignore]` and run on an idle machine only (DEC-0002). *(review)*

## Errors

- Each crate has one `thiserror` error enum. *(review)*
- Time, randomness and I/O are passed in as parameters or trait objects at the edge. *(review)*

## Tests

- Property tests (`proptest`) are required for: SRS (monotonicity, bounds), scoring (range,
  identity, whitespace invariance), scheduling and recurrence, the Markdown round trip
  (`parse(render(x)) == x`) and board moves. Failing seeds are committed as regression files. *(review)*
- Golden tests cover the FSRS reference vectors and the front-matter fixtures in `tests/fixtures/`. *(review)*
- Integration tests use temporary directories and in-memory SQLite. No test touches a user's vault. *(review)*
- The UI is tested through `update(State, Msg)` as pure functions and headless `egui_kittest`
  runs; rendering is smoke-tested only. *(review)*

## Looking at the real window

Headless tests check structure, not looks. To see the window, run a debug build on X11 with an
application home (`STUDYFROG_HOME`) whose `config/app.toml` names a small vault, and capture the
screen while it runs:

```sh
env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11 STUDYFROG_HOME=/tmp/cfg timeout 8 \
    target/debug/studyfrog --smoke-frames 5000
convert x:root shot.png   # from another shell, after a few seconds
```

Run one window at a time: a leftover window overlaps in the capture. The bundled egui fonts have
no emoji and egui panics on a missing glyph, so icons are drawn with shapes, not characters.

## Commits

- Subjects use the Conventional Commits prefix (`feat(speech): …`, `fix(ui): …`) followed by an
  imperative summary, as [git.md](git.md) requires. *(review)*
- The footer names the planning item: `Refs: TASK-0319`. Breaking changes add `!` after the type
  and a `BREAKING CHANGE:` footer. Performance commits include before and after numbers. *(review)*

## Status

- `STATUS.md` names the active item and the open flags. Update it when the active item changes. *(review)*
