#!/usr/bin/env python3
"""Peak resident memory of one process, sampled while it runs (TASK-0386).

- Linux: VmHWM (kernel peak) and VmRSS from /proc/PID/status, plus the rusage peak at reap.
- macOS: the rusage peak only, known after the child exits (no live peak without Mach task_info).
  While it runs, `ps` gives the current RSS, which is not a peak.
- Windows: PeakWorkingSetSize and WorkingSetSize from GetProcessMemoryInfo, read live.
- Other platforms: nothing is measured.

All figures are kB. Standard library only. Untested on a real binary (DEC-0087).
"""

from __future__ import annotations

import os
import pathlib
import subprocess
import sys
import time

INTERVAL_SECONDS = 0.05
KILL_WAIT_SECONDS = 10


class Peak:
    """The latest reading and the largest peak seen for one process."""

    def __init__(self) -> None:
        self.current_kb: int | None = None
        self.peak_kb: int | None = None

    def observe(self, current_kb: int | None, peak_kb: int | None) -> None:
        """Record one sample; None means the platform gave no figure."""
        if current_kb is not None:
            self.current_kb = current_kb
        for value in (current_kb, peak_kb):
            if value is not None and (self.peak_kb is None or value > self.peak_kb):
                self.peak_kb = value


def linux_sample(pid: int) -> tuple[int | None, int | None] | None:
    """Return (VmRSS, VmHWM) in kB from /proc/PID/status, or None when the process is gone."""
    try:
        text = pathlib.Path(f"/proc/{pid}/status").read_text(encoding="utf-8")
    except OSError:
        return None
    fields = {}
    for line in text.splitlines():
        key, _, value = line.partition(":")
        if key in ("VmRSS", "VmHWM") and value.split():
            fields[key] = int(value.split()[0])
    return fields.get("VmRSS"), fields.get("VmHWM")


def ps_sample(pid: int) -> tuple[int | None, int | None] | None:
    """Return (current RSS, None) in kB from `ps` on macOS, or None when the process is gone."""
    result = subprocess.run(["ps", "-o", "rss=", "-p", str(pid)], capture_output=True, text=True)
    value = result.stdout.strip()
    return (int(value), None) if value.isdigit() else None


def windows_sample(pid: int) -> tuple[int | None, int | None] | None:
    """Return (WorkingSetSize, PeakWorkingSetSize) in kB via ctypes, or None when gone."""
    import ctypes
    from ctypes import wintypes

    class Counters(ctypes.Structure):
        _fields_ = [
            ("cb", wintypes.DWORD), ("PageFaultCount", wintypes.DWORD),
            ("PeakWorkingSetSize", ctypes.c_size_t), ("WorkingSetSize", ctypes.c_size_t),
            ("QuotaPeakPagedPoolUsage", ctypes.c_size_t), ("QuotaPagedPoolUsage", ctypes.c_size_t),
            ("QuotaPeakNonPagedPoolUsage", ctypes.c_size_t), ("QuotaNonPagedPoolUsage", ctypes.c_size_t),
            ("PagefileUsage", ctypes.c_size_t), ("PeakPagefileUsage", ctypes.c_size_t),
        ]

    query_and_read = 0x0410  # PROCESS_QUERY_INFORMATION | PROCESS_VM_READ
    kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
    handle = kernel32.OpenProcess(query_and_read, False, pid)
    if not handle:
        return None
    try:
        counters = Counters()
        counters.cb = ctypes.sizeof(Counters)
        psapi = ctypes.WinDLL("psapi")
        if not psapi.GetProcessMemoryInfo(handle, ctypes.byref(counters), counters.cb):
            return None
        return counters.WorkingSetSize // 1024, counters.PeakWorkingSetSize // 1024
    finally:
        kernel32.CloseHandle(handle)


def sample(pid: int) -> tuple[int | None, int | None] | None:
    """Sample with this platform's reader; None when there is none or the process is gone."""
    if sys.platform.startswith("linux"):
        return linux_sample(pid)
    if sys.platform == "darwin":
        return ps_sample(pid)
    if sys.platform == "win32":
        return windows_sample(pid)
    return None


def rusage_peak_kb(usage) -> int:
    """The peak RSS from a child's rusage: bytes on macOS, kB elsewhere."""
    return usage.ru_maxrss // 1024 if sys.platform == "darwin" else usage.ru_maxrss


def finished(proc: subprocess.Popen, block: bool) -> tuple[bool, object]:
    """Return (done, rusage). On POSIX this reaps the child with wait4 (rusage None on Windows)."""
    if os.name == "posix":
        pid, status, usage = os.wait4(proc.pid, 0 if block else os.WNOHANG)
        proc.returncode = os.waitstatus_to_exitcode(status) if pid else None
        return bool(pid), usage if pid else None
    if block:
        proc.wait()
    return proc.poll() is not None, None


def stop(proc: subprocess.Popen) -> tuple[bool, object]:
    """Terminate the process; kill it if it is still running after KILL_WAIT_SECONDS."""
    proc.terminate()
    end = time.monotonic() + KILL_WAIT_SECONDS
    while time.monotonic() < end:
        done, usage = finished(proc, block=False)
        if done:
            return done, usage
        time.sleep(INTERVAL_SECONDS)
    proc.kill()
    return finished(proc, block=True)


def run_sampled(cmd: list[str], seconds: float) -> dict:
    """Start cmd, sample it for `seconds` (or until it exits), stop it, return the figures."""
    proc = subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    peak = Peak()
    end = time.monotonic() + seconds
    while True:
        reading = sample(proc.pid)
        if reading is not None:
            peak.observe(*reading)
        done, usage = finished(proc, block=False)
        if done or time.monotonic() >= end:
            break
        time.sleep(INTERVAL_SECONDS)
    if not done:
        done, usage = stop(proc)
    if usage is not None:
        peak.observe(None, rusage_peak_kb(usage))
    return {"peak_kb": peak.peak_kb, "current_kb": peak.current_kb, "exit": proc.returncode}
