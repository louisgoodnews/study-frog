# DEC-0108: Prompt graph rule and compile choices (EPIC-095 slice 2)

- **Status:** accepted
- **Date:** 2026-12-20
- **Decided by:** the implementing agent AGT-262, recorded here by the coordinator.
- **Items affected:** EPIC-095 (prompt graph)
- **ADR:** none.

## Decision

1. A condition's file-type rule is a `NodeSource` variant (`NodeSource::Rule(SourceRule)`), not a separate field on the node. Each node keeps exactly one source.
2. The branch is taken from the file's extension (`rule_of_file`). A compile with no file returns `BranchNeeded` and does not guess a branch.
3. Library picks are stored per node as option names (`[node.picks]`, R3), resolved against `PROMPTS` at compile time.
4. Blank node text is normalised at compile time only (R2). Normalising on save is slice 6.

## Consequences

- Rule and picks errors are `GraphError` variants (`ConditionNeedsRule`, `RuleOnNonCondition`, `NoTrigger`, `Unreachable`, `UnknownOption`, `BranchNeeded`). Their catalogue keys (R4) come with the first UI slice.
- The compile path has been read-checked only; it is part of the first build (DEC-0087).
