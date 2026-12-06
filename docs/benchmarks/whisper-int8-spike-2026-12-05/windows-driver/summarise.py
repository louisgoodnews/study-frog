"""Medians of RTF and peak RSS per precision and language, from the batch's run= lines."""
import glob
import os
import re
import statistics
import sys

raw = sys.argv[1]
for prec in ["int8", "fp32"]:
    for lang in ["de", "en"]:
        rtfs, rss, loads, busy = [], [], [], []
        for path in sorted(glob.glob(os.path.join(raw, prec, f"{lang}-run*.txt"))):
            text = open(path, encoding="utf-8").read()
            m = re.search(r"rtf=([\d.]+).*peak_rss_kib=(\d+)", text)
            h = re.search(r"cpu_load_pct_before=([\d.]+) busy_processes_over_10pct_before=(\d+)", text)
            rtfs.append(float(m.group(1)))
            rss.append(int(m.group(2)) / 1024 / 1024)
            loads.append(float(h.group(1)))
            busy.append(int(h.group(2)))
        if not rtfs:
            continue
        print(f"{prec} {lang} n={len(rtfs)} RTF median={statistics.median(rtfs):.3f} "
              f"range={min(rtfs):.3f}-{max(rtfs):.3f} peakGB median={statistics.median(rss):.2f} "
              f"cpu% before={min(loads):.0f}-{max(loads):.0f} busy={busy}")
