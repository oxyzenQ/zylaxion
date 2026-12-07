# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR Commercial
"""The resource contract's measurement surfaces (night-cyber-blade-4).

The stage family the engine reads the world through, split per the
scripts LOC gate's one-family-per-module policy: the /proc readers
(the only measurement sources — a number is only ever read from /proc
or from the kernel's own tools), the unit math (the LTS document's
single-core percent, the kB/byte moves), and the bpftool parsers (the
kernel-side tap-memory witness, tolerant of every output shape the
tool versions print). The guarded shell-out lives here too — the one
door every subprocess takes, never raising.

Imported by the engine and by the rootless unit battery; no kernel,
no binary, no privileges needed for the pure halves to be tested.
"""

from __future__ import annotations

import os
import re
import subprocess
import sys
import time

# The root-owned pycache guard (night-cafe-1): no bytecode caches
# beside the scripts, at any privilege level.
sys.dont_write_bytecode = True

CLK_TCK = os.sysconf("SC_CLK_TCK") or 100
PAGE_SIZE = os.sysconf("SC_PAGE_SIZE") or 4096

# The kernel-side estate (src/ebpf/pin.rs): the pins the tap plants.
PIN_DIR = "/sys/fs/bpf/zylaxion"

RUN_TIMEOUT = 90


def now() -> float:
    """One monotonic clock read — every duration here rides it."""
    return time.monotonic()


def run(cmd: list[str], timeout: int = RUN_TIMEOUT) -> tuple[int, str]:
    """A guarded shell out: (rc, combined output). Never raises."""
    try:
        proc = subprocess.run(
            cmd, capture_output=True, text=True, timeout=timeout,
        )
        return proc.returncode, (proc.stdout + proc.stderr).strip()
    except (OSError, subprocess.TimeoutExpired) as exc:
        return 127, f"{type(exc).__name__}: {exc}"


# ── the /proc readers (the only measurement sources) ─────────────────


def parse_stat_field(raw: str) -> dict[str, int] | None:
    """One /proc/<pid>/stat line: utime/stime (fields 14/15),
    minflt/majflt (10/12), the context switches (57/58), the thread
    count (20). The comm may carry spaces, so the split rides the
    LAST ')' — the one safe parse. None on a malformed line, never
    raises."""
    close = raw.rfind(")")
    if close < 0:
        return None
    rest = raw[close + 1:].split()
    if len(rest) < 56:
        return None
    try:
        return {
            "minflt": int(rest[7]),
            "majflt": int(rest[9]),
            "utime": int(rest[11]),
            "stime": int(rest[12]),
            "threads": int(rest[17]),
            "vctx": int(rest[54]),
            "nvctx": int(rest[55]),
        }
    except (IndexError, ValueError):
        return None


def read_stat(pid: int) -> dict[str, int] | None:
    """One player snapshot from /proc/<pid>/stat; None when gone."""
    try:
        with open(f"/proc/{pid}/stat", encoding="utf-8") as fh:
            return parse_stat_field(fh.read())
    except OSError:
        return None


def read_status_rss(pid: int) -> tuple[int, int] | None:
    """(VmRSS, VmHWM) in kB from /proc/<pid>/status; None when the
    pid is gone or the fields are unreadable."""
    rss = hwm = None
    try:
        with open(f"/proc/{pid}/status", encoding="utf-8") as fh:
            for line in fh:
                if line.startswith("VmRSS:"):
                    rss = int(line.split()[1])
                elif line.startswith("VmHWM:"):
                    hwm = int(line.split()[1])
                if rss is not None and hwm is not None:
                    break
    except (OSError, ValueError, IndexError):
        return None
    return None if (rss is None or hwm is None) else (rss, hwm)


def cpu_percent(dticks: int, dwall: float) -> float:
    """CPU percent of ONE core: the utime+stime tick delta over the
    wall delta, scaled by CLK_TCK — the LTS document's single-core
    unit, the unit every contract row reports."""
    if dwall <= 0:
        return 0.0
    return (dticks / CLK_TCK) / dwall * 100.0


def kb_to_mb(kb: float) -> float:
    return kb / 1024.0


def bytes_to_mb(b: float) -> float:
    return b / (1024.0 * 1024.0)


# ── the bpftool parsers (the kernel-side memory witness) ─────────────


def parse_bpftool_bytes(out: str) -> int | None:
    """The memory bytes one bpftool object carries, across the three
    output shapes the tool versions print: `memory: N` (modern,
    bytes), `memlocked: N` (middle era, bytes), `pages: N` (old, page
    count). None when no shape matches — the caller records the skip
    honestly, never a zero."""
    m = re.search(r"(?:^|\s)memory:\s+(\d+)", out, re.MULTILINE)
    if m:
        return int(m.group(1))
    m = re.search(r"(?:^|\s)memlocked:\s+(\d+)", out, re.MULTILINE)
    if m:
        return int(m.group(1))
    m = re.search(r"(?:^|\s)pages:\s+(\d+)", out, re.MULTILINE)
    if m:
        return int(m.group(1)) * PAGE_SIZE
    return None


def tap_memory_bytes(bpftool: str) -> tuple[int, list[str], str]:
    """The kernel-side resident cost of the tap: every pin under the
    pin directory, each measured by bpftool's own accounting (--full:
    the memory fields are the full-output shape on modern bpftool).
    Returns (total bytes, per-object rows with the raw first line as
    evidence, skip reason)."""
    total = 0
    rows: list[str] = []
    try:
        entries = sorted(os.listdir(PIN_DIR))
    except OSError as exc:
        return 0, rows, f"cannot list {PIN_DIR}: {exc}"
    if not entries:
        return 0, rows, f"{PIN_DIR} is empty (the tap is not planted)"
    for name in entries:
        path = f"{PIN_DIR}/{name}"
        for verb in ("map", "prog", "link"):
            rc, out = run([bpftool, verb, "show", "--full", "pinned", path],
                          timeout=30)
            if rc == 0:
                size = parse_bpftool_bytes(out)
                first = out.splitlines()[0][:70] if out else ""
                if size is None:
                    rows.append(f"{name}: rc 0, no memory field: {first}")
                    break
                total += size
                rows.append(f"{name}: {size} bytes ({verb}): {first}")
                break
        else:
            rows.append(f"{name}: not a bpftool-speakable object")
    return total, rows, ""
