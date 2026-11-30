#!/usr/bin/env python3
"""Word error rate of the spike's transcripts against the FLEURS references (STORY-0262).

Usage: wer.py <manifest.json> <out-dir>
  Reads <out-dir>/<lang>-run1.txt (the first run of each language) and the reference text in the manifest.
  Normalisation: lower case, punctuation removed (letters, digits and umlauts kept), whitespace collapsed. Numbers
  are not converted, so "6" in a hypothesis against "sechs" in a reference counts as an error; the figure is a
  strict WER, not the Whisper normalised one. Stdlib only.
"""

import json
import os
import re
import sys


def normalise(text):
    text = text.lower()
    text = re.sub(r"[^\w\s]", " ", text, flags=re.UNICODE).replace("_", " ")
    return text.split()


def edit_distance(ref, hyp):
    prev = list(range(len(hyp) + 1))
    for i, r in enumerate(ref, 1):
        cur = [i]
        for j, h in enumerate(hyp, 1):
            cur.append(min(prev[j] + 1, cur[j - 1] + 1, prev[j - 1] + (r != h)))
        prev = cur
    return prev[-1]


def hypotheses(path):
    """Maps clip file name to its transcript, read from a run's clip= lines."""
    out = {}
    for line in open(path, encoding="utf-8"):
        if line.startswith("clip="):
            name = line.split()[0][len("clip=") :]
            out[name] = line.split(" text=", 1)[1].rstrip("\n") if " text=" in line else ""
    return out


def main():
    manifest = json.load(open(sys.argv[1], encoding="utf-8"))
    out_dir = sys.argv[2]
    for lang in ["de", "en"]:
        key = {"de": "de_de", "en": "en_us"}[lang]
        hyp = hypotheses(os.path.join(out_dir, f"{lang}-run1.txt"))
        total_err = total_ref = 0
        for clip in manifest[key]:
            ref = normalise(clip["reference"])
            h = normalise(hyp.get(clip["file"], ""))
            err = edit_distance(ref, h)
            total_err += err
            total_ref += len(ref)
            print(f"{lang} {clip['file']} ref_words={len(ref)} errors={err} wer={err / len(ref):.3f}")
            print(f"  ref: {' '.join(ref)}")
            print(f"  hyp: {' '.join(h)}")
        print(f"{lang} TOTAL ref_words={total_ref} errors={total_err} wer={total_err / total_ref:.3f}")


if __name__ == "__main__":
    main()
