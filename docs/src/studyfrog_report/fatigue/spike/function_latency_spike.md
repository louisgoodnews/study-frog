# `latency_spike`

- **Kind:** function
- **Crate:** `studyfrog_report`
- **Source:** `src/fatigue/spike.rs:7`
- **Visibility:** `pub`

## Purpose

How many times slower than usual `latest` is, when it is a spike: at least five earlier answers in
this run, at least twice their median and at least five seconds more. `None` otherwise.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
