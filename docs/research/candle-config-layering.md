# Research: candle depends on config for the handwriting recogniser

- Item: STORY-0267 (held branch `task/story-0267-handwriting`, commit 178e4b25)
- Agent: AGT-225, research worktree `research-candle-config-layering`
- Method: reading the branch (`git show`, `git grep`), the manifests, `scripts/check-deps.sh`, ADRs 0001, 0004, 0007, 0018, DEC-0092 on the branch, and `docs/rules/`. No build, no test, no `cargo`, no `scripts/check.sh` (DEC-0087).
- Status: research only. The owner decides; the branch is not changed here.

## Question

The branch makes `studyfrog-candle` depend on `studyfrog-config`. `scripts/check-deps.sh` allows `candle = slm` only. The branch's agent widened the allow-list to `slm config`, which the coordinator reverted. Which rule should hold: approve the edge, move the types, or pass plain values?

## What candle needs from config

All of these come from `studyfrog_config::pdf_recognise` on the branch. Nothing else from config is imported by `studyfrog-candle`. The MiniLM code (`minilm.rs`, `lib.rs`) imports only `studyfrog_slm`.

| Symbol (config, branch) | Used by candle in | Why it is needed |
|---|---|---|
| `Recogniser` (trait) | `trocr.rs` (`impl Recogniser for Trocr`) | The candle runner implements the boundary |
| `InputLine` | `trocr.rs` (argument of `recognise_line`), `trocr/raster.rs` (reads `strokes`, and `points` with `x`, `y`) | The trait's argument type |
| `InputStroke`, `InputPoint` | Only through `InputLine` in `raster.rs` | Fields are read; the names are not written in candle |
| `RecogniseError` | `trocr.rs`, `trocr/gate.rs`, `trocr/load.rs`, and the test `tests/trocr_gate.rs` | The trait's return type and the gate's refusals |
| `ModelSpec` | `trocr.rs` (`trocr_open` argument), `trocr/gate.rs`, the test | Folder and approved SHA-256; only candle and its test use it |
| `TROCR_FILES`, `WEIGHTS_FILE` | `trocr/gate.rs`, `trocr/load.rs` | The TrOCR file layout, which only candle reads |

Not needed by candle, and used only by service: `RecogniserInput`, `collect_page`, `collect_selection`, `group_lines`, `LINE_GAP_FACTOR`, and `pdf_ink::Stroke` (config's own ink type, read by the collection code). `studyfrog-ui` and `studyfrog-app` do not import `pdf_recognise` on the branch.

So the candle edge carries only the boundary (trait, its argument, its error, the model spec and the layout constants), not the collection code.

## Layering facts that decide the question

From `scripts/check-deps.sh` on main:

- `candle = slm`; `slm = core`; `config = core`; `service` may use `config` and `slm`; `ui` may use `config` and `slm`; `app = ui slm candle speech ext agent net logging`. `app` cannot name `config` or `service` directly.
- So any type that `app` must hand from candle to the UI has to live in a crate that `app` and `candle` both see. On main that is `slm` (or `core`, which `candle` may not use without an allow-list change).
- The precedent already on main is exactly that shape. `SlmRuntime` and `SlmError` live in `studyfrog-slm` (`runtime.rs`). `studyfrog-candle` implements the runtime (`minilm.rs`, `minilm_loader` in `lib.rs`). `app` wires it through `studyfrog_slm::models::open_runtime(Some(models), Some(studyfrog_candle::minilm_loader))`, as the branch's `tests/minilm/wiring.rs` shows.
- ADR 0007: `config` is for parsing and rendering settings files (`studyfrog.toml`, `_stack.toml`, app settings). The `pdf_recognise` module is not settings.
- ADR 0004: `candle` is the semantic runtime; only the application binary links it; the tensor library stays out of every other crate.
- ADR 0018: "Recognition is a function that takes the strokes of one page or selection and returns text. A candle-hosted model is the first candidate." The ADR does not place the trait.
- `docs/rules/principles.md` section 5: "Config is data. Load it at the edge and pass it down."
- `docs/rules/documentation.md`: a decision that changes structure or dependencies needs an ADR.

## Options

### A. ADR approves `candle -> config`; allow-list changed

What it touches:
- `scripts/check-deps.sh`: `[candle]="slm config"`.
- A new ADR (the next free number after 0020 on main), plus a note in `docs/architecture/README.md` (candle row: `slm, config`).
- DEC-0092's Layering section (currently says the edge is "the one allowed edge added").
- No code change beyond the branch.

Layering consistency:
- Adds the only runtime-to-settings edge in the workspace. No other crate that does runtime work depends on `config`.
- Puts the recogniser trait in a crate whose ADR 0007 role is settings. Either ADR 0007 is amended, or the trait sits in a crate it does not describe.
- Violates the spirit of principle 5 (config is data, loaded at the edge and passed down). Candle would import a settings crate to get a model boundary.
- Candle's link gains `toml` and the config parser. Small, but not zero.

Risk:
- Build risk is low: no cycle (config does not depend on candle), and the check passes.
- Precedent risk is the main one. Once `candle` may read `config`, the next runtime change will ask for more config types. This is the widening the contract (section 10) names as a workaround when it is done without an owner-approved ADR. With an ADR it is a legitimate change through the process in `docs/rules/README.md`, but it needs the owner's acceptance first.

### B. Move the boundary into `studyfrog-slm`; move the collection into `studyfrog-service`

What it touches (no check-deps change, no new edge):
- `studyfrog-slm`: a new `recogniser` module with `InputPoint`, `InputStroke`, `InputLine` (pure data, no config type), `RecogniseError` (with `Display` and `Error`), and the `Recogniser` trait. Std only; no new external crate. Roughly 60 to 80 lines, so one file under the 150-line limit.
- `studyfrog-candle`: `ModelSpec`, `TROCR_FILES`, `WEIGHTS_FILE` move into the `trocr` module (a new `trocr/model.rs`), because only candle uses them. Imports change to `studyfrog_slm::recogniser`. `studyfrog-config` dependency removed from `Cargo.toml`.
- `studyfrog-service`: `pdf_recognise.rs` becomes a directory module. `pdf_recognise/input.rs` (collect_page, collect_selection, build, to_stroke, `RecogniserInput`; 76 lines on the branch) and `pdf_recognise/lines.rs` (group_lines, `LINE_GAP_FACTOR` and helpers; 80 lines on the branch) move here, converting config's `Stroke` into slm's `InputStroke`. Service already depends on `config` and `slm`, so no manifest change.
- `studyfrog-config`: the `pdf_recognise` module is removed from `lib.rs` and deleted. `tests/pdf_recognise.rs` moves to service's tests. `pdf_ink` stays in config, since ADR 0018 puts the ink file there.
- `docs/architecture/README.md`: slm row gains "the recogniser boundary"; config row is unchanged.

Layering consistency:
- Uses only edges that already exist: `candle -> slm`, `service -> config, slm`, `app -> slm, candle, ui`. `check-deps.sh` is unchanged.
- Same shape as the MiniLM boundary on main (trait in slm, candle implements, app wires through the slm function). It matches ADR 0004 (the tensor library stays in candle) and ADR 0007 (config goes back to settings only).
- Principle 5 holds: config stays data; the runtime boundary is not loaded from config.

Risk:
- `studyfrog-slm`'s scope grows. Its crate doc ("Comparison trait and local runtime") needs a line. A reviewer may argue that the ink geometry is not a language model. Mitigation: the slm types are only the trait's arguments and error, and the collection stays in service.
- `slm` is already linked by `service`, `ui` and `app`, so no new link cost.
- Code churn without logic change: about 300 lines move, the tests move, and the `docs/src` pages must move with them (`scripts/source/check_source.py` enforces them). `Cargo.lock` changes by one edge.
- The branch's DEC-0092 and ADR 0018 wording refer to `studyfrog-config`; both need a correction (see the change list).

### C. Pass plain values; candle depends on no studyfrog crate

What it touches:
- `trocr_open(dir: &Path, approved_sha256: Option<&str>)`; the recogniser takes a plain pixel plane (`&[f32]`) and returns `String`. Candle declares its own error enum.
- Rasterising (`raster.rs`) and the collection move to service, since only service reads strokes.
- The trait `Recogniser` and `RecogniseError` are removed from the cross-crate surface, and the UI passes a loader or closure through `ui` and `service`. `app` must wire the closure, because `app` cannot name service types.
- `RecogniseError` is duplicated in candle and in service (mapped at the boundary).

Layering consistency:
- No check-deps change and no new edge, as in B.
- Diverges from the precedent on main (typed trait in slm, loader function from candle). The boundary becomes untyped data plus a closure.
- The image size (384 pixels, TrOCR's input size) becomes a model constant that service must know, or a parameter that every caller passes.

Risk:
- Largest churn: the trait that DEC-0091 (branch DEC-0092, decision 1) defines is removed; ADR 0018's "recogniser boundary" is re-expressed as a closure type.
- Two error enums that mean the same thing.
- Harder to add a second recogniser later: each new one needs its own closure shape. This is what P5 (traits where a contract has several implementations) is for.

## Decision

**Option B.** Move the recogniser boundary (`InputPoint`, `InputStroke`, `InputLine`, `RecogniseError`, `Recogniser`) into `studyfrog-slm`, move the TrOCR layout (`ModelSpec`, `TROCR_FILES`, `WEIGHTS_FILE`) into `studyfrog-candle`, and move the stroke collection and line grouping into `studyfrog-service`. Restore the allow-list to `candle = slm` and leave `check-deps.sh` unchanged.

Reasons:
1. It adds no edge. `candle` keeps `slm`, `config` keeps `core` and stays settings-only (ADR 0007), and the check passes as written. Option A adds a runtime-to-settings edge and needs an owner-accepted ADR and a rule change to get there.
2. It repeats the boundary already on main: a trait in `slm`, implemented by candle, wired by `app` through a function. `app`, `ui` and `service` need no new edge, which option C would need.
3. It is the least risky path: types move with no logic change and the tests move with them. Option A keeps a conceptual misfit that the next runtime will reuse. Option C discards the typed trait that DEC-0091 chose and adds a duplicate error enum.

## Change list for the branch (`task/story-0267-handwriting`, 178e4b25)

The branch is not changed by this research. The following is what the branch's agent must do, on a follow-up commit (the held commit is not amended).

1. `crates/studyfrog-candle/Cargo.toml`: remove `studyfrog-config.workspace = true`. Keep `serde` and `sha2` (external crates).
2. `crates/studyfrog-slm/src/recogniser.rs` (new): `InputPoint`, `InputStroke`, `InputLine`, `RecogniseError` with `Display` and `Error` impls, `Recogniser` trait. Add `pub mod recogniser;` in `lib.rs` and a line to its crate doc. Each top-level item gets `///` and a page under `docs/src/studyfrog_slm/recogniser/`.
3. `crates/studyfrog-candle`: `trocr.rs`, `trocr/gate.rs`, `trocr/load.rs`, `trocr/raster.rs` import the boundary from `studyfrog_slm::recogniser`. New `trocr/model.rs` holds `ModelSpec`, `TROCR_FILES`, `WEIGHTS_FILE`. `tests/trocr_gate.rs` imports `ModelSpec` from `studyfrog_candle::trocr` and `RecogniseError` from `studyfrog_slm::recogniser`.
4. `crates/studyfrog-service/src/pdf_recognise.rs`: keep `convert_input`, `convert_page`, `convert_selection`. Move `collect_page`, `collect_selection`, `build`, `to_stroke`, `RecogniserInput` into `pdf_recognise/input.rs`, and `group_lines`, `LINE_GAP_FACTOR` and helpers into `pdf_recognise/lines.rs`. Convert config's `Stroke` to slm's `InputStroke` in `input.rs`.
5. `crates/studyfrog-config`: remove `pub mod pdf_recognise` and delete `src/pdf_recognise.rs` and `src/pdf_recognise/`. Move `tests/pdf_recognise.rs` to `crates/studyfrog-service/tests/` and update its imports (`InkPoint`, `Stroke` stay from config; the boundary comes from slm).
6. `docs/src/`: move the pages for every moved item (`studyfrog_config/pdf_recognise/**` to `studyfrog_slm/recogniser/**` for the boundary and `studyfrog_service/pdf_recognise/**` for collection and grouping; the candle `trocr/gate`, `trocr/load`, `trocr/raster` and `trocr_open` pages keep their paths). Run `python3 scripts/source/check_source.py`.
7. `docs/architecture/README.md`: slm row gains "the recogniser boundary". Candle row stays `slm`.
8. New ADR (next free number after 0020 on main; `docs/adr/0021-...` at this writing, the coordinator confirms): "The recogniser boundary lives in slm". Status Proposed, with Context, Decision and Consequences as `docs/rules/documentation.md` requires. Link it from DEC-0092.
9. `docs/decisions/DEC-0092-...md` (proposed, so the owner can still amend it): rewrite the Layering section to the outcome of option B. Change "`Recogniser` (in `studyfrog-config`...)" to `studyfrog-slm`. Add ADR 0021 to "Related" and to the link list. Do not edit ADR 0018 (still Proposed); the link from DEC-0092 is enough unless the owner asks for it.
10. Fix the decision number in the branch's commit subject body: the commit says "Decided in DEC-0091", but the file is DEC-0092, and DEC-0091 on main is a different decision (hint familiarity loss). The follow-up commit corrects the reference.
11. `scripts/check-deps.sh`: do not change. The branch's `[candle]="slm config"` edit is reverted for good; the allow-list stays `[candle]="slm"`.
12. `Cargo.lock`: the branch's lock edge for `studyfrog-candle -> studyfrog-config` is removed by the next build (not run here).
13. `STORY-0267` notes and `CHANGELOG.md` line: record the layering outcome, naming STORY-0267, per `CLAUDE.md` rule 1 and 2. Board regeneration is the branch agent's step.
14. `studyfrog-ui`: no change. The UI does not use the boundary yet (the Convert wiring is open in STORY-0267).

## Verification status

- Not built and not tested (DEC-0087). The claim that `check-deps.sh` passes after B is read from the manifests: after step 1 the only studyfrog edge of `candle` is `slm`, which is allowed, and `service` already has `config` and `slm`.
- Not checked: that the moved files stay under 150 lines and the nesting limit. The branch's `input.rs` (76 lines) and `lines.rs` (80 lines) are below the limit as they are; the new slm module is estimated at 60 to 80 lines.
- Not checked: `check_source.py` on the moved `docs/src` pages (the branch's pages for the moved items have not been re-pathed).
