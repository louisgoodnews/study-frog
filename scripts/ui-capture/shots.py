"""Screen plan and PNG checks for scripts/ui-capture/capture.sh (standard library only).

Usage:
  shots.py plan             one line per control request: `name<TAB>word...`; a line that is only `name`
                            is the screenshot of that shot (taken after the requests before it).
  shots.py png FILE         prints the picture's width x height, read from its PNG header.
  shots.py socket PATH      prints the byte length of a control socket path; fails at 108 bytes or more.
"""
import struct
import sys

REPORT_TABS = [
    "performance", "memory", "familiarity", "calibration", "cognitive",
    "runs", "habits", "leeches", "workload", "bio",
]
# The settings tabs the UI shows (app_settings_ui.rs, SHOWN), by key and the label `ui click` finds on the tab.
# General and Notifications have no tab until they get a setting, so they are not in the plan.
SETTINGS = [
    ("appearance", "Appearance"),
    ("study", "Study and scheduling"),
    ("rehearsal", "Rehearsal"),
    ("answers", "Answers and AI"),
    ("diary", "Diary and reflections"),
    ("data", "Data"),
    ("subjects", "Subjects and teachers"),
]
UNIX_PATH_MAX = 108


def screens():
    """The shots as (name, control requests). Every shot ends with `settle`, so the frame is drawn."""
    shots = [
        ("home", [["nav", "home"]]),
        ("items", [["nav", "items"]]),
        ("achievements", [["nav", "achievements"]]),
        ("homework", [["nav", "homework"]]),
        ("prompts", [["nav", "prompts"]]),
        ("help", [["nav", "help"]]),
        ("folders", [["nav", "folders"]]),
        ("rehearse-setup", [
            ["nav", "rehearse"],
            ["rehearse", "setup", "--preset", "spaced", "--mode", "flip", "--limit", "50"],
        ]),
        ("rehearse-run", [
            ["nav", "rehearse"],
            ["rehearse", "setup", "--preset", "spaced", "--mode", "flip", "--limit", "50"],
            ["rehearse", "start"],
        ]),
        ("rehearse-convert", [
            ["nav", "rehearse"],
            ["rehearse", "setup", "--preset", "spaced", "--mode", "flip", "--limit", "50"],
            ["rehearse", "start"],
            ["rehearse", "convert", "question"],
        ]),
        ("item-fit", [
            ["nav", "items"],
            ["item", "create", "card", "Format fit demo", "--text", "What is a fit?", "--answer", "Accuracy by format", "--stack", "stack000"],
            ["nav", "library"],
            ["item", "open", "FLASHCARD_1"],
            ["ui", "click", "Learning"],
        ]),
    ]
    shots += [
        (f"reports-{tab}", [["nav", "reports"], ["reports", tab]]) for tab in REPORT_TABS
    ]
    shots += [
        (f"settings-{key}", [["nav", "settings"], ["ui", "click", label]])
        for key, label in SETTINGS
    ]
    return [(name, steps + [["settle"]]) for name, steps in shots]


def plan():
    for name, steps in screens():
        for words in steps:
            print("\t".join([name, *words]))
        print(name)


def png_size(path):
    with open(path, "rb") as f:
        head = f.read(24)
    if len(head) < 24 or head[:8] != b"\x89PNG\r\n\x1a\n" or head[12:16] != b"IHDR":
        raise ValueError(f"{path}: not a PNG")
    return struct.unpack(">II", head[16:24])


def main(argv):
    if argv[1:] == ["plan"]:
        plan()
        return 0
    if len(argv) == 3 and argv[1] == "png":
        width, height = png_size(argv[2])
        print(f"{width}x{height}")
        return 0
    if len(argv) == 4 and argv[1] == "scaled":
        width, height = (int(v) for v in argv[2].split("x"))
        factor = float(argv[3])
        print(f"{round(width * factor)}x{round(height * factor)}")
        return 0
    if len(argv) == 3 and argv[1] == "socket":
        length = len(argv[2].encode())
        print(f"{length} bytes")
        return 0 if length < UNIX_PATH_MAX else 1
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
