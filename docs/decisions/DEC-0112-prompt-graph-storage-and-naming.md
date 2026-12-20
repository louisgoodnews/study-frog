# DEC-0112: Prompt graph storage, naming and export (EPIC-095 slice 6)

- **Status:** accepted on the coordinator's recording of the implementing agent's choices (AGT-268). The owner delegated these matters (2026-12-20); the owner may revisit them.
- **Date:** 2026-12-20
- **Decided by:** implementing agent AGT-268, under DEC-0110 (Q2 and Q3). Recorded by the coordinator.
- **Items affected:** EPIC-095 (slice 6)
- **ADR:** none.

## Decision

1. **Location:** a saved graph is `STUDYFROG_HOME/prompts/<name>.toml`, one file per prompt, in TOML.
2. **Name rule:** non-empty, at most 100 characters, no control characters, no `/ \ : * ? " < > |`, no leading or trailing dot or space. A name equal to a built-in prompt id (compared without case) is refused on save, open, rename and delete. Built-in prompts are never written or deleted.
3. **Write:** through the existing temporary-file-then-rename write. Rename refuses a taken name, then removes the old file.
4. **Blank text:** normalised on save (DEC-0106 R2).
5. **Draft graphs:** saving does not run `validate_structure`. A draft can be saved and fixed later. Running still validates.
6. **Export:** `<name>.md` (heading, then the compiled prompt text) goes into a vault folder the caller names. Only on explicit request, and it refuses to overwrite.

## Consequences

- On a case-insensitive file system (Windows), a rename that differs only in case is refused as a conflict, because the target exists.
- Error texts are English for now and need catalogue keys in slice 3.
