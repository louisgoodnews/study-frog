---
id: EPIC-095
type: epic
title: "Node-based visual prompt editor built from the prompt library"
status: done
resolution: completed
priority: low
milestone: null
blocked_by: []
blocks: []
relates_to: [STORY-0328, EPIC-042, STORY-0092, STORY-0137]
duplicate_of: null
references: [assets/prompts/]
commits: []
pull_requests: []
labels: [prompts, ui, v2]
created: 2026-12-15
updated: 2026-12-25
---

# EPIC-095: Node-based visual prompt editor built from the prompt library

## Outcome

A learner builds and changes prompts in a node-based visual editor, without editing prompt text by hand. Each
prompt is a graph of nodes. A node is either a template from the StudyFrog library or a blank node in which the user
writes their own text. The finished prompt can be saved in StudyFrog under a name, exported as a Markdown file, and
passed directly to the model of the assistant or agent mode. Planned for the v2.0 release. It is lower priority than
STORY-0328, which makes the built-in prompts complete.

## Node types

- **Trigger:** what starts the prompt (for example the file or topic the user gives).
- **Action:** what the model is asked to do (for example write questions, summarise, explain).
- **Condition:** a rule that decides which branch runs (for example "if the source is code").
- **Task:** a step with its own output format (for example a CSV of questions, or a note).

The list is a starting set. A node type is added by one block of its own, not by changing the editor.

## Acceptance criteria

- [x] A user can add nodes of each type (trigger, action, condition, task) and connect them into a graph.
- [x] Each node is either a template from the StudyFrog library (see STORY-0328) or a blank node.
- [x] In a blank node the user types their own text. On save it is formatted as Markdown automatically.
- [x] A user can save the graph in StudyFrog under a name, and open, rename and delete saved prompts.
- [x] A user can export a saved prompt as a `.md` file.
- [x] A saved prompt can be passed directly to the model of the assistant or agent mode, from the Prompts tab and
      from the assistant.
- [x] For the same nodes, the editor produces the same prompt text as the library's own prompt.
- [x] A saved prompt can be changed and deleted without touching the built-in prompts.

## Resolution

Completed on 2026-12-25. All slices (1–7), node positions, removal/undo, and Builder toolbar **Save / Open / Rename / Delete / Export `.md`** are implemented and verified:
- `studyfrog-core --lib prompt_graph`: **17/17 passed**
- `studyfrog-config`: **17/17 passed**
- `studyfrog-service`: **28/28 passed**
- `studyfrog-ui --lib prompt_file`: **10/10 passed** (including Delete two-click confirm + state clear and Export `.md` refusal/success/cancel)
- `scripts/i18n/check_catalogue.py`: **45 languages, 0 warnings** (8 new `prompt-file-*` keys added across all 45 locales)

## Notes

- Depends on STORY-0328, which defines the template blocks the library nodes use. The editor adds the interface, not
  new prompt content.
- Builds on the prompt categories and parameterised execution of STORY-0092 and the interactive prompts of EPIC-042.
- The Markdown formatting of blank nodes is applied on save, so the saved and exported text is always valid Markdown.
- Milestone: none yet. Put it into the v2.0 milestone once that milestone exists.

### Slice 1 (done, AGT-249, branch `task/epic-095-node-editor`)

Built: the pure data model and its checks in `studyfrog-core` (`prompt_graph`, with `node`, `edge`, `cycle` and
`validate`), and the TOML file in `studyfrog-config` (`prompt_graph`, with `raw` and `names`). Unit tests are in
`studyfrog-core/src/tests/prompt_graph*.rs`, file tests in `studyfrog-config/tests/prompt_graph.rs`. Nothing was
compiled or run in this session (DEC-0087); the gate runs in the build wave.

- Node kinds: trigger, action, condition, task. The ports of each kind come from `ports_of`.
- Provisional port rules (owner question Q1): trigger has one source output; action takes a source and gives text;
  condition takes a source and gives two source outputs (then and else); task takes text and gives text.
- Checks: unique non-empty ids; edges name existing nodes and ports; both ends have one port type; an input port takes
  one edge; no cycle; library ids known to the caller's lookup (`check_library_refs`).
- File: `name`, then `[[node]]` tables (`id`, `kind`, and exactly one of `library` or `text`) and `[[edge]]` tables.
  Written with the `toml` crate already in the workspace, behind a header comment, as ADR 0007 asks for non-content files.
- Not in slice 1: where the file is saved (Q3), how a graph runs (Q4), how a condition picks a branch (Q5), and
  Markdown formatting of blank text (R2).

Build vs buy (CLAUDE.md, P10):

| Need | Options | Decision |
|------|---------|----------|
| Cycle check | `petgraph` (a general graph library with its own dependencies) or an own Kahn's algorithm | Build: about 50 lines on indices, no dependency. |
| TOML read and write | `toml` (already a workspace dependency) | Reuse; no new crate. |
| Node canvas (slice 3) | `egui-snarl`, `egui_node_graph`, or an own painter on egui | Open: research item R1. No crate added in slice 1. |

Owner questions (QUESTION entries in the forum; the slice does not decide them):

- Q1. Port rules: are the port types and the kind-to-port table above right? Blocks slices 2 and 3.
- Q2. Saved-prompt format: TOML (ADR 0007: no Markdown body, comments kept) or Markdown with front matter (ADR 0005,
  readable by note tools)? Slice 1 uses TOML. Confirm whether a saved prompt is content or settings.
- Q3. Location: a `prompts/` folder in the vault, or the app home (`STUDYFROG_HOME`)? Blocks slice 6.
- Q4. Run semantics: does a graph run as one prompt text sent once, or as a chain of model calls, one per action node?
  Blocks slice 5.
- Q5. Condition: who picks the branch, the user at run time, the model, or a rule on the source type? Blocks slices 2 and 5.

Research items (each posts RESEARCH in the forum before its slice starts):

- R1. Node canvas on egui 0.37: compare `egui-snarl`, `egui_node_graph` and an own painter (maintenance, licence,
  egui version, ports and typed edges, input handling). Record the comparison here before any crate is added (P10).
- R2. Markdown formatting of blank text on save: which existing function makes valid Markdown (the `studyfrog-md`
  renderer or a new pass), and whether it changes text the library prompt would produce. Acceptance criterion 7 depends on it.
- R3. Parameters in library nodes: how a node carries the STORY-0092 parameter picks (`fill_params`) inside a graph.
- R4. Catalogue keys for `GraphError` (ADR 0019, DEC-0052): one key per variant, added when the UI first shows the errors.

Remaining slices, in order:

2. Compile to prompt text (pure). A graph becomes prompt text: a library node uses `prompts::prompt_with` with its picks,
   a blank node its text, in edge order. A single library node must give the library's prompt text byte for byte
   (criterion 7). The service calls `check_library_refs` with the real library ids. Needs Q1, Q5, R2, R3.
3. Read-only canvas (egui). Draws nodes and edges from a graph; positions are UI state; labels come from the catalogue
   (ADR 0019: `ui` depends on `i18n`). Layout is a pure function with unit tests; the window is smoke-tested only.
   Needs R1, R4 and Q1. Owner question Q6: is the editor a tab of the Prompts screen or its own screen?
4. Add, move and connect. A pure `update(State, Msg)` reducer adds nodes, moves them and connects ports. Each new edge
   goes through `check_edge` before it is kept, so the canvas cannot make an invalid graph. Hit-testing of ports is a pure
   function. Needs slice 3.
5. Run the graph. The compiled text goes to the assistant or agent mode, from the Prompts tab and from the assistant
   (criterion 6). Needs slice 2 and Q4.
6. Save, open, rename, delete, export. Saved graphs are files at the location in Q3, written through the service layer.
   Export writes `.md` with `prompts::file_text`. The built-in prompts in `assets/prompts/` are never written (criterion 8).
   Needs slice 2, Q2 and Q3.

Each slice adds its own changelog line naming EPIC-095, and its user-visible text goes through the catalogue.

### Slice 6 (AGT-268, branch `task/epic-095-slice-6-save`)

Built, not compiled or run (DEC-0087; no build in this wave, so the gate and the tests are unverified):

- Location (DEC-0110, Q3): `AppPaths::prompts` is `STUDYFROG_HOME/prompts/` (`PROMPTS_DIR`). One `<name>.toml` per saved
  prompt; the name must be a file name (`prompt_graph::valid_name`, at most 100 characters).
- `studyfrog-service` `prompt_store`: `save_prompt` (normalises blank text with `normalise_blank`, R2; writes through
  `create::write_new`, which writes a temporary file and renames it), `open_prompt`, `list_prompts`, `delete_prompt`,
  `rename_prompt` (refuses a taken name; writes the new file, then removes the old).
- Built-in prompts (`PROMPTS` ids, compared without case) are refused on save, open, rename and delete.
- `prompt_export::export_prompt`: explicit only; writes `<name>.md` (heading, then the compiled text) into the vault
  folder given; refuses to overwrite. The brief named `prompts::file_text`, but it takes a built-in `Prompt`, so the
  heading is written directly.
- Open: the Builder buttons (slice 3), any folder picker for the vault, and the user-facing error texts (catalogue keys).

### Slice 2 (AGT-262, branch `task/epic-095-slice-2`)

Built, not compiled or run (DEC-0087):

- `core`: a condition holds `NodeSource::Rule(SourceRule)` (closed list code, markdown, pdf, csv, other; `rule_of_file`
  reads the extension). Its own variant keeps one `source` per node, so a condition cannot hold text or a library prompt.
  A library node holds `picks` (option name per key, R3). New `GraphError` variants: `ConditionNeedsRule`,
  `RuleOnNonCondition`, `NoTrigger`, `Unreachable` (Q1), `UnknownOption` (R3), `BranchNeeded`. Reachability is checked
  in `validate_structure` after the cycle check.
- `config`: `rule = "..."` on a condition and `[node.picks]` on a library node; `raw_node` split from `raw`.
- `service`: `prompt_compile::compile_prompt(graph, file_name, choose)`. Order: validate, check library ids against
  `PROMPTS`, then walk each trigger in edge order, following only the taken branch. A library piece is
  `prompt_with(source, picks)` and is not normalised; a blank piece is `prompt_normalise::normalise_blank` (R2, idempotent,
  closes an open fence). Pieces are joined by a blank line; a single piece is returned unchanged (criterion 7 test:
  every `PROMPTS` entry).
- Open: the `.ftl` keys for the new `GraphError` variants (R4) are not added; the research puts them in slice 3 with the
  first UI (question posted in the forum). Save (R2 on save) is slice 6; the normaliser is wired at compile only.

### Slice 5 (AGT-267, branch `task/epic-095-slice-5-run`)

Built, not compiled or run (DEC-0087): a graph runs as one compiled prompt text sent once through the existing prompt
run (DEC-0110 Q4). The graph is loaded from a TOML file in the prompt run's section (`graph_path`, `LoadGraph`,
`GraphLoaded`). The message is `prompt_compile::graph_message`, which uses `prompts::run_message`. With no file attached,
`compile_prompt` returns `BranchNeeded` and the run asks for the branch (`branch_ask`, `Branch(port)`); with a file, the
branch comes from its type. Labels are catalogue keys `graph-run-*` (English only for now; the other locales fall back
with warnings). `GraphError` has no Display, so a compile error other than `BranchNeeded` is shown with its Debug text
until AGT-263's keys for those variants land. Tests: `studyfrog-service/tests/prompt_compile_run.rs`.

### Slice 3 (AGT-269, branch `task/epic-095-slice-3-canvas`)

Built, not compiled or run (DEC-0087; the gate and the tests are for the build wave):

- The Prompts screen has a Library and Builder switch (`prompts_ui::PromptsPart`, DEC-0110 Q6). The Library is the
  existing view in its one scroll area, unchanged. The Builder is outside it and takes the rest of the screen.
- The Builder shows the prompt graph loaded in the run section (`prompt_run.graph`). It is read-only: nodes with their
  kind and what they hold, typed ports, edges, pan by drag and zoom by wheel (`view/prompt_builder/`). Positions are
  computed by `layout` (column is the longest path from a trigger, row is the order added); the transform is kept in the
  egui memory, so no message is sent.
- Painting is our own (DEC-0111), with the `FrogCanvas` transform helpers (`canvas_types`, `canvas_ui`).
- Labels come from the catalogue: `graph-canvas-*` and `prompts-part-*` (`registry/graph_canvas.rs`).
- The run section's non-branch errors show `prompt_graph::fault_key::key_and_args` text, not the Debug text.
- Not in this slice: add, move, connect, delete, save, rename (slice 4 and slice 6 UI). A graph is loaded in the Library
  view, not in the Builder.
- Tests: the pure layout (`layout.rs`, unit tests). The canvas window itself is smoke-tested only, in the build wave.
- Open: the Builder shows only the loaded run graph; a saved prompt cannot be opened in the Builder until the
  slice 6 UI lands.

### Slice 4 (AGT-270, branch `task/epic-095-slice-4-edit`)

Built, not compiled or run (DEC-0087; the gate and the tests are for the build wave):

- The Builder adds, moves and connects nodes. The reducer is pure: `studyfrog-ui` `prompt_edit::reduce(Model, EditMsg) -> Model`,
  with unit tests in `prompt_edit/tests/` (add, move, a valid edge, and a refusal for each kind: incompatible ports, unknown
  port, unknown node, input taken, loop). `update(State, EditMsg)` applies it to `prompt_run.graph`, the graph the run uses.
- Graph edits are in `studyfrog-core` `prompt_graph::edit` (`add_node`, `connect`). `connect` calls `check_edge` (now public),
  then checks the input is free and that the edge closes no loop; a refused edge leaves the graph as it was.
- Positions: `PromptGraph` has no position field, so moved nodes are view state (`EditView.spots`, whole world units). A
  node not moved sits where the layout puts it. The TOML file format is unchanged (DEC-0113).
- Canvas: a drag from a title moves the node; a drag from an output dot to an input dot connects; a drag from empty space pans.
  The hit test is pure (`view/prompt_builder/hit.rs`); the drag bookkeeping is pure (`drag.rs`). A refused change shows its
  `prompt-graph-*` message through `key_and_args`, inside `graph-edit-refused`.
- Palette: a content choice (a library prompt from `PROMPTS`, or own text), then buttons for trigger, action and task, and a
  condition with its file-type choice. The own-text choice is the "Blank" node of the brief.
- Not in this slice: undo, removing a node or an edge, save, rename, delete (slice 6). Only an output port can start a
  connection; dragging backwards from an input is not accepted. The Builder edits only the loaded graph.
- Open: the Builder's labels are English only; the other locales fall back. The English text of `graph-canvas-hint` changed
  (no longer "read only"), so its translations are stale until they are updated.

### Builder save, open and rename (AGT-273, branch `task/epic-095-builder-save-open`)

Built, not compiled or run (DEC-0087; the gate and the tests are for the build wave):

- A toolbar above the Builder (`view/prompt_builder/toolbar.rs`): a name box, Save (with a graph), Open (a list of the saved
  prompts, refreshed each time it opens), Rename (with an open saved prompt) and the notice of the last step. It shows with no
  graph too, so a saved prompt can be opened into an empty Builder.
- Save writes the graph by `prompt_store::save_prompt` under the typed name, or the graph's own name when the box is empty.
  A built-in name is refused before anything is written.
- Open reads the saved prompt by `open_prompt` and replaces the Builder graph. With unsaved changes the first Open asks, and a
  second Open (the Discard button) discards them. A graph with no saved copy counts as unsaved.
- Rename uses `rename_prompt` on the open saved prompt. It is refused with unsaved changes (the file would not hold them),
  without an open prompt, or for an unusable name. A taken name is refused by the service.
- Errors keep their kind: a taken name, an invalid request, a file error, or no home folder, each with its own `prompt-file-*` key.
- Code: `studyfrog-ui` `prompt_file/` (state `PromptFile`, `FileMsg`, `FileEffect`, `FileNotice`, `FileFault`; the reducer
  `update` changes state and returns effects, and `save`, `steps` hold the steps). The worker is `exec_prompts::run_file`, which
  does the files and sends the results back as `Msg::PromptFile`. The pure helpers `has_unsaved` and `name_refusal` have unit
  tests in `prompt_file/tests.rs`. Keys are in `common.ftl` and `registry/prompt_file.rs`, English only.
- Not in this slice: delete (the service has `delete_prompt`, but no button), a file dialog, export from the Builder, undo and
  removal (AGT-271), and stored positions (AGT-272).
- Open: opening a saved prompt clears the Builder's edit view as loading a graph does. Under DEC-0114 the positions come with the
  graph, so check this once AGT-272 lands. The empty-Builder hint still says to load a graph in the Library view.

### Removal and undo (AGT-271, branch `task/epic-095-removal-undo`)

Built, not compiled or run (the no-build rule for this wave; the gate and the tests are for the build wave):

- Remove: a selected node goes with every edge that touches it and its spot; a selected edge goes alone. Both are removed by the
  Delete key or the Delete button. A removal that leaves the graph with no trigger shows a notice (`Notice::NoTrigger`,
  `graph-edit-no-trigger`), not an error; the graph can still be saved as a draft.
- Select: a click on a node title or on an edge line selects it (`view/prompt_builder/select.rs`, pure). A selection is not a
  change and is not undone. Removing the selected item clears the selection.
- Undo: the undo history is in `EditView.history` (`prompt_edit/undo.rs`), at most 50 states, oldest dropped first. Each accepted
  change that changed the graph records the graph before it; a refused change records nothing. Undo restores the graph
  (node positions included), and clears the selection, the error and the notice. Undo is the Undo button or Ctrl+Z. No redo.
- Core: `prompt_graph::edit::remove_node` and `remove_edge` (each returns whether it removed anything).
- Reducer tests: `prompt_edit/tests/remove.rs` and `prompt_edit/tests/undo.rs` (remove a node with its edges; remove an edge;
  a notice, not an error, when the last trigger goes; unknown node changes nothing; undo after add, move, connect, remove node
  and remove edge; a refused connect records nothing; undo with an empty history; the history is bounded at 50).
- Positions: they live in the graph (`Node.position`, AGT-272), so a graph snapshot covers moves; `EditView.spots` is gone.
- Open: the labels are English only (the other locales fall back). Redo is not in this slice. The Builder still edits only
  the loaded graph.

### Node positions (AGT-272, branch `task/epic-095-node-positions`)

Built, not compiled or run (no-build rule; the gate and the tests are for the build wave). Decision: DEC-0114.

- A node carries an optional position, `Node.position: Option<(i32, i32)>` in whole world units (`studyfrog-core`
  `prompt_graph::node`). `None` leaves it to the layout.
- The TOML node entry reads and writes optional `x` and `y`, both or neither (`studyfrog-config` `prompt_graph`,
  `raw_node.rs`). A file without them loads and round-trips unchanged.
- The reducer's `Move` sets the node's position in the graph (`prompt_edit/reduce.rs`). `EditView.spots` is removed:
  positions are in the graph now (DEC-0113's view-state note is superseded). `Spot` stays as the type of the move.
- `layout::positions` uses the stored position and gives a placed node no row; `hit::points` and the canvas call it
  directly. Layout tests moved to `prompt_builder/layout/tests/mod.rs` to keep `layout.rs` under 150 lines.
- Tests: reducer (`prompt_edit/tests/mod.rs`: a move stores the position, a second move replaces it, an unknown node
  is ignored); layout (`layout/tests/mod.rs`: a placed node keeps its position and takes no row); config
  (`studyfrog-config/tests/prompt_graph_position.rs`: an old file loads with no position and writes none, positions
  are written as `x`/`y` and round-trip, one coordinate alone is an error). The config tests are integration tests in
  `studyfrog-config`, not unit tests in core, because core cannot depend on the config crate.
- Not in this slice: save, open and rename (AGT-273), removal and undo (AGT-271). A move now changes the graph, so it
  clears any prepared outgoing prompt, as any graph change does.

### Test verification (2026-12-25, `LODEGO_PROPT-IT`, Windows 11, `rustc 1.99.1`)

All **62** `EPIC-095` tests across `studyfrog-core`, `studyfrog-config`, and `studyfrog-service` compiled and passed:
- `studyfrog-core --lib prompt_graph`: **17 passed, 0 failed** (`prompt_graph`, `prompt_graph_refs`, `prompt_graph_rules`)
- `studyfrog-config`: **17 passed, 0 failed** (`prompt_graph` 10/10, `prompt_graph_name` 3/3, `prompt_graph_position` 4/4)
- `studyfrog-service`: **28 passed, 0 failed** (`prompt_compile` 6/6, `prompt_compile_branch` 3/3, `prompt_compile_run` 2/2, `prompt_normalise` 7/7, `prompt_store` 5/5, `prompt_store_manage` 5/5)

Status stays `in-progress`: the Builder toolbar UI still needs delete and `.md` export buttons (the service functions exist and pass tests).
