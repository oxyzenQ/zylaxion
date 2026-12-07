# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR Commercial
"""The smaps decomposition instrument (night-cyber-blade-4).

The precision instrument the warmup phase reads on the settled
player: WHERE every resident kilobyte lives. The rollup totals come
from smaps_rollup (the kernel's own one-row summary); the per-name
breakdown comes from smaps, aggregated per mapping name (the same
image maps several segments — the name is the shape the analyst
reads). One one-shot read per window, no session-budget impact: the
memory contracts ride VmHWM exactly as before, this instrument names
the evidence the next contract cut is aimed with.

Split out of resource_contract.py per the tree's scripts LOC cap
(the no-mercy era, one theme per file); the engine imports it from
the sibling module, the same door resource_contract_proc rides.
"""

from __future__ import annotations


def parse_smaps(text: str) -> dict[str, object]:
    """The /proc/<pid>/smaps decomposition, parsed pure: one pass over
    the per-mapping text, Rss / Anonymous / Private (clean+dirty)
    aggregated PER NAME (the same image maps several segments — the
    name is the shape the analyst reads). Returns
    ``{"total_rss_kb", "mappings": [...]}`` with the mappings sorted
    by Rss, heaviest first, every row carrying its name even when the
    address line names no file (the ``[anon]`` class). An empty or
    unparsable text returns an empty dict — the caller logs the miss
    honestly, never a zero-byte pass."""
    rows: dict[str, dict[str, int]] = {}
    name: str | None = None
    for line in text.splitlines():
        # An address line: the position field, a 4-char permission
        # field, then offsets — the file name last (often absent, the
        # anonymous class). Rss-style rows carry exactly one colon
        # field and end in kB.
        parts = line.split()
        if (len(parts) >= 5 and ":" not in parts[0] and len(parts[1]) == 4
                and parts[1][0] in "rwx"):
            # The name is everything after the inode: a mapping name may
            # carry spaces ("/memfd:x (deleted)", the named-anon class)
            # — joined whole, or the analyst reads a truncated tail. The
            # raw header line rides along so a name that STILL reads odd
            # (a truncated console line, a kernel-specific shape) can be
            # named beyond doubt from the report itself.
            name = " ".join(parts[5:]) if len(parts) >= 6 else "[anon]"
            row = rows.setdefault(
                name, {"rss_kb": 0, "anon_kb": 0, "private_kb": 0})
            if not row.get("line"):
                row["line"] = line.strip()[:120]
            continue
        if name is None or len(parts) < 2 or parts[-1] != "kB":
            continue
        key = parts[0].rstrip(":")
        try:
            val = int(parts[1])
        except ValueError:
            continue
        if key == "Rss":
            rows[name]["rss_kb"] += val
        elif key == "Anonymous":
            rows[name]["anon_kb"] += val
        elif key in ("Private_Clean", "Private_Dirty"):
            rows[name]["private_kb"] += val
    if not rows:
        return {}
    mappings = [
        {"name": n, "rss_kb": v["rss_kb"], "anon_kb": v["anon_kb"],
         "private_kb": v["private_kb"], "line": v.get("line", "")}
        for n, v in rows.items()
    ]
    mappings.sort(key=lambda m: m["rss_kb"], reverse=True)
    return {"total_rss_kb": sum(m["rss_kb"] for m in mappings),
            "mappings": mappings}


def read_smaps_decomposition(pid: int) -> dict[str, object] | None:
    """The live decomposition: the rollup totals (smaps_rollup — one
    summary row, the honest totals the kernel itself computes) plus
    the per-name breakdown (smaps). Returns None when the pid died
    under the read or /proc refused — evidence says so, never a
    fabricated zero."""
    try:
        with open(f"/proc/{pid}/smaps_rollup", encoding="ascii") as fh:
            rollup: dict[str, int] = {}
            for line in fh:
                parts = line.split()
                if len(parts) >= 2 and parts[-1] == "kB":
                    try:
                        rollup[parts[0].rstrip(":")] = int(parts[1])
                    except ValueError:
                        continue
        with open(f"/proc/{pid}/smaps", encoding="ascii") as fh:
            parsed = parse_smaps(fh.read())
    except OSError:
        return None
    if not parsed:
        return None
    return {"rollup": rollup, "mappings": parsed["mappings"],
            "total_rss_kb": parsed["total_rss_kb"]}
