# EPIC-095 decisions: Q1 to Q6 and research items R1 to R4

- **Agent:** AGT-252 (research)
- **Item:** EPIC-095 (node-based visual prompt editor)
- **Asked by:** AGT-249 in the forum (QUESTION entries Q1 to Q6), and the EPIC-095 Notes (R1 to R4)
- **Status:** proposed. The coordinator decides, records each decision in `docs/decisions/` and posts DECISION.
- **Built and run:** nothing (DEC-0087). Read-only analysis of the slice 1 code on `main`, the prompt library,
  ADRs 0005, 0007, 0019, DEC-0052, `scripts/check-deps.sh`, and two registry lookups (crates.io pages via docs.rs).

## Summary

| Item | Decision |
|------|----------|
| Q1 port rules | Keep the two port types (Source, Text) and the kind table. A condition holds a rule, not text. Only nodes reachable from a trigger take part. |
| Q2 saved-prompt format | TOML, as in slice 1. A saved prompt is structured configuration, not note content. |
| Q3 location | A `prompts/` folder in the application home (`$STUDYFROG_HOME` rules), one file per prompt. Not in the vault. |
| Q4 run semantics | One prompt text, sent once, compiled from the graph. No chain of model calls in v2.0. |
| Q5 condition | A rule on the attached file's type, from a closed list. No model judgement. If no file is given, the user picks the branch. |
| Q6 editor placement | A view inside the Prompts screen ("Library" and "Builder" switch). No new top-level screen. |
| R1 canvas | Own painter on egui 0.37, reusing the FrogCanvas primitives. No new crate. |
| R2 Markdown on save | A small idempotent normaliser in the service layer: line endings, blank runs, and a closed code fence. Not a Markdown re-render. |
| R3 library parameters | A node stores the option's name per key, not its index. Compile resolves the name. Unknown names are a check error. |
| R4 catalogue keys | One key per `GraphError` variant, with the variant's fields as arguments. Keys are added in slice 3 with the first UI. |

## Current state (facts the decisions rest on)

- `studyfrog-core::prompt_graph` (slice 1): `NodeKind` (trigger, action, condition, task); `NodeSource` is `Library(id)` or
  `Blank(text)` for every kind; `PortType` is `Source` or `Text`; `ports_of` gives the port table; `validate_structure`
  checks ids, edges, port types, one edge per input, and no cycle; `check_library_refs` takes the caller's lookup.
- `studyfrog-config::prompt_graph`: TOML with `name`, `[[node]]` (`id`, `kind`, `library` or `text`) and `[[edge]]`.
  `deny_unknown_fields`. Header comment. Depends only on `core`.
- Prompt library: `studyfrog-service::prompts`. `prompt_with(source, picks)` returns the full text with `fill_params`
  applied; `file_text` writes `# title`, summary, text. Picks are `(key, option index)` (`prompts_meta/fill.rs`).
  Parameters are `PromptParam { key, label, options: (name, text) }`, with `language` on every prompt.
- Layer rule (`scripts/check-deps.sh`): `core` depends on nothing; `config` on `core`; `md` on `core`; `service` on
  `core md config ...`; `ui` on `service` and `i18n`. So the compile step (it needs `prompts::prompt_with`) must live in
  `service`, not `core` or `config`.
- Existing UI: the Prompts screen is `Screen::Prompts` (`state/types.rs`). Its body is `prompts_screen::draw`, which
  puts the headline and `agent_prompts::prompts_tab` inside one vertical `ScrollArea`. The prompt run
  (`prompt_run/flow.rs`) sends one user message: `run_message(prompt, file name, file text)`.
- FrogCanvas (EPIC-050, done) is an egui painter with pan, zoom, culling, a quadtree, directed Bezier edges, arrowheads
  and anchor sides (`studyfrog-ui/src/view/canvas*`, `studyfrog-graph/src/canvas.rs`). Its saved form is TOML
  (`_canvas.toml` beside a stack, `parse_canvas_toml` and `serialize_canvas_toml`).
- Workspace egui is 0.37.0 (`Cargo.lock`).
- `studyfrog-md` exports `codeblock::advance_fence` (a fence state machine), and `service` may depend on `md`.

---

## Q1. Port rules

**Question.** Are the port types and the kind-to-port table of slice 1 right? Blocks slices 2 and 3.

**Options.**
- A. Keep as built: `Source` and `Text`; trigger out Source; action in Source, out Text; condition in Source, out Source
  x2; task in Text, out Text.
- B. One generic port type. Every edge allowed. The checks then cannot catch "a task fed by a trigger".
- C. Richer types (File, Topic, Csv, Text). More checks, but the editor needs a type for every use, and no
  current node needs them.

**Decision: A, with two changes.**
1. A condition does not hold text. It holds a `rule` from a closed list (Q5). Today `NodeSource` allows a
   `Library` or `Blank` source on a condition, which has no meaning under a rule. Add the rule as its own field
   (`SourceRule`), and have `check` reject a condition that has a library or text source. Slice 2 changes core and
   the config TOML (`rule = "code"`). Nothing is released yet, so the format change costs nothing.
2. Reachability is checked. Every node must be reachable from a trigger through edges, and every action and task
   input must be connected. An unreachable node is an error (`GraphError::Unreachable(id)`, new variant), not a
   silent drop. A graph with no trigger is an error.

**Reasons.**
- Option A already carries the important guarantees: a text cannot be fed into a trigger, a source cannot be fed to
  a task, and a branch leaves a condition as a source. Those are the checks a user needs.
- B removes them; C adds types that no node needs (YAGNI, P-rules on single purpose).
- Silently dropping an unconnected node would let a user think it was in the prompt. An explicit error is clearer.

## Q2. Saved-prompt format

**Question.** TOML (ADR 0007) or Markdown with front matter (ADR 0005)? Is a saved prompt content or settings?

**Options.**
- A. TOML, as slice 1 built it.
- B. Markdown with front matter. The graph would go in YAML, the body would be the compiled text.
- C. JSON. No comments, no hand editing.

**Decision: A (TOML).** A saved prompt is the user's own configuration of an AI instruction: a structure of nodes and
edges with no body text to read as a note. It is not an item of a stack (no `id`, `kind` or `title` in the sense of
ADR 0005, no spaced repetition). ADR 0007 puts that kind of data in TOML and says content stays Markdown. The
readable form is the `.md` export (criterion 5), which is Markdown without the graph.

**Reasons.**
- B would store a graph in a Markdown file that note tools would index as a note (ADR 0007's stated concern about
  invented keys in notes).
- The compiled text is generated, so the file does not need a body; a body would be a second copy that can drift.
- TOML keeps comments and is what `studyfrog-config` already reads and writes; the canvas precedent (`_canvas.toml`)
  is also TOML.

## Q3. Location

**Question.** A `prompts/` folder in the vault, or the application home? Blocks slice 6.

**Options.**
- A. A `prompts/` folder in the vault, one file per prompt.
- B. `prompts/` in the application home (`$STUDYFROG_HOME`, else `$XDG_DATA_HOME/studyfrog`), one file per prompt.
- C. One file (`prompts.toml`) in the application home, holding all prompts.

**Decision: B, one file per prompt: `<home>/prompts/<slug>.toml`, where `<slug>` is the name in lower case with
non-letters replaced by `-`, and a numeric suffix on a clash.** `studyfrog --print-paths` lists the folder like the
others.

**Reasons.**
- The outcome says the prompt is "saved in StudyFrog under a name". The application home already holds the user's
  own cross-vault data (`providers.toml`, `profiles.toml`, `secrets.toml`, `models/`); a learner's prompts belong with
  them, not with one vault.
- A vault folder would be walked by the indexer and would travel into shared vaults, where a user's private
  prompts should not go unless they export them. The `.md` export is the sharing path.
- One file per prompt keeps rename and delete simple and keeps a broken file from hiding the others (the same
  reason the stacks use one file each).
- Risk, not decided here: the application home may not be in the backup feature. Slice 6 checks that and records it
  in the item's Notes. If it is not covered, the coordinator may prefer option A for that reason alone.

## Q4. Run semantics

**Question.** Does a graph run as one prompt text sent once, or as a chain of model calls, one per action node?

**Options.**
- A. One prompt text, built from the graph in topological order, sent once through the existing prompt run.
- B. A chain of model calls. Each action's output is the input of the next task. The model gets several calls, and
  the editor shows intermediate results.
- C. A: one text, but the editor also offers to send each step separately.

**Decision: A.** The graph compiles to one text: start from the trigger; walk the taken edges in topological order
(ties in node order); each action or task contributes its text block, and a task's input text is placed before the
task's own text; blocks are joined with a blank line. The text goes through the existing `run_message` path (criterion 6).
B is not built for v2.0.

**Reasons.**
- The outcome says the finished prompt is "passed directly to the model", that is, one prompt. The library prompts are
  one text each. Criterion 7 (a graph of one library node gives the library's text byte for byte) only makes sense
  for A.
- B needs a model call per node, a provider that is configured for each step, error handling between steps, and
  cost. That is a new run engine, which the epic does not ask for.
- A is deterministic and testable without a model, and the user can see and copy the exact text before sending.

## Q5. Condition

**Question.** Who picks the branch: the user at run time, the model, or a rule on the source type? Blocks slices 2 and 5.

**Options.**
- A. The model decides from the text ("if the source is code, do ..."). Both branches are in the text.
- B. The user picks the branch at run time, from a picker in the run dialog.
- C. A rule on the attached file's type, from a closed list (code, Markdown, PDF, CSV, other), matched by extension.
- D. A free-text predicate.

**Decision: C, with B as the fallback.**
- The condition holds `rule` from the closed list in Q1. At run time the app matches the rule against the attached
  file's name (extension). The taken branch is compiled; the other branch and its nodes are left out.
- If no file is attached (a topic-only trigger), the rule cannot be evaluated, so the run dialog asks the user for the
  branch (B), labelled with the two branch names. The app never guesses.
- A and D are not built: a model judging the branch is a second decision that the user cannot see, and free text
  has no check.

**Reasons.**
- C is deterministic, testable without a model, and the user sees what ran.
- The closed list is the epic's own example ("if the source is code"), and each entry is one line of matching code.
- B covers the case that C cannot, without guessing.
- Confirmed against Q4: with one compiled text, a rule evaluated before compile is the only choice that does not
  need a model call.

## Q6. Editor placement

**Question.** A tab of the Prompts screen, or its own screen? Needed for slice 3.

**Options.**
- A. A view inside the Prompts screen, with a switch between "Library" (the list today) and "Builder".
- B. A new top-level screen, with its own rail entry.
- C. A modal dialog opened from the Prompts list.

**Decision: A.** The Prompts screen gets a two-way switch. The Builder view replaces the list body. In the Builder the
canvas must not sit inside the screen's vertical `ScrollArea` (today `prompts_screen::draw` wraps everything in one),
because the canvas handles its own drag, pan and zoom; the Builder draws outside that scroll area.

**Reasons.**
- The epic's own outcome says "from the Prompts tab", and the run (criterion 6) is on that screen.
- EPIC-047 (consolidated navigation) and EPIC-057 (decluttering) reduced the rail; a fourth entry for one feature
  goes against both.
- C would make a canvas of nodes a modal, which cannot be resized to the window and hides the library list the
  builder picks from.

---

## R1. Node canvas (egui)

**Question.** Which canvas: `egui-snarl`, `egui_node_graph` (or a fork), or an own painter on egui 0.37?

**Comparison (checked on docs.rs source for each crate).**

| Option | egui requirement | Licence | Fit with the model | Cost |
|--------|------------------|---------|--------------------|------|
| `egui-snarl` 0.13.0 | egui 0.37 (matches the workspace) | MIT OR Apache-2.0 | Owns its own graph store (`Snarl<T>`). Our `PromptGraph` and `check_edge` would have to be mirrored or wrapped. Versions 0.1 to 0.13 each changed the API. | New dependency tree; a second graph to keep in sync. |
| `egui_node_graph2` 0.7.0 | egui 0.29 | MIT | Owns its graph store too. Its egui is one major version behind, so it would pull a second egui into the build. | Not usable without a fork. |
| `egui_node_graph` (original) | older egui; archived per a fork's page | MIT | Same as above. | Not usable. |
| Own painter | egui 0.37 (workspace) | ours | Uses our pure model; every edge goes through `check_edge`. Reuses FrogCanvas: world/screen transform (`canvas_types`), quadtree culling, Bezier edges and arrowheads (`canvas_edge`). | About 300 to 400 lines across several files, written to the 150-line rule. |

**Decision: an own painter, no new crate.** Slice 3 draws nodes as rounded rectangles with typed port circles, edges
through the existing `canvas_edge` drawing, and pan and zoom through the existing `canvas_types` transform. Port
hit-testing is a pure function (slice 4).

**Reasons.**
- P10 (build vs buy): an external canvas would own the graph and duplicate the checks. The model and its checks are
  already ours and pure; keeping one graph is the safer design.
- The primitives the canvas needs already exist and are tested in this repo (FrogCanvas, EPIC-050).
- The scale is small (a prompt has a handful of nodes), so the performance features of a crate are not needed.
- If the own canvas fails its budget in slice 3 (measured, not guessed), the coordinator may revisit `egui-snarl`
  0.13 as a fallback; the comparison above is the starting point.

## R2. Markdown formatting of blank text on save

**Question.** Which function makes valid Markdown, and does it change text that a library prompt would produce?

**Options.**
- A. Re-render the text through the CommonMark parser (`pulldown-cmark`, via `studyfrog-md`) and write the output back.
- B. A small normaliser that changes only layout: line endings, trailing blank lines, runs of blank lines, and a code
  fence left open at the end. Idempotent.
- C. Nothing. Store the text as typed.

**Decision: B, in `studyfrog-service` (the layer may use `studyfrog-md`), applied on save and again at compile.**
Steps, in order:
1. Line endings become `\n`.
2. Blank lines at the start and end are removed; runs of more than one blank line outside a code block become one.
3. A fence opened and not closed is closed at the end, using `studyfrog_md::codeblock::advance_fence` to track the
   fence state line by line.
4. The text ends with one newline.

Inline syntax is not touched. Trailing spaces are kept, because two of them are a line break in Markdown.

**Reasons.**
- Any text is valid CommonMark, so "valid" can only mean "no construct swallows what follows". An unclosed fence is
  the one realistic case, and step 3 fixes exactly that.
- A re-render (A) changes the user's text (escapes, list markers, whitespace) and would make the saved text differ
  from what they typed. It is also a second Markdown pass that the library does not use.
- The normaliser is idempotent, so the saved text and the compiled text agree, and running it again changes nothing.
- It does not apply to library nodes, so criterion 7 is unaffected: library text is never normalised.

## R3. Parameters in library nodes

**Question.** How does a library node carry the STORY-0092 parameter picks inside a graph?

**Options.**
- A. Store the option index, as `fill_params` takes it (`(key, index)`).
- B. Store the option's name per key (for example `depth = "Core concepts"`), and map it to the index at compile time.
- C. Store the chosen text itself.

**Decision: B.** A library node gets an optional `picks` table in the TOML, only for keys the user changed. The default
for every other key is the first option, as now. Compile maps each name to its index; a name that the library no
longer has is `GraphError::UnknownOption { node, key, option }` (new variant, slice 2).

**Reasons.**
- An index breaks silently when the library reorders or inserts an option: every saved graph would then say a
  different thing. A name breaks visibly, with a check error.
- C would copy library text into the file, which drifts from the library and breaks criterion 7 for later
  library edits.
- Storing only explicit picks keeps the file short and matches the library's own defaults.
- The `language` key is one of these params and is handled the same way.

## R4. Catalogue keys for `GraphError`

**Question.** One key per variant, added when the UI first shows the errors (ADR 0019, DEC-0052).

**Decision.** One Fluent key per variant, named `prompt-graph-<kebab-variant>` (for example
`prompt-graph-input-taken`), with the variant's fields passed as arguments through `t_args` (`node`, `port`, `from`,
`to`). No text is joined in code. The English source text lives in the `.ftl` file; the UI formats the typed error
(DEC-0052 point 2: core returns the typed error, the UI formats it).

Variants that exist now (8): `EmptyId`, `DuplicateId`, `UnknownNode`, `UnknownPort`, `IncompatiblePorts`,
`InputTaken`, `Cycle`, `UnknownLibraryPrompt`. Variants added by this document (2): `Unreachable`, `UnknownOption`
(Q1 and R3), and the condition-rule error (Q1). Config (TOML) errors from `studyfrog-config` are a separate set of keys,
added in slice 6, because `ConfigError` is not yet typed for the UI.

**Reasons.** It follows DEC-0052 and ADR 0019 as written. Arguments as variables let translators reorder words.
Keys are added with the UI, so a key never exists without a screen that uses it.

---

## Change list for slices 2 to 6

**Slice 2: compile (pure, `service`; model changes in `core` and `config`).**
- `core`: `Condition` holds `rule: SourceRule` (closed list: code, markdown, pdf, csv, other) and no text or library
  source. `GraphError` gains `Unreachable`, `UnknownOption`, `RuleOnNonCondition` (or the check that rejects a condition
  with a source). Reachability check in `validate`.
- `core`: `PromptGraph` tests for each new check (`studyfrog-core/src/tests/`).
- `config`: `rule = "..."` on condition nodes; `picks` table on library nodes (name per key). Round-trip tests.
- `service`: new module that compiles a graph to text. Library node: `prompts::prompt_with` with picks resolved by
  name. Blank node: the normalised text (R2). Order per Q4. Branch per Q5 given the file name, or `None` if no file.
  The service calls `check_library_refs` with the real library ids.
- Test that is the criterion-7 check: a graph of one library node with no picks gives `prompt_of(source).text` byte
  for byte, for every entry in `PROMPTS`.
- `service`: the R2 normaliser, with tests that it is idempotent and that an open fence is closed.

**Slice 3: read-only Builder (egui, `ui`).**
- Q6: a two-way switch in `prompts_screen`, outside the vertical `ScrollArea` for the Builder.
- R1: canvas painter in its own module tree, reusing `canvas_types` transform and `canvas_edge` drawing. Layout as a
  pure function with unit tests; the window is smoke-tested only.
- R4: catalogue keys for the 8 existing `GraphError` variants (plus the new ones) in the `.ftl` source, through
  `t_args`. The labels of node kinds come from the catalogue too.
- Changelog line naming EPIC-095.

**Slice 4: add, move, connect (pure reducer, `ui`).**
- `update(State, Msg)` reducer: add node, move node, connect ports. Each new edge goes through `check_edge` before it
  is kept, so the canvas cannot make an invalid graph.
- Port hit-testing as a pure function with unit tests.
- A blank node's text is edited in a text field; the normaliser runs on save (R2).

**Slice 5: run (`ui`, `service`).**
- Compile (slice 2) output goes into `prompt_run` through the existing `run_message` path, so the assistant and agent
  mode receive it from the Prompts tab and from the assistant (criterion 6).
- Branch picker in the run dialog when a condition has no file to match (Q5).
- No model call per node (Q4).

**Slice 6: save, open, rename, delete, export (`service`, `ui`).**
- Files under `<home>/prompts/<slug>.toml` (Q3), written only by the service on an explicit save. Built-in prompts in
  `assets/prompts/` are never written (criterion 8).
- Export: `.md` from `prompts::file_text`-shaped output of the compiled text, with the graph name as the title and a
  summary line. Written only on an explicit export.
- Rename changes the `name` and renames the file; delete removes only the saved file.
- Check that the backup feature covers the application home; record the answer in the item's Notes.
- Catalogue keys for the config errors (`ConfigError`), which are not typed yet.
- Changelog line naming EPIC-095.

## Owner-visible follow-ups

- Q3 backup coverage (slice 6). If not covered, the coordinator may move saved prompts to the vault (option A).
- R1 fallback (slice 3). If the own canvas misses its budget, `egui-snarl` 0.13 is the candidate; it would need its
  own decision record and an ADR, because it changes the dependency graph.
- Q5 closed rule list. Extending it later is one line per rule; the coordinator decides whether to add any before v2.0.
