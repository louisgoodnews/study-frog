#!/usr/bin/env python3
"""Describe the machine a measurement ran on: platform, CPU, kernel and frequency governor (TASK-0386).

Reads what the platform offers and prints `unknown` for the rest. Standard library only.
"""

from __future__ import annotations

import os
import pathlib
import platform

GOVERNOR = pathlib.Path("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor")


def cpu_model() -> str:
    """The CPU model name: /proc/cpuinfo on Linux, else platform.processor()."""
    try:
        for line in pathlib.Path("/proc/cpuinfo").read_text(encoding="utf-8").splitlines():
            if line.startswith("model name"):
                return line.partition(":")[2].strip()
    except OSError:
        pass
    return platform.processor() or "unknown"


def governor() -> str:
    """The cpufreq governor of CPU 0 on Linux, or `unknown`."""
    try:
        return GOVERNOR.read_text(encoding="utf-8").strip()
    except OSError:
        return "unknown"


def describe() -> list[str]:
    """Return the lines that identify the machine, for the measurement record."""
    return [
        f"platform:  {platform.platform()}",
        f"kernel:    {platform.release()}",
        f"cpu:       {cpu_model()}",
        f"governor:  {governor()}",
        f"logical:   {platform.machine()}, {_cpu_count()} logical CPUs",
    ]


def _cpu_count() -> int:
    """The number of logical CPUs the OS reports."""
    return os.cpu_count() or 0
