# DEC-0130: MCP delete_item goes through the trash

- **Status:** accepted
- **Date:** 2026-12-21
- **Decided by:** the owner, accepting the decision agent's proposal (brief: STORY-0327-decision.md)
- **Research:** DEC-0087, DEC-0088; `mcp_structural.rs:76-92` (`vault_delete_item` calls `delete_path` at line 83);
  `folder_ops_exec/delete.rs:40-45` (hard delete); `mcp_undo.rs:80` (undo snapshot with no expiry)
- **Items affected:** STORY-0327 (criterion 1), STORY-0119
- **ADR:** none

## Question

MCP `vault_delete_item` hard-deletes outside the trash. Criterion 1 of STORY-0327 says every delete goes to `.trash`.
Route MCP deletes through the trash, keep the hard delete and document it, or drop the tool?

## Decision

Route MCP deletes through the trash (`trash_path`), so that criterion 1 holds for every delete surface.

## Consequences

- The MCP response's undo key changes. The row cache after a trash move is not yet traced, and the change needs tests.
- The undo snapshot in `.studyfrog/mcp-undo/` remains a second retention path until it is reviewed.
- STORY-0327 stays `in-progress` until this change and one `scripts/check.sh` pass on main are both done.
