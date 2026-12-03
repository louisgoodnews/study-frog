# `group_message`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/classroom_group.rs:48`
- **Visibility:** `pub`

## Purpose

The user writes `text` to the thread of `group`, then each simulated teammate answers in roster order,
as in [`group_contributions`]. The user is the session's user, who must be a member of the group. The
user's message is stored before any teammate is asked. Refused before any model call when the user is
not in this group, the text is blank, or the group has turned in.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
