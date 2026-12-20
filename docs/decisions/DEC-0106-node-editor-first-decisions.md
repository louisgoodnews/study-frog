# DEC-0106: The node editor's first decisions (EPIC-095 Q1 to Q6 and R1 to R4)

- **Status:** accepted
- **Date:** 2026-12-20
- **Decided by:** the research agent AGT-252 (docs/research/epic-095-decisions.md), at the owner's request that research agents decide.
- **Items affected:** EPIC-095 (node-based prompt editor), slices 2 to 6.
- **ADR:** none.

## Decisions

- **Q1 port rules:** keep the two port types (Source, Text) and the kind table. A condition holds a closed-list rule, not free text. A node not reachable from a trigger is an error.
- **Q2 saved-prompt format:** TOML, as built in slice 1. A saved prompt is configuration, not note content.
- **Q3 location:** a `prompts/` folder in the application home, one file per prompt, not in the vault. Backup coverage of the home is checked in slice 6.
- **Q4 run semantics:** one compiled prompt text, sent once through the existing prompt run. No chain of model calls in version 2.0.
- **Q5 condition:** a rule on the attached file's type from a closed list (code, markdown, pdf, csv, other). No model judgement. With no file attached, the user picks the branch.
- **Q6 editor placement:** a Library and Builder switch inside the Prompts screen, not a new screen. The Builder sits outside the screen's scroll area.
- **R1 canvas:** an own painter on egui 0.37, reusing the FrogCanvas primitives. No new crate. egui-snarl 0.13.0 matches egui 0.37 but owns its own graph store; egui_node_graph2 0.7.0 pins egui 0.29, so it is unusable.
- **R2 Markdown on save:** an idempotent layout normaliser in the service layer that closes an open code fence. No Markdown re-render.
- **R3 library parameters:** store the option name per key, not its index, and resolve it at compile time. An unknown name is a check error.
- **R4 catalogue keys:** one key per GraphError variant, with its fields passed as arguments (DEC-0052, point 2).

## Consequences

- Slice 2 changes the core and config models: the condition's rule field and the new error variants.
