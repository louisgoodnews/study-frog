# DEC-0064: A committed world-capitals debugging vault

- **Status:** accepted
- **Date:** 2026-12-14
- **Decided by:** COORD, on the owner's request ("Create a debugging vault - capitals of the world")
- **Items affected:** TASK-0383
- **ADR:** none

## Question

Manual debugging and screenshots need a small vault with real cards and questions; the only generated vault
(`scripts/gen-vault-10k.sh`) holds notes alone and is meant to be thrown away. Where does a debugging vault live, and
is it committed or generated on demand?

## Options

1. **Committed under `examples/vaults/world-capitals/`, written by a seeded generator kept beside its data.** Anyone
   opens it straight from a checkout; the generator rewrites it byte for byte; a `studyfrog-md` test parses it.
2. **Generated on demand only**, like the 10k vault. Nothing to keep in step, but every reproduction starts with a
   script run, and two people's vaults agree only if they pass the same seed.
3. **A test fixture under `crates/*/tests/`.** Tied to one crate, and not where a person looks for a vault to open.

## Decision

Option 1. `scripts/vault/gen_capitals.py` (data in `capitals_data.py`, seed 1) writes 7 stacks (six continents and
Tricky capitals), 194 reversible cards (193 UN members and the Vatican), 13 questions with `accepted` and `rubric`, and
7 notes linked by wikilinks, including links by alias and an Inbox note at the root. The 13 tricky countries' cards
carry `referenced_by` the Tricky capitals stack. `crates/studyfrog-md/tests/example_vault.rs` checks that every file
parses, ids and titles are unique, every link resolves and every reference names a stack. The vault holds no
`_stack.toml` and no database: opening it starts every item new.

## Consequences

- Changing the vault means changing the data or the generator and running it; hand edits are overwritten.
- Disputed or split capitals are stated with their qualification in the card's back (Israel, Nauru) and covered as
  questions in Tricky capitals.
