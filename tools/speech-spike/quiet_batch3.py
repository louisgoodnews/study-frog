#!/usr/bin/env python3
"""One interleaved quiet batch with three runtimes on the same clips (STORY-0269 criterion 5).

Parakeet TDT v3 int8 (sherpa-onnx), Whisper small fp32 (sherpa-onnx) and Whisper small f32 (candle), in that
order for each run and language. Reuses the load gate, the sherpa command builder and the parser of quiet_batch.py.

Usage: quiet_batch3.py <parakeet-model-dir> <whisper-sherpa-dir> <whisper-candle-dir> <clips-dir> <manifest.json> <out-dir> [runs=5]
  The candle binary is SPEECH_SPIKE_BIN (default: the candle spike build in ~/.cache/studyfrog-speech-spike/target).
  Output: <out-dir>/{parakeet,whisper-small,candle}/<lang>-run<i>.txt in the clip= / run= format that wer.py reads;
  <out-dir>/log.txt records the waits. Stdlib only.
"""

import json
import os
import subprocess
import sys
import time

from bench import busy_processes
from quiet_batch import BIN as SHERPA_BIN, THREADS, model_args, parse, run_child, wait_quiet

CANDLE_BIN = os.environ.get(
    "SPEECH_SPIKE_BIN",
    os.path.expanduser("~/.cache/studyfrog-speech-spike/target/release/speech-spike"),
)


def sherpa_run(kind, model_dir, lang, files, names, path, log):
    gate = wait_quiet(log)
    if gate is None:
        return False
    load, waited = gate
    busy = busy_processes()
    args = [a.replace("LANG", lang) for a in model_args(kind, model_dir)]
    if kind == "parakeet":
        args = [a for a in args if not a.startswith("--whisper")]
    out, code, rss = run_child([SHERPA_BIN] + args + [f"--num-threads={THREADS}"] + files)
    if code != 0:
        raise SystemExit(f"{kind} {lang} exited {code}:\n{out[-800:]}")
    load_s, proc_s, audio_s, texts = parse(out, names)
    write_run(path, load, busy, waited, code, names, texts, lang, audio_s, proc_s, load_s, rss)
    log(f"{kind} {lang} {os.path.basename(path)}: load={load:.2f} busy={busy} waited={waited:.0f}s "
        f"rtf={proc_s / audio_s:.4f} peak_rss_kib={rss}")
    return True


def candle_run(model_dir, lang, files, names, path, log):
    gate = wait_quiet(log)
    if gate is None:
        return False
    load, waited = gate
    busy = busy_processes()
    out, code, rss = run_child([CANDLE_BIN, model_dir, lang] + files)
    if code != 0:
        raise SystemExit(f"candle {lang} exited {code}:\n{out[-800:]}")
    texts, audio_s, proc_s, load_s = [], None, None, None
    for line in out.splitlines():
        if line.startswith("clip="):
            texts.append(line.split(" text=", 1)[1] if " text=" in line else "")
        if line.startswith("run="):
            fields = dict(p.split("=", 1) for p in line[len("run="):].split() if "=" in p)
            audio_s, proc_s = float(fields["audio_s"]), float(fields["proc_s"])
            load_s = float(fields.get("load_s", 0))
    if audio_s is None or len(texts) != len(names):
        raise RuntimeError("unexpected candle output:\n" + out[-800:])
    write_run(path, load, busy, waited, code, names, texts, lang, audio_s, proc_s, load_s, rss, threads="default")
    log(f"candle {lang} {os.path.basename(path)}: load={load:.2f} busy={busy} waited={waited:.0f}s "
        f"rtf={proc_s / audio_s:.4f} peak_rss_kib={rss}")
    return True


def write_run(path, load, busy, waited, code, names, texts, lang, audio_s, proc_s, load_s, rss, threads=THREADS):
    with open(path, "w", encoding="utf-8") as f:
        f.write(f"# load_1m_before={load:.2f} busy_processes_over_10pct_before={busy} "
                f"quiet_wait_s={waited:.0f} threads={threads} exit={code}\n")
        for name, text in zip(names, texts):
            f.write(f"clip={name} text={text}\n")
        f.write(f"run=lang:{lang} clips:{len(names)} audio_s={audio_s:.2f} proc_s={proc_s:.3f} "
                f"rtf={proc_s / audio_s:.4f} load_s={load_s:.3f} peak_rss_kib={rss} threads={threads}\n")


def main():
    if len(sys.argv) < 7:
        sys.exit(__doc__)
    pk_dir, sh_dir, cd_dir, clips_dir, manifest_path, out_dir = sys.argv[1:7]
    runs = int(sys.argv[7]) if len(sys.argv) > 7 else 5
    manifest = json.load(open(manifest_path, encoding="utf-8"))
    for sub in ("parakeet", "whisper-small", "candle"):
        os.makedirs(os.path.join(out_dir, sub), exist_ok=True)
    logf = open(os.path.join(out_dir, "log.txt"), "a", encoding="utf-8")

    def log(msg):
        line = f"{time.strftime('%H:%M:%S')} {msg}"
        print(line, flush=True)
        logf.write(line + "\n")
        logf.flush()

    for i in range(1, runs + 1):
        for lang in ("de", "en"):
            key = {"de": "de_de", "en": "en_us"}[lang]
            names = [c["file"] for c in manifest[key]]
            files = [os.path.join(clips_dir, n) for n in names]
            sherpa_run("parakeet", pk_dir, lang, files, names,
                       os.path.join(out_dir, "parakeet", f"{lang}-run{i}.txt"), log)
            sherpa_run("whisper", sh_dir, lang, files, names,
                       os.path.join(out_dir, "whisper-small", f"{lang}-run{i}.txt"), log)
            candle_run(cd_dir, lang, files, names,
                       os.path.join(out_dir, "candle", f"{lang}-run{i}.txt"), log)
    log("batch done")


if __name__ == "__main__":
    main()
