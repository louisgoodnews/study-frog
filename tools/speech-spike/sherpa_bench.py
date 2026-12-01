#!/usr/bin/env python3
"""Runs sherpa-onnx Whisper small on the spike's clips, the same way as bench.py (STORY-0262, criterion 2).

Usage: sherpa_bench.py <sherpa-model-dir> <clips-dir> <manifest.json> <lang> <out-dir> <threads> [runs=5]
  <sherpa-model-dir> holds small-encoder.onnx, small-decoder.onnx and small-tokens.txt (sherpa-onnx-whisper-small).
  <lang> is de or en. The binary is SHERPA_OFFLINE_BIN (default: the official v2.0.3 linux-x64 release CLI).
  No quiet gate here: the driver waits before the batch and passes the seconds waited in QUIET_WAIT_S.
  Each run is a fresh process: the CLI loads the model, then decodes the language's clips in one call. Its
  "Elapsed seconds" (the decode loop, model load excluded) is the processing time, as in bench.py. Peak RSS is
  ru_maxrss of the child, read with wait4 (the kernel's high-water mark, in KiB). Load and busy processes are
  recorded before each run. Writes <out-dir>/<lang>-run<i>.txt in the same clip=/run= format as the candle runs,
  so tools/speech-spike/wer.py reads it unchanged. Stdlib only; reuses bench.py's busy count.
"""

import json
import os
import re
import subprocess
import sys

from bench import busy_processes

DEFAULT_BIN = (
    "/home/louisgoodnews/.cache/studyfrog-speech-spike/sherpa/runtime/"
    "sherpa-onnx-v2.0.3-linux-x64-shared/bin/sherpa-onnx-offline"
)


def run_once(binary, model_dir, lang, threads, files):
    cmd = [
        binary,
        f"--whisper-encoder={os.path.join(model_dir, 'small-encoder.onnx')}",
        f"--whisper-decoder={os.path.join(model_dir, 'small-decoder.onnx')}",
        f"--tokens={os.path.join(model_dir, 'small-tokens.txt')}",
        f"--whisper-language={lang}",
        "--whisper-task=transcribe",
        f"--num-threads={threads}",
    ] + files
    proc = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    out = proc.stdout.read()
    _, status, usage = os.wait4(proc.pid, 0)
    return out, os.waitstatus_to_exitcode(status), usage.ru_maxrss


def parse(out, names):
    """Returns (load_s, proc_s, audio_s, [(name, text)]) from the CLI output, in argument order."""
    load = re.search(r"recognizer created in ([\d.]+) s", out)
    proc = re.search(r"Elapsed seconds: ([\d.]+) s", out)
    audio = re.search(r"Real time factor \(RTF\): [\d.]+ / ([\d.]+)", out)
    texts = [json.loads(line)["text"] for line in out.splitlines() if line.startswith('{"lang"')]
    if not (load and proc and audio) or len(texts) != len(names):
        raise RuntimeError("unexpected sherpa-onnx output:\n" + out[-800:])
    return float(load[1]), float(proc[1]), float(audio[1]), list(zip(names, texts))


def main():
    if len(sys.argv) < 7:
        sys.exit(__doc__)
    model_dir, clips_dir, manifest_path, lang, out_dir, threads = sys.argv[1:7]
    runs = int(sys.argv[7]) if len(sys.argv) > 7 else 5
    binary = os.environ.get("SHERPA_OFFLINE_BIN", DEFAULT_BIN)
    manifest = json.load(open(manifest_path, encoding="utf-8"))
    key = {"de": "de_de", "en": "en_us"}[lang]
    names = [c["file"] for c in manifest[key]]
    files = [os.path.join(clips_dir, n) for n in names]
    os.makedirs(out_dir, exist_ok=True)
    for i in range(1, runs + 1):
        load = os.getloadavg()[0]
        busy = busy_processes()
        out, code, rss_kib = run_once(binary, model_dir, lang, int(threads), files)
        if code != 0:
            sys.exit(f"sherpa-onnx exited {code}:\n{out[-800:]}")
        load_s, proc_s, audio_s, clips = parse(out, names)
        with open(os.path.join(out_dir, f"{lang}-run{i}.txt"), "w", encoding="utf-8") as f:
            f.write(
                f"# load_1m_before={load:.2f} busy_processes_over_10pct_before={busy} "
                f"quiet_wait_s={os.environ.get('QUIET_WAIT_S', '0')} threads={threads} exit={code}\n"
            )
            for name, text in clips:
                f.write(f"clip={name} text={text}\n")
            f.write(
                f"run=lang:{lang} clips:{len(names)} audio_s={audio_s:.2f} proc_s={proc_s:.3f} "
                f"rtf={proc_s / audio_s:.4f} load_s={load_s:.3f} peak_rss_kib={rss_kib} threads={threads}\n"
            )
        print(f"{lang} t={threads} run {i}: load={load:.2f} busy={busy} "
              f"proc_s={proc_s:.3f} rtf={proc_s / audio_s:.4f} peak_rss_kib={rss_kib}")
        sys.stdout.flush()


if __name__ == "__main__":
    main()
