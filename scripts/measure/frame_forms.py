#!/usr/bin/env python3
"""Prologue forms: the frame reservation of one function from its first instructions (TASK-0342).

See frame_parse.py for the forms list. Each function takes the instruction texts of one body and
returns the byte count, or None when no form matches. Standard library only.
"""

from __future__ import annotations

import re

PROLOGUE_WINDOW = 30
SUB_RSP = re.compile(r"^subq \$(0x[0-9a-f]+|\d+), %rsp$")
SUB_R11 = re.compile(r"^subq \$(0x[0-9a-f]+|\d+), %r11$")
MOV_EAX = re.compile(r"^movl \$(0x[0-9a-f]+|\d+), %eax$")
# The probe target (__chkstk or __rust_probestack) is on the relocation line, not here.
PROBE_CALL = re.compile(r"^call[lq]? ")
PROBE_STORE = re.compile(r"^(movq \$0x0|orq \$0x0), \(%rsp\)$")
SUB_EAX = re.compile(r"^subq %rax, %rsp$")
LEA_R11 = re.compile(r"^leaq -(0x[0-9a-f]+|\d+)\(%rsp\), %r11$")


def frame_bytes(body: list[str]) -> int | None:
    """Return the frame reservation from the prologue, or None when no form matches."""
    window = body[:PROLOGUE_WINDOW]
    pending = None
    probed = False
    for index, text in enumerate(window):
        sub = SUB_RSP.match(text)
        if sub:
            return probe_chain(window, index, int(sub.group(1), 0))
        if SUB_R11.match(text):
            return loop_frame(window, index, int(SUB_R11.match(text).group(1), 0))
        lea = LEA_R11.match(text)
        if lea:
            return int(lea.group(1), 0)
        mov = MOV_EAX.match(text)
        if mov:
            pending = int(mov.group(1), 0)
            probed = False
            continue
        if pending is not None and PROBE_CALL.match(text):
            probed = True
            continue
        if probed and SUB_EAX.match(text):
            return pending
    return None


def probe_chain(window: list[str], index: int, step: int) -> int:
    """Sum an unrolled stack probe: each `subq $N` followed by a probe store, then the last step.

    The `subq` at `index` is the first step. While it is followed by a probe store and then
    another `subq`, that `subq` is a step too. The last `subq` (not followed by a probe) ends
    the chain, so a plain `subq` with no probe after it is just the frame.
    """
    total = step
    while index + 2 < len(window) and PROBE_STORE.match(window[index + 1]):
        sub = SUB_RSP.match(window[index + 2])
        if not sub:
            break
        index += 2
        total += int(sub.group(1), 0)
    return total


def loop_frame(window: list[str], index: int, loop: int) -> int:
    """Return the probe loop's span plus the `subq` after its `jne` (the loop is `index`'s `subq %r11`)."""
    for after in range(index + 1, len(window)):
        if window[after].startswith("jne "):
            tail = next((SUB_RSP.match(t) for t in window[after + 1:] if SUB_RSP.match(t)), None)
            return loop + (int(tail.group(1), 0) if tail else 0)
    return loop
