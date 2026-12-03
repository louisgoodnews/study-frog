# DEC-0003: The PDF sharpness measurement waits for the picture worker

- **Status:** accepted
- **Date:** 2026-12-01
- **Decided by:** owner
- **Research:** not recorded in this format; see Context and Options
- **Items affected:** BUG-0010, STORY-0264, STORY-0265
- **ADR:** none

## Context
`tests/pdf_sharpness.rs` read the picture on screen right after a settle loop. A picture reaches the screen when the
worker delivers it, so under load the test read a previous picture and failed on feature branches while passing on main.

## Options
- Mark the test idle-only (loses the check in the gate).
- Make the test wait for the worker, keeping the same assertion (chosen).
- Change the renderer's fallback first (slower, and a race may remain).

## Decision
`measure` takes frames until the page is sharp or ten seconds pass, then asserts the unchanged condition. It yields
instead of sleeping, because clippy forbids `std::thread::sleep`.

## Consequences
The sharpness rule is unchanged. A genuine stale-picture bug still fails after ten seconds.
