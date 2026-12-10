"""The UI call positions that take visible text, for check_literals.py (TASK-0372, TASK-0377).

Each pattern matches one argument position that takes text, so a literal is counted once per position.
Method forms are egui `Ui` methods; kit forms are the helpers of `crates/studyfrog-ui/src/view/kit.rs`
and `kit_card.rs` (re-exported by `kit`), listed by their signatures there:
- `section(ui, title)`, `caption(ui, text)`, `group(ui, title, add)`, `pill(ui, text, color)`,
  `figure_pill(ui, text, color, widest)` (`widest` is a layout sample, not shown text, so it is not counted),
  `quiet_button(ui, text)`, `primary_button(ui, text)`, `stat(ui, value, caption)`,
  `progress_with_text(ui, fraction, text, name)` (`name` is read by screen readers).
Helpers without text (`card`, `card_with`, `card_button`, `column`, `reading`, `hscroll`, `bar_rows`)
take no visible literal and have no pattern.

The count is a heuristic: an argument is any run of text without a comma or `;`, parentheses nest two levels.
"""

from __future__ import annotations

import re

# One argument: no comma and no statement end; a parenthesised argument may nest two levels deep.
ARG = r"(?:[^,;()]|\((?:[^()]|\([^()]*\))*\))+"


def method(names: tuple, position: int) -> re.Pattern:
    """A `.name(...)` call whose literal is argument `position` (1 is the first)."""
    before = "".join(f"{ARG}\\s*,\\s*" for _ in range(position - 1))
    return re.compile(rf"\.(?:{'|'.join(names)})\(\s*{before}\"")


def kit(names: tuple, position: int) -> re.Pattern:
    """A `kit::name(ui, ...)` call whose literal is argument `position`; `ui` is argument 1."""
    before = "".join(f"{ARG}\\s*,\\s*" for _ in range(position - 1))
    return re.compile(rf"kit::(?:{'|'.join(names)})\(\s*{before}\"")


PATTERNS = [
    # RichText::new("x") and the egui methods whose text is the first argument.
    re.compile(r'RichText::new\(\s*"'),
    method(("label", "button", "heading", "on_hover_text", "hint_text", "selectable_label", "small",
            "weak", "strong", "small_button", "link", "hyperlink_to", "collapsing"), 1),
    # egui methods whose text follows a value: `ui.checkbox(&mut on, "x")`, `ui.colored_label(color, "x")`.
    method(("checkbox", "colored_label", "radio", "toggle_value"), 2),
    method(("radio_value", "selectable_value"), 3),
    # kit helpers; `ui` is argument 1 of each.
    kit(("section", "caption", "group", "pill", "figure_pill", "quiet_button", "primary_button", "stat"), 2),
    kit(("stat", "progress_with_text"), 3),
    kit(("progress_with_text",), 4),
]


def count_literals(text: str) -> int:
    """The number of visible-text literals in `text`: one per matched argument position."""
    return sum(len(pattern.findall(text)) for pattern in PATTERNS)
