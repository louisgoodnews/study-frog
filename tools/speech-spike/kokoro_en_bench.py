#!/usr/bin/env python3
"""Kokoro v1.0 English read-aloud on sherpa-onnx: real-time factor and peak memory (STORY-0272, EPIC-083).

Usage: kokoro_en_bench.py <model-dir> <sentences.txt> <out-wav-dir> <results-dir> [runs=5]
  <model-dir> holds model.onnx, voices.bin, tokens.txt and lexicon-us-en.txt (sherpa-onnx Kokoro v1.0 archive).
  One run = one fresh child process that synthesises the five sentences of <sentences.txt> with speaker id SID.
  Before every run the 1-minute load is read; above GATE (2.0) the driver waits (quiet_batch.wait_quiet), so every
  timed run starts at a load of 2.0 or less. RTF = processing seconds / audio seconds, as the CLI reports it.
  Peak RSS is ru_maxrss of the child (wait4), in KiB. Output: <results-dir>/run<i>.txt per run, and one WAV per run in
  <out-wav-dir> (outside git). Stdlib only.
"""

import os
import re
import subprocess
import sys
import time
import wave

from bench import busy_processes
from quiet_batch import wait_quiet

RUNTIME = (
    "/home/louisgoodnews/.cache/studyfrog-speech-spike/sherpa/runtime/"
    "sherpa-onnx-v2.0.3-linux-x64-shared"
)
SID = 3  # af_heart, American English, in the v1.0 sherpa speaker table
THREADS = 4
ELAPSED = re.compile(r"Elapsed seconds: ([\d.]+) s")
AUDIO = re.compile(r"Audio duration: ([\d.]+) s")
RTF = re.compile(r"Real-time factor \(RTF\): [\d.]+/[\d.]+ = ([\d.]+)")
OOV = re.compile(r"OOV word skipped")


def log_to(path):
    def log(msg):
        line = f"{time.strftime('%H:%M:%S')} {msg}"
        print(line, flush=True)
        with open(path, "a", encoding="utf-8") as f:
            f.write(line + "\n")
    return log


def synth(model_dir, text, wav):
    env = dict(os.environ, LD_LIBRARY_PATH=f"{RUNTIME}/lib")
    cmd = [
        f"{RUNTIME}/bin/sherpa-onnx-offline-tts",
        f"--kokoro-model={model_dir}/model.onnx",
        f"--kokoro-voices={model_dir}/voices.bin",
        f"--kokoro-tokens={model_dir}/tokens.txt",
        f"--kokoro-lexicon={model_dir}/lexicon-us-en.txt",
        f"--sid={SID}",
        f"--num-threads={THREADS}",
        f"--output-filename={wav}",
        text,
    ]
    proc = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, env=env)
    out = proc.stdout.read()
    _, status, usage = os.wait4(proc.pid, 0)
    return out, os.waitstatus_to_exitcode(status), usage.ru_maxrss


def main():
    if len(sys.argv) < 5:
        sys.exit(__doc__)
    model_dir, sent_path, wav_dir, res_dir = sys.argv[1:5]
    runs = int(sys.argv[5]) if len(sys.argv) > 5 else 5
    os.makedirs(wav_dir, exist_ok=True)
    os.makedirs(res_dir, exist_ok=True)
    log = log_to(os.path.join(res_dir, "log.txt"))
    with open(sent_path, encoding="utf-8") as f:
        sentences = [line.strip() for line in f if line.strip()]
    text = " ".join(sentences)
    for i in range(1, runs + 1):
        gate = wait_quiet(log)
        if gate is None:
            raise SystemExit(f"run {i} skipped: gate timeout")
        load, waited = gate
        busy = busy_processes()
        wav = os.path.join(wav_dir, f"run{i}.wav")
        out, code, rss = synth(model_dir, text, wav)
        if code != 0:
            raise SystemExit(f"run {i} exited {code}:\n{out[-800:]}")
        elapsed = float(ELAPSED.search(out).group(1))
        audio = float(AUDIO.search(out).group(1))
        rtf = float(RTF.search(out).group(1))
        oov = len(OOV.findall(out))
        with wave.open(wav, "rb") as w:
            rate, channels = w.getframerate(), w.getnchannels()
        with open(os.path.join(res_dir, f"run{i}.txt"), "w", encoding="utf-8") as f:
            f.write(f"# load_1m_before={load:.2f} busy_processes_over_10pct_before={busy} "
                    f"quiet_wait_s={waited:.0f} threads={THREADS} sid={SID} exit={code} oov_skipped={oov}\n")
            f.write(f"run={i} sentences={len(sentences)} audio_s={audio:.3f} proc_s={elapsed:.3f} "
                    f"rtf={rtf:.4f} wav_hz={rate} wav_channels={channels} peak_rss_kib={rss}\n")
        log(f"run {i}: load={load:.2f} busy={busy} waited={waited:.0f}s rtf={rtf:.4f} "
            f"audio_s={audio:.2f} peak_rss_kib={rss} oov={oov}")
    log("batch done")


if __name__ == "__main__":
    main()
