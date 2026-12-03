# Decisions

A log of every decision made while working on this project. One decision per file.

## What goes here

Every decision that changes what the project does, how it is built, or how the work is run.
Examples: choosing a dependency, choosing a data layout, changing a status or a limit, settling
a question a research agent analysed.

A decision that changes the architecture ALSO gets an ADR in [docs/adr/](../adr/). The decision
file links to the ADR, and the ADR links back.

## Naming

Files are named `DEC-<NNNN>-<kebab-case-title>.md`. StudyFrog's numbers have four digits and continue
from `DEC-0021` (DEC-0021). Numbers are never reused.
A superseded decision keeps its file, with `status: superseded` and a link to its replacement.

## Format

Copy [docs/templates/decision.md](../templates/decision.md) and fill it in. Records written before
DEC-0021 keep their original sections (Context, Options, Decision, Consequences) under the new header. The decision record
must say which research, if any, led to it, so the reasoning can be found later.

## Recording

1. The research agent posts `RESEARCH` in the forum, with options and a recommendation.
2. The coordinator writes `DEC-<NNN>` here.
3. The coordinator posts a `DECISION` entry naming the file.
4. The planning items affected by the decision are updated, and linked to it through `references:`.

The rules are in [documentation.md](../rules/documentation.md#decisions). The process is in
[docs/agents/CONTRACT.md](../agents/CONTRACT.md), section 9.
