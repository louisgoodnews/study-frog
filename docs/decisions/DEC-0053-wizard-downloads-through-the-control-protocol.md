# DEC-0053: The control protocol can start the setup wizard's downloads

- **Status:** accepted
- **Date:** 2026-12-08
- **Decided by:** the owner (Louis), in the chat: "Please expand the command protocol so that the setup wizard can be
  fully operated by you."
- **Items affected:** STORY-0212 (the wizard), STORY-0321 (speech downloads), STORY-0322 to STORY-0325 (the machine
  checks that need the wizard)
- **ADR:** none. The protocol's words change; no crate boundary changes.
- **Supersedes, in part:** the rule in STORY-0212 that no command starts a download, and the rule that a download needs
  the button on the screen. Those rules stay for the user: the on-screen buttons are unchanged.

## Question

The setup wizard could only move between its steps through the control protocol. Its downloads (MiniLM, the suggested
Ollama model and the speech models) needed a click on the screen, so an agent could not run the setup on a machine.
Should the protocol be able to start those downloads?

## Decision

1. **New words.** `wizard start`, `wizard finish`, `wizard minilm download`, `wizard ollama pull`,
   `wizard speech choose parakeet|whisper` and `wizard speech download <index>`. Each one sends the message its own
   button sends; none starts anything else.
2. **Status.** `wizard status` lists the speech items with their index, title, installed flag, download state and last
   error, and the chosen speech model, the MiniLM download and the Ollama pull.
3. **Classes.** `wizard status` is a read. Every other wizard word is a write, so the existing write-class rules apply.
4. **A step still starts nothing.** `wizard step ...` moves the wizard only. A download starts only from its own word.

## Why

The owner needs to run the setup and its speech checks on this machine without a person at the screen. The downloads
stay on the same path as the buttons (the same messages, the same worker), so nothing about what is downloaded, from
where, or how it is checked changes.

## Consequences

- An agent with control access can start downloads of the sizes shown in `wizard status` (MiniLM, Ollama, speech). The
  same risk as the buttons applies; the download plans show size, source and licence on the wizard screen before a click.
- The protocol's help table no longer says downloads are never a command.
