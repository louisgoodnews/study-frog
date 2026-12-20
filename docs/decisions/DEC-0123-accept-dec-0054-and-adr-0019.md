# DEC-0123: Accept DEC-0054 and ADR 0019 with the recorded edits

- **Status:** accepted on the coordinator's adoption of the research recommendation (2026-12-20, on the owner's instruction); the owner may revisit it.
- **Date:** 2026-12-20
- **Decided by:** research agents R1–R12 (Haiku), adopted by the coordinator on the owner's instruction.
- **Items affected:** TASK-0371, DEC-0052, DEC-0054, ADR 0001, ADR 0019
- **ADR:** none.

## Decision

1. DEC-0054 (OS locale from sys-locale) is accepted. Its status changes from `proposed` to `accepted`. The `sys-locale` crate (MIT OR Apache-2.0) is accepted as a dependency.
2. ADR 0019 (the UI depends on the translation catalogue) is accepted. It extends the layering in ADR 0001 and now cites it.
3. The layering check in `scripts/check-deps.sh` widens its pattern to digit-bearing crate names for the `[ui]` check. Its examples block still uses the old pattern; that edit is a code change and stays open.
4. The picker's language naming (native names or English names) was not decided in DEC-0054 and stays open.

## Consequences

TASK-0371 is marked done while these records were proposed; this record closes that gap. The owner still judges whether the Windows path through `sys-locale`'s unsafe code is acceptable.
