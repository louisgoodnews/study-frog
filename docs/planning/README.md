# Planning

Markdown-based issue tracking. Every work item is one Markdown file, versioned with the code.
The rules are in [`docs/rules/planning.md`](../rules/planning.md).

```text
planning/
├── issues/
│   ├── bugs/          Defects: behaviour that differs from what is specified or expected
│   ├── epics/         Large bodies of work, broken down into stories
│   ├── gaps/          Missing capabilities, docs or tests found during analysis or review
│   ├── stories/       User-facing increments of value, belonging to an epic
│   └── tasks/         Concrete implementation steps, usually belonging to a story
│       └── subtasks/  Smaller steps that belong to a single task
├── milestones/        Release or timebox goals that group epics
├── templates/         Starting points for each item type (not tracked as items)
├── history/           The hand-kept roadmap and priority list from before DEC-0021 (read only)
├── BOARD.md           GENERATED: Kanban view of open and closed work
├── ROADMAP.md         GENERATED: milestones, their epics and progress
└── PRIORITY-LIST.md   GENERATED: open work in the order it should be picked up
```

## Hierarchy

```text
Milestone
└── Epic
    └── Story
        └── Task
            └── Subtask
```

Bugs and gaps stand on their own and may point at any level.

Children are never listed by hand. A child names its parent (`epic:`, `story:`, `task:`,
`milestone:`), and the generated views derive the rest.

## Generated files

`BOARD.md`, `ROADMAP.md` and `PRIORITY-LIST.md` are written only by the script. Never edit them.

```sh
python3 scripts/planning/planning.py generate   # after changing any item
python3 scripts/planning/planning.py check      # validates, and fails if views are stale
```

`scripts/check.sh` and CI run `check`, so a stale board fails the build.

## Naming

Files are named `<ID>-<kebab-case-title>.md`, for example `EPIC-001-user-auth.md`.

| Type      | ID prefix | Folder                    |
|-----------|-----------|---------------------------|
| Milestone | `MS-`     | `milestones/`             |
| Epic      | `EPIC-`   | `issues/epics/`           |
| Story     | `STORY-`  | `issues/stories/`         |
| Task      | `TASK-`   | `issues/tasks/`           |
| Subtask   | `SUB-`    | `issues/tasks/subtasks/`  |
| Bug       | `BUG-`    | `issues/bugs/`            |
| Gap       | `GAP-`    | `issues/gaps/`            |

IDs are zero-padded to at least three digits and never reused. Items created before the move from
`docs/issues/` keep four digits (`STORY-0042`), because commit footers name them (DEC-0021); new
stories, tasks, subtasks and bugs continue that four-digit sequence.

## Workflow

1. Copy the matching file from `templates/` into its folder, rename it, and take the next free ID.
2. Fill in the body and frontmatter. Set `status`, and `resolution` once the item is closed.
3. Run `python3 scripts/planning/planning.py generate`.
4. Commit the item and the regenerated views together.
