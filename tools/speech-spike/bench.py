#!/usr/bin/env python3
"""Runs the speech spike for one language, N separate processes, and records each run (STORY-0262).

Usage: bench.py <model-dir> <clips-dir> <manifest.json> <lang> <out-dir> [runs=5]
  <lang> is de or en (a key of the manifest). Each run is a fresh process: it loads the model, transcribes the
  language's clips in order, and prints the clip and run lines. The stdout of run i goes to <out-dir>/<lang>-run<i>.txt.
  Before each run the 1-minute load average and the count of busy processes are recorded in the file header, so
  a contended machine shows in the results instead of being hidden.
Stdlib only. Reads no network. Standalone tool; not a product script.
"""

import json
import os
import subprocess
import sys

def busy_processes():
    out = subprocess.run(["ps", "-eo", "pcpu", "--no-headers"], capture_output=True, text=True).stdout
    return sum(1 for line in out.split("\n") if line.strip() and float(line.split()[0]) > 10.0)


def main():
    if len(sys.argv) < 6:
        sys.exit(__doc__)
    model_dir, clips_dir, manifest_path, lang, out_dir = sys.argv[1:6]
    runs = int(sys.argv[6]) if len(sys.argv) > 6 else 5
    binary = os.environ.get("SPEECH_SPIKE_BIN", "/home/louisgoodnews/.cache/studyfrog-speech-spike/target/release/speech-spike")
    manifest = json.load(open(manifest_path, encoding="utf-8"))
    key = {"de": "de_de", "en": "en_us"}[lang]
    files = [os.path.join(clips_dir, c["file"]) for c in manifest[key]]
    os.makedirs(out_dir, exist_ok=True)
    for i in range(1, runs + 1):
        load = os.getloadavg()[0]
        busy = busy_processes()
        proc = subprocess.run([binary, model_dir, lang] + files, capture_output=True, text=True)
        with open(os.path.join(out_dir, f"{lang}-run{i}.txt"), "w", encoding="utf-8") as f:
            f.write(f"# load_1m_before={load:.2f} busy_processes_over_10pct_before={busy} exit={proc.returncode}\n")
            f.write(proc.stdout)
            f.write(proc.stderr)
        last = [l for l in proc.stdout.splitlines() if l.startswith("run=")]
        print(f"{lang} run {i}: load={load:.2f} busy={busy} {last[0] if last else 'FAILED ' + proc.stderr[-200:]}")
        sys.stdout.flush()


if __name__ == "__main__":
    main()
