"""Reads the translation catalogue the way studyfrog-i18n defines it (DEC-0052).

The languages are the entries of `SOURCES` in crates/studyfrog-i18n/src/embedded.rs, each
`("tag", include_str!("../locales/<tag>/<file>.ftl"))`. No language list is written here, so a
story that adds a language adds one line to `SOURCES` and nothing in these scripts.

Standard library only.
"""

from __future__ import annotations

import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
I18N = ROOT / "crates" / "studyfrog-i18n"
EMBEDDED = I18N / "src" / "embedded.rs"
SOURCE_ENTRY = re.compile(r'\(\s*"([^"]+)"\s*,((?:[^()]|\((?:[^()]|\([^()]*\))*\))*)\)')
INCLUDE = re.compile(r'include_str!\(\s*"([^"]+)"\s*\)')
MESSAGE = re.compile(r"^([A-Za-z][A-Za-z0-9_-]*)\s*=(.*)$")


LANGUAGE_CALL = re.compile(r'language!\(\s*"([^"]+)"\s*\)')
MACRO_FILE = re.compile(r'"/([^"/]+\.ftl)"')
ENTRY_OR_CALL = re.compile(
    r'language!\(\s*"([^"]+)"\s*\)|' + SOURCE_ENTRY.pattern
)


def macro_files(head: str) -> list:
    """The `.ftl` file names the `language!` macro joins, read from its body (one source of truth)."""
    return MACRO_FILE.findall(head.split("macro_rules! language", 1)[1])


def sources(path: pathlib.Path = EMBEDDED) -> list:
    """`(language tag, resolved .ftl path)` for each file of each entry of `SOURCES`, in table order.

    An entry is either a literal `("tag", concat!(include_str!(..)))` or a `language!("tag")` call, which the
    macro expands to the files it names. A language may have several files, so a tag can appear more than once.
    """
    text = path.read_text(encoding="utf-8")
    head, rest = text.split("pub const SOURCES", 1)
    block = rest.split("];", 1)[0]
    names = macro_files(head) if "macro_rules! language" in head else []
    found = []
    for match in ENTRY_OR_CALL.finditer(block):
        if match.group(1) is not None:
            tag = match.group(1)
            found += [(tag, (path.parent / "../locales" / tag / name).resolve()) for name in names]
        else:
            tag, body = match.group(2), match.group(3)
            found += [(tag, (path.parent / rel).resolve()) for rel in INCLUDE.findall(body)]
    return found


def message_keys(path: pathlib.Path) -> dict:
    """Map each message id of a `.ftl` file to its raw value. Terms, attributes and comments are skipped."""
    keys = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        found = MESSAGE.match(line)
        if found:
            keys[found.group(1)] = found.group(2).strip()
    return keys


def ftl_files() -> list:
    """Every `.ftl` file under the crate's locales directory, sorted."""
    return sorted((I18N / "locales").rglob("*.ftl"))


def rel(path: pathlib.Path) -> str:
    """A path relative to the repository root, with forward slashes, for messages."""
    try:
        return path.relative_to(ROOT).as_posix()
    except ValueError:
        return path.as_posix()
