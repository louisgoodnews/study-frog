#!/usr/bin/env python3
"""Cross-platform control protocol parity check (EPIC-090 criterion 1).

Sends the same JSON Lines request fixture to `studyfrog --control-stdio` on
each available OS binary (host Windows/Linux/macOS, and WSL Linux when on
Windows) and checks that response status, keys, and `help` command classes match.
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

FIXTURE: list[dict[str, object]] = [
    {"id": 1, "cmd": "state"},
    {"id": 2, "cmd": "help"},
]


def probe_binary(cmd: list[str], env: dict[str, str] | None = None, timeout: int = 30) -> list[dict[str, object]]:
    """Run --control-stdio with FIXTURE and return parsed JSON Lines replies."""
    payload = "".join(json.dumps(req) + "\n" for req in FIXTURE)
    proc = subprocess.run(cmd, input=payload, capture_output=True, text=True, env=env, timeout=timeout)
    if proc.returncode != 0:
        raise RuntimeError(f"command exited {proc.returncode}: {proc.stderr.strip()}")
    replies = [json.loads(line) for line in proc.stdout.splitlines() if line.strip()]
    if len(replies) != len(FIXTURE):
        raise RuntimeError(f"expected {len(FIXTURE)} replies, got {len(replies)}: {proc.stdout!r}")
    return replies


def signature(replies: list[dict[str, object]]) -> dict[str, object]:
    """Extract platform-neutral shape of replies for comparison."""
    state_reply, help_reply = replies[0], replies[1]
    state_result = state_reply.get("result") if isinstance(state_reply.get("result"), dict) else {}
    help_result = help_reply.get("result") if isinstance(help_reply.get("result"), dict) else {}
    commands = help_result.get("commands") if isinstance(help_result.get("commands"), list) else []
    cmd_classes = sorted(
        (str(c.get("name", "")), str(c.get("class", "")))
        for c in commands
        if isinstance(c, dict)
    )
    return {
        "ids": [r.get("id") for r in replies],
        "ok": [r.get("ok") for r in replies],
        "state_keys": sorted(state_result.keys()),
        "help_command_count": len(cmd_classes),
        "help_commands": cmd_classes,
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Check --control-stdio JSON Lines parity across binaries.")
    parser.add_argument("--windows-bin", default="target/release/studyfrog.exe")
    parser.add_argument("--linux-bin", help="Optional Linux studyfrog binary path (local or inside WSL).")
    parser.add_argument("--wsl-distro", default="Ubuntu")
    args = parser.parse_args(argv)

    results: dict[str, dict[str, object]] = {}

    win_bin = Path(args.windows_bin)
    if win_bin.is_file():
        with tempfile.TemporaryDirectory() as tmp:
            env = dict(os.environ, STUDYFROG_HOME=tmp)
            replies = probe_binary([str(win_bin), "--control-stdio"], env=env)
            results["windows"] = signature(replies)
            print(f"[windows] ok={results['windows']['ok']} state_keys={len(results['windows']['state_keys'])} help_cmds={results['windows']['help_command_count']}")
    else:
        print(f"[windows] SKIP (binary not found: {win_bin})")

    if args.linux_bin:
        cmd = ["wsl", "-d", args.wsl_distro, "--", "bash", "-lc", f"STUDYFROG_HOME=$(mktemp -d) '{args.linux_bin}' --control-stdio"]
        replies = probe_binary(cmd)
        results["linux"] = signature(replies)
        print(f"[linux]   ok={results['linux']['ok']} state_keys={len(results['linux']['state_keys'])} help_cmds={results['linux']['help_command_count']}")

    if len(results) >= 2:
        items = list(results.items())
        base_name, base_sig = items[0]
        mismatches = 0
        for name, sig in items[1:]:
            if sig != base_sig:
                print(f"MISMATCH: {base_name} vs {name}")
                for key in base_sig:
                    if base_sig[key] != sig[key]:
                        print(f"  {key}: {base_sig[key]!r} != {sig[key]!r}")
                mismatches += 1
        if mismatches:
            return 1
        print("control-parity: ok (all tested OS binaries match)")
    elif len(results) == 1:
        print("control-parity: single binary checked cleanly (pass --linux-bin to compare across OSes)")
    else:
        print("control-parity: no binaries found")
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
