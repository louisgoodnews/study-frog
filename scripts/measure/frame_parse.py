#!/usr/bin/env python3
"""Parse `llvm-objdump -d -r -C` text into per-function frame sizes and copy counts (TASK-0342).

The frame is the stack reservation read from a function's prologue, within its first
PROLOGUE_WINDOW instructions. These forms are recognised:

- direct:   `subq $N, %rsp`                                         (small frames)
- chkstk:   `movl $N, %eax`, `call __chkstk`, `subq %rax, %rsp`    (Windows large frames)
- probe:    the same shape with `__rust_probestack` as the probe call
- inline:   `leaq -N(%rsp), %r11` before an inline probe loop
- unrolled: `subq $N, %rsp` each followed by `movq $0x0, (%rsp)`, then the last `subq`
- loop:     `movq %rsp, %r11`, `subq $N, %r11`, a probe loop, then the last `subq`

The copy count is the number of relocations to `memcpy` or `memmove` in the body. A debug
build copies large by-value values (such as `State`) with these calls; they appear as
`R_X86_64_PLT32` (direct call) or `R_X86_64_GOTPCREL` (address load) relocation lines, which
need `objdump -r`. The research note (docs/research/state-size-options.md) speaks of copy cost
but defines no count, so TASK-0342 chose this definition.

Standard library only.
"""

from __future__ import annotations

import re

from frame_forms import frame_bytes


HEADER = re.compile(r"^[0-9a-f]+ <(.*)>:$")
INSTRUCTION = re.compile(r"^\s*[0-9a-f]+:\s.*?\t(.*)$")
RELOCATION = re.compile(r"^\s+[0-9a-f]+:\s+(?:R_X86_64|IMAGE_REL)_\S+\s+(\S+)$")
HASH_SUFFIX = re.compile(r"::h[0-9a-f]{16}$")
COPY_TARGET = re.compile(r"^(memcpy|memmove)(?:[-+]0x[0-9a-f]+)?$")


def strip_hash(name: str) -> str:
    """Remove the `::h<16 hex>` legacy-mangling hash from a demangled name."""
    return HASH_SUFFIX.sub("", name)


def normalise(text: str) -> str:
    """Drop the trailing `# comment` and collapse the tabs between mnemonic and operands."""
    text = text.split("#", 1)[0]
    return " ".join(text.replace("\t", " ").split())


def split_functions(lines):
    """Yield (name, instructions, relocation targets) for each symbol in objdump output."""
    name = None
    body: list[str] = []
    targets: list[str] = []
    for line in lines:
        text = line.rstrip("\n")
        header = HEADER.match(text)
        if header:
            if name is not None:
                yield name, body, targets
            name, body, targets = header.group(1), [], []
            continue
        reloc = RELOCATION.match(text)
        if name is not None and reloc:
            targets.append(reloc.group(1))
            continue
        match = INSTRUCTION.match(text)
        if name is not None and match:
            body.append(normalise(match.group(1)))
    if name is not None:
        yield name, body, targets


def copy_count(targets: list[str]) -> int:
    """Count relocations to memcpy or memmove in the body (see the module docstring)."""
    return sum(1 for target in targets if COPY_TARGET.match(target))


def measure(lines):
    """Return {demangled name: (frame, copies)} with the largest frame kept for repeated names.

    Names are stripped of their hash. A symbol with no recognised prologue is left out.
    """
    table: dict[str, tuple[int, int]] = {}
    for raw_name, body, targets in split_functions(lines):
        frame = frame_bytes(body)
        if frame is None:
            continue
        name = strip_hash(raw_name)
        copies = copy_count(targets)
        old = table.get(name)
        if old is None or frame > old[0]:
            table[name] = (frame, copies)
    return table
