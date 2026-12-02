#!/usr/bin/env python3
"""Interleaved quiet batch: Parakeet TDT v3 and sherpa-onnx Whisper small on the same clips (STORY-0269).

Usage: quiet_batch.py <parakeet-model-dir> <whisper-model-dir> <clips-dir> <manifest.json> <out-dir> [runs=5]
  For run i and each language (de, en): one Parakeet run, then one Whisper small run. Before every run the
  1-minute load is read; above GATE (2.0) the driver waits in 10 s steps for up to MAX_WAIT_S (1800 s) and
  logs the wait. Each run is a fresh child process; peak RSS is ru_maxrss of the child (wait4).
  Output: <out-dir>/parakeet/<lang>-run<i>.txt and <out-dir>/whisper-small/<lang>-run<i>.txt, in the clip= / run=
  format that wer.py reads. <out-dir>/log.txt records the waits. Stdlib only.
"""

import json
import os
import re
import subprocess
import sys
import time

from bench import busy_processes

BIN = (
    "/home/louisgoodnews/.cache/studyfrog-speech-spike/sherpa/runtime/"
    "sherpa-onnx-v2.0.3-linux-x64-shared/bin/sherpa-onnx-offline"
)
GATE = 2.0
MAX_WAIT_S = 1800
THREADS = 4
TEXT_FIELD = re.compile(r'^\{"lang".*?"text": "((?:[^"\\]|\\.)*)"')


def wait_quiet(log):
    """Waits until the 1-minute load is at most GATE. Returns (load, seconds waited), or None on timeout."""
    start = time.time()
    while True:
        load = os.getloadavg()[0]
        if load <= GATE:
            return load, time.time() - start
        if time.time() - start > MAX_WAIT_S:
            log(f"gate timeout: load {load:.2f} after {MAX_WAIT_S} s; this run is skipped, not re-timed")
            return None
        time.sleep(10)


def model_args(kind, model_dir):
    if kind == "parakeet":
        return [
            f"--encoder={model_dir}/encoder.int8.onnx",
            f"--decoder={model_dir}/decoder.int8.onnx",
            f"--joiner={model_dir}/joiner.int8.onnx",
            f"--tokens={model_dir}/tokens.txt",
            "--model-type=nemo_transducer",
        ]
    return [
        f"--whisper-encoder={model_dir}/small-encoder.onnx",
        f"--whisper-decoder={model_dir}/small-decoder.onnx",
        f"--tokens={model_dir}/small-tokens.txt",
        "--whisper-task=transcribe",
        "--whisper-language=LANG",
    ]


def run_child(cmd):
    proc = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    out = proc.stdout.read()
    _, status, usage = os.wait4(proc.pid, 0)
    return out, os.waitstatus_to_exitcode(status), usage.ru_maxrss


def parse(out, names):
    """(load_s, proc_s, audio_s, [text per clip]) from the CLI output; the texts are its JSON lines."""
    load = re.search(r"recognizer created in ([\d.]+) s", out)
    proc = re.search(r"Elapsed seconds: ([\d.]+) s", out)
    audio = re.search(r"Real time factor \(RTF\): [\d.]+ / ([\d.]+)", out)
    # The CLI's stdout and stderr share one pipe, so a long Parakeet JSON line (timestamps, durations, tokens)
    # can be cut by a stderr separator. The text field comes first on the line, so only it is parsed.
    texts = []
    for line in out.splitlines():
        m = TEXT_FIELD.match(line)
        if m:
            texts.append(json.loads('"' + m.group(1) + '"'))
    if not (load and proc and audio) or len(texts) != len(names):
        raise RuntimeError("unexpected sherpa-onnx output:\n" + out[-800:])
    return float(load[1]), float(proc[1]), float(audio[1]), texts


def one_run(kind, model_dir, lang, files, names, path, log):
    gate = wait_quiet(log)
    if gate is None:
        return False
    load, waited = gate
    busy = busy_processes()
    args = [a.replace("LANG", lang) for a in model_args(kind, model_dir)]
    if kind == "parakeet":
        args = [a for a in args if not a.startswith("--whisper")]
    cmd = [BIN] + args + [f"--num-threads={THREADS}"] + files
    out, code, rss = run_child(cmd)
    if code != 0:
        raise SystemExit(f"{kind} {lang} exited {code}:\n{out[-800:]}")
    load_s, proc_s, audio_s, texts = parse(out, names)
    with open(path, "w", encoding="utf-8") as f:
        f.write(f"# load_1m_before={load:.2f} busy_processes_over_10pct_before={busy} "
                f"quiet_wait_s={waited:.0f} threads={THREADS} exit={code}\n")
        for name, text in zip(names, texts):
            f.write(f"clip={name} text={text}\n")
        f.write(f"run=lang:{lang} clips:{len(names)} audio_s={audio_s:.2f} proc_s={proc_s:.3f} "
                f"rtf={proc_s / audio_s:.4f} load_s={load_s:.3f} peak_rss_kib={rss} threads={THREADS}\n")
    log(f"{kind} {lang} {os.path.basename(path)}: load={load:.2f} busy={busy} waited={waited:.0f}s "
        f"rtf={proc_s / audio_s:.4f} peak_rss_kib={rss}")
    return True


def main():
    if len(sys.argv) < 6:
        sys.exit(__doc__)
    pk_dir, wh_dir, clips_dir, manifest_path, out_dir = sys.argv[1:6]
    runs = int(sys.argv[6]) if len(sys.argv) > 6 else 5
    manifest = json.load(open(manifest_path, encoding="utf-8"))
    for sub in ("parakeet", "whisper-small"):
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
            one_run("parakeet", pk_dir, lang, files, names,
                    os.path.join(out_dir, "parakeet", f"{lang}-run{i}.txt"), log)
            one_run("whisper", wh_dir, lang, files, names,
                    os.path.join(out_dir, "whisper-small", f"{lang}-run{i}.txt"), log)
    log("batch done")


if __name__ == "__main__":
    main()
