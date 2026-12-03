# `group_contributions`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/classroom_group.rs:28`
- **Visibility:** `pub`

## Purpose

Each simulated teammate of group `group` adds one contribution to the group thread, in roster order,
before the group turns in. Returns the contributions in the order they were made. Refused, with no
model call, when the assignment is not a group task, the group does not exist, or the group has
already turned in.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
