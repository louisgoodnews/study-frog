#!/usr/bin/env python3
"""Write the world-capitals debugging vault (TASK-0383).

Usage: python3 scripts/vault/gen_capitals.py [out-dir=examples/vaults/world-capitals] [seed=1]

One stack per continent with a reversible card per country ("Capital of <country>"), an overview note per
continent that links every card, a "Tricky capitals" stack of questions (accepted answers, rubrics) whose
countries' cards it also references (`referenced_by`), and an index note at the root, which is in the Inbox.
Country aliases become card aliases, so links by another name resolve. Ids come from a generator seeded
with <seed>, so one seed always gives the same vault; the committed copy uses seed 1. The output folder is
emptied of .md files first. Standard library only; data in capitals_data.py.
"""

import datetime
import json
import pathlib
import random
import sys
import unicodedata

from capitals_data import CONTINENTS, TRICKY

ROOT = pathlib.Path(__file__).resolve().parents[2]
ALPHABET = "0123456789ABCDEFGHJKMNPQRSTVWXYZ"  # Crockford base32, as ULID uses
CREATED = "2026-12-14T12:00:00.000Z"
STAMP_MS = int(datetime.datetime(2026, 12, 14, 12, tzinfo=datetime.timezone.utc).timestamp() * 1000)


def ulid(rng):
    """A ULID: 48-bit time, then 80 random bits, in 26 characters."""
    value = (STAMP_MS << 80) | rng.getrandbits(80)
    return "".join(ALPHABET[(value >> (5 * (25 - i))) & 31] for i in range(26))


def slug(text):
    """ASCII file-name slug: "Côte d'Ivoire" -> "cote-d-ivoire"."""
    plain = unicodedata.normalize("NFKD", text).encode("ascii", "ignore").decode()
    return "-".join("".join(c if c.isalnum() else " " for c in plain.lower()).split())


def q(value):
    """A YAML scalar or flow sequence, written as JSON (valid YAML, safe for quotes and commas)."""
    return json.dumps(value, ensure_ascii=False)


def scalar(key, value):
    """Ids, kinds and times plain; booleans lower case; text and lists quoted."""
    if isinstance(value, bool):
        return str(value).lower()
    if key == "referenced_by":
        return f"[{', '.join(value)}]"  # the form studyfrog_md::refs writes
    return value if key in ("id", "kind", "created") else q(value)


def doc(path, front, body):
    order = ["id", "kind", "title", "tags", "aliases", "created"]
    keys = [k for k in order if k in front] + [k for k in front if k not in order]
    lines = ["---"] + [f"{k}: {scalar(k, front[k])}" for k in keys] + ["---"]
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(lines) + "\n" + body, encoding="utf-8")


def main():
    out = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "examples" / "vaults" / "world-capitals"
    rng = random.Random(int(sys.argv[2]) if len(sys.argv) > 2 else 1)
    for old in out.rglob("*.md") if out.exists() else []:
        old.unlink()
    tricky_id = ulid(rng)
    tricky = {country for country, *_ in TRICKY}
    common = {"created": CREATED}
    index_links = []
    count = 0
    for continent, countries in CONTINENTS:
        folder = out / slug(continent)
        overview = f"{continent} overview"
        index_links.append(f"- [[{overview}]] ({len(countries)} countries)")
        doc(folder / "_stack.md", {"id": ulid(rng), "kind": "stack", "title": f"Capitals of {continent}",
            "tags": ["geography", "capitals"], **common,
            "description": f"The capital of every sovereign state in {continent}."}, "")
        links = []
        for country, capital, aliases in countries:
            title = f"Capital of {country}"
            front = {"id": ulid(rng), "kind": "card", "title": title,
                     "tags": ["geography", "capitals", slug(continent)], **common, "reversible": True}
            if aliases:
                front["aliases"] = [f"Capital of {a}" for a in aliases]
            if country in tricky:
                front["referenced_by"] = [tricky_id]
            doc(folder / f"{slug(country)}.md", front, f"What is the capital of {country}?\n???\n{capital}\n")
            links.append(f"- [[{title}|{country}]]")
            count += 1
        doc(folder / f"{slug(overview)}.md", {"id": ulid(rng), "kind": "note", "title": overview,
            "tags": ["geography", slug(continent)], **common},
            f"# {overview}\n\n{len(countries)} sovereign states. Back to [[Capitals index]].\n\n"
            + "\n".join(links) + "\n")
    folder = out / "tricky-capitals"
    doc(folder / "_stack.md", {"id": tricky_id, "kind": "stack", "title": "Tricky capitals",
        "tags": ["geography", "capitals"], **common,
        "description": "Split, moved, renamed and missing capitals."}, "")
    for country, prompt, answer, accepted, rubric in TRICKY:
        front = {"id": ulid(rng), "kind": "question", "title": f"Tricky capital: {country}",
                 "tags": ["geography", "capitals", "tricky"], **common, "accepted": accepted}
        if rubric:
            front["rubric"] = rubric
        doc(folder / f"{slug(country)}.md", front, f"{prompt}\n???\n{answer}\n")
    doc(out / "capitals-index.md", {"id": ulid(rng), "kind": "note", "title": "Capitals index",
        "tags": ["geography"], **common},
        f"# Capitals index\n\n{count} countries in {len(CONTINENTS)} continent stacks, and "
        f"{len(TRICKY)} questions in Tricky capitals.\n\n" + "\n".join(index_links) + "\n")
    print(f"wrote {count} cards, {len(TRICKY)} questions and {len(CONTINENTS) + 1} notes to {out}")


if __name__ == "__main__":
    main()
