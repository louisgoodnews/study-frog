---
id: STORY-0150
type: story
title: "In-app code execution console and domain-specific language (DSL) research"
status: done
resolution: completed
priority: medium
epic: EPIC-049
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [7b723424, 1e136277, 68b61d06, 0833a880, f2890f4e]
pull_requests: []
labels: [m12, ext, console, research]
estimate: 5
created: 2026-11-10
updated: 2026-11-22
---

# STORY-0150: In-app code execution console and domain-specific language (DSL) research

## User story

Expand console capabilities and author research on DSL integration:
1. Conduct research and author `docs/research/scripting-dsl-evaluation.md` comparing:
   - Python over local socket (current ADR 0013 approach)
   - Embedded Rust-native DSL (e.g. Rhai, Rune, or custom query DSL) for instant, sandboxed execution without external dependencies
   - Security isolation, sandbox permissions, memory safety, and cross-platform ergonomics
2. Enhance the in-app code editor with live syntax highlighting, bracket matching, and interactive execution feedback.
3. Provide an interactive evaluation engine allowing code execution directly within the desktop UI.

## Acceptance criteria

- [x] The in-app scripting console provides an interactive code execution environment with instant evaluation of user scripts
- [x] Research document evaluates the feasibility, trade-offs, ergonomics, and security boundaries of embedding a lightweight scripting DSL versus standard Python
- [x] The console supports interactive command and script execution with error highlighting and contextual autocompletion

## Resolution

### Window check (2026-11-22)

Checked in the running window (virtual display, control socket and mouse): Tab accepts the highlighted name, Down moves the highlight, the completion list and its names show under the box, the error line is named, and typing right after Tab keeps the text (a fix made in this check: the text box keeps focus with `lock_focus`, so Tab no longer moves focus away). Not checked: Esc hiding the list, and the bracket tint in a window.

### Implementation (2026-11-22, audit)

Audit (2026-11-22): criterion 1 MET: ScriptStudio runs a FrogScript pipeline and streams its result and script events (/tmp/claude-0/audit/g5/0150-studio-run.png). Criterion 2 (research document) kept: docs/research/scripting-dsl-evaluation.md is present; its content was not re-read in this audit. Criterion 3 (error highlighting and autocompletion) kept, and seen again: "fro" offers "from" and Tab accepts (/tmp/claude-0/audit/g5/0150-studio-complete.png); a parse error is underlined on its line with its message (/tmp/claude-0/audit/g5/0150-studio-error.png). The Console's control-command line has no completion; completion is in ScriptStudio.

## Notes

### Context

Learners and power users want to interact directly with their flashcards, decks, and review telemetry through code without leaving the StudyFrog desktop window. While external Python scripting over Unix domain sockets is supported, users desire an integrated, zero-latency in-app scripting console. Additionally, research is required to evaluate whether a lightweight embedded Domain-Specific Language (DSL)—such as Rhai or a sandboxed study-query DSL—should be embedded directly into StudyFrog to allow scripting without requiring an external Python runtime.

### Design Notes

- Touchpoints: `crates/studyfrog-ui/src/view/console.rs`, `docs/research/`, `crates/studyfrog-service/src/scripting/`.
- Guardrails: P1 (no inherent `impl` blocks) and P2 (≤ 250 lines per `.rs` file).

### Dependencies

- EPIC-049 (Expanded scripting environment, DSL, job scheduling, and execution logging).
- STORY-0149 (Rename ScriptRunner to avoid trademark conflicts).

### Open Questions

- Whether a custom DSL should compile down to StudyFrog control protocol JSON-RPC commands or run as native in-process AST evaluations.
