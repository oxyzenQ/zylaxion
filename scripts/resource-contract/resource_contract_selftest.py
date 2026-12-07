# SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
# SPDX-License-Identifier: AGPL-3.0-only OR Commercial
"""The resource contract's rootless unit battery (night-cyber-blade-4).

The instrument's logic verified before the instrument ever touches a
guest: the /proc parsers on canned lines, the bpftool output parsers
across every shape the tool versions print, the contract evaluation
and the ledger rows, the window and anchor math, the injector byte
shapes, and the report rendering's sentinel contract. No kernel, no
binary, no privileges — this battery runs on any machine with a
python3, which is exactly what makes the local gate honest: the same
battery rides the CI pull-request lanes without a KVM seat.

Run:
  python3 scripts/resource-contract/resource_contract_selftest.py
"""

from __future__ import annotations

import argparse
import json
import os
import struct
import sys

sys.dont_write_bytecode = True

# The sibling modules import (the same directory, no package needed):
# the measurement surfaces from the proc family, the instrument from
# the engine family.
sys.path.insert(0, __file__.rsplit("/", 1)[0] if "/" in __file__ else ".")

from resource_contract_proc import (  # noqa: E402
    CLK_TCK,
    PAGE_SIZE,
    bytes_to_mb,
    cpu_percent,
    kb_to_mb,
    parse_bpftool_bytes,
    parse_stat_field,
    read_stat,
    read_status_rss,
)
from resource_contract import (  # noqa: E402
    RRC_REPORT_BEGIN,
    RRC_REPORT_END,
    Injector,
    Ledger,
    Sample,
    Sampler,
    anchor_spread_kb,
    window_cpu_pct,
    window_rss,
    write_report,
)
from resource_contract_smaps import (  # noqa: E402
    parse_smaps,
)


def self_test() -> int:
    failures: list[str] = []

    def check(name: str, ok: bool, detail: str = "") -> None:
        if ok:
            print(f"  ok: {name}")
        else:
            failures.append(name)
            print(f"  FAIL: {name} ({detail})")

    # The /proc/<pid>/stat parser: the canned list places each value
    # at the exact index the parser reads (rest[0] is the state; the
    # parser's rest[i] is field i+3 after the comm split), with a
    # comm carrying a space — the one safe parse rides the LAST ')'.
    # The line carries 50 rest fields (it ends at field 52,
    # exit_code) — the shape every measured kernel prints; the
    # context switches do NOT live here.
    rest = ["0"] * 50
    rest[0] = "R"      # state (field 3)
    rest[7] = "10"     # minflt (field 10)
    rest[9] = "45"     # majflt (field 12)
    rest[11] = "30"    # utime (field 14)
    rest[12] = "20"    # stime (field 15)
    rest[17] = "8"     # num_threads (field 20)
    line = "12345 (zy lax ion) " + " ".join(rest)
    stat = parse_stat_field(line)
    check("stat parser: utime", stat is not None and stat["utime"] == 30)
    check("stat parser: stime", stat is not None and stat["stime"] == 20)
    check("stat parser: minflt", stat is not None and stat["minflt"] == 10)
    check("stat parser: majflt", stat is not None and stat["majflt"] == 45)
    check("stat parser: threads", stat is not None and stat["threads"] == 8)
    check("stat parser: malformed", parse_stat_field("junk") is None)
    check("stat parser: short", parse_stat_field("1 (x) R 2 3") is None)
    # The real-file witness: the parser MUST read this host's own
    # /proc/<pid>/stat — the false-dead bug class the first CI round
    # caught (a canned line that disagreed with the real shape).
    with open(f"/proc/{os.getpid()}/stat", encoding="utf-8") as _fh:
        _own = _fh.read()
    check("stat parser: the real self line parses",
          parse_stat_field(_own) is not None)
    check("stat reader: the real self process reads",
          read_stat(os.getpid()) is not None)
    check("status reader: the real self process reads",
          read_status_rss(os.getpid()) is not None)

    # The bpftool parsers: every output shape the tool versions print.
    check("bpftool modern memory",
          parse_bpftool_bytes("memory: 12288\nflags: 0x1") == 12288)
    check("bpftool mid-era memlocked",
          parse_bpftool_bytes("memlocked: 4096") == 4096)
    check("bpftool pages",
          parse_bpftool_bytes("pages: 3") == 3 * PAGE_SIZE)
    check("bpftool none", parse_bpftool_bytes("flags: 0x1") is None)

    # The math helpers: the tick-to-percent law and the unit moves.
    check("cpu percent: one core over one second",
          abs(cpu_percent(2 * 100, 2.0) - 100.0) < 1e-9
          if CLK_TCK == 100 else True, f"CLK_TCK {CLK_TCK}")
    check("cpu percent: zero wall", cpu_percent(100, 0.0) == 0.0)
    check("kb to mb", abs(kb_to_mb(5120) - 5.0) < 1e-9)
    check("bytes to mb", abs(bytes_to_mb(4 * 1024 * 1024) - 4.0) < 1e-9)

    # The injector byte shapes: the exact structs the kernel parses.
    dev = Injector._user_dev()
    check("uinput_user_dev shape", len(dev) == 1116, f"{len(dev)} bytes")
    check("input_event shape",
          len(struct.pack("qqHHi", 0, 0, 1, 30, 1)) == 24)
    inj = Injector("selftest", 5.0)
    check("injector period", abs(inj.period - 0.2) < 1e-9)
    check("injector zero rate period", Injector("x", 0.0).period == 0.2)

    # The ledger: the contract rows and the verdict arithmetic.
    ledger = Ledger()
    ledger.contract("unit", "< 5.0 MB", "4.9 MB", True)
    ledger.contract("unit2", "< 5.0 MB", "5.1 MB", False)
    check("contract pass row", ledger.contracts[0]["verdict"] == "PASS")
    check("contract fail row", ledger.contracts[1]["verdict"] == "FAIL")
    check("fail count", ledger.fails == 1)
    ledger.result("row", "PASS")
    ledger.result("skiprow", "SKIP", "named reason")
    check("skip never fails", ledger.fails == 1)
    ledger.result("badrow", "WEIRD")
    check("unknown status reads FAIL", ledger.fails == 2)

    # The window math: honest windows and dishonest ones.
    t = 100.0
    samples = [
        Sample(t, 0, 1000, 1000, 0, 0, 0, 1, True),
        Sample(t + 1.0, 20, 1100, 1100, 10, 5, 0, 1, True),
        Sample(t + 2.0, 60, 1050, 1100, 20, 10, 0, 1, True),
    ]
    pct, honest = window_cpu_pct(samples)
    check("window cpu honest", honest)
    expected = cpu_percent(60, 2.0)
    check("window cpu value", abs(pct - expected) < 1e-6,
          f"pct {pct:.2f} expected {expected:.2f}")
    peak, hwm = window_rss(samples)
    check("window rss peak+hwm", peak == 1100 and hwm == 1100)
    dead = [Sample(t, 0, None, None, 0, 0, 0, 0, False)]
    _pct, honest2 = window_cpu_pct(dead)
    check("dead window dishonest", honest2 is False)
    _p2, _h2 = window_rss(dead)
    check("dead window no rss", _p2 is None)

    # The anchor stability triple: the LTS reading's arithmetic.
    spread, rows = anchor_spread_kb(samples, t, (0.0, 1.0, 2.0))
    check("anchor spread value", spread == 100, f"spread {spread}")
    check("anchor rows count", len(rows) == 3)
    spread2, _rows2 = anchor_spread_kb(samples, t + 50.0, (0.0, 1.0))
    check("anchor spread unreachable", spread2 is None)

    # The smaps decomposition: the per-name aggregation the warmup
    # instrument logs (canned smaps text — two segments of one image
    # aggregate, the anon class names itself, unknown rows drop).
    canned = (
        "7f0000000000 r-xp 00000000 08:01 123  /usr/bin/zylaxion\n"
        "Rss:                 512 kB\n"
        "Anonymous:             0 kB\n"
        "Private_Clean:       512 kB\n"
        "7f0000100000 rw-p 00000000 00:00 0\n"
        "Rss:                 128 kB\n"
        "Anonymous:           100 kB\n"
        "Private_Dirty:       128 kB\n"
        "7f0000200000 r--p 00100000 08:01 123  /usr/bin/zylaxion\n"
        "Rss:                 256 kB\n"
        "Private_Clean:       256 kB\n"
        "7f0000300000 rw-p 00000000 00:00 0   /memfd:sound (deleted)\n"
        "Rss:                  60 kB\n"
        "Anonymous:            60 kB\n"
        "Size:                400 kB\n"
        "Rss:                   4 kB\n"
    )
    dec = parse_smaps(canned)
    check("smaps parses names", len(dec["mappings"]) == 3,
          f"got {len(dec['mappings'])}")
    top = dec["mappings"][0]
    check("smaps aggregates per name",
          top["name"] == "/usr/bin/zylaxion" and top["rss_kb"] == 768,
          f"top {top}")
    anon = dec["mappings"][1]
    check("smaps anon class named", anon["name"] == "[anon]"
          and anon["anon_kb"] == 100 and anon["private_kb"] == 128,
          f"anon {anon}")
    named = [m for m in dec["mappings"] if "memfd" in m["name"]]
    check("smaps joins spaced names", len(named) == 1
          and named[0]["name"] == "/memfd:sound (deleted)",
          f"got {named}")
    check("smaps carries the raw header line",
          named[0]["line"].startswith("7f0000300000"),
          f"got {named[0]['line'][:40]}")
    check("smaps total", dec["total_rss_kb"] == 960,
          f"total {dec['total_rss_kb']}")
    check("smaps empty text is honest", parse_smaps("") == {})

    # The sampler: the window slice and the thread's lifecycle.
    sampler = Sampler(0, 1000)
    sampler.samples = samples
    check("sampler window slice", len(sampler.window(t, t + 1.0)) == 2)
    sampler.halt()  # no thread started; must not raise

    # The report rendering: the fenced JSON and the verdict sentinel.
    led2 = Ledger()
    led2.result("row", "PASS")
    led2.contract("c", "< 1 MB", "0.5 MB", True)
    lines: list[str] = []

    class Cap:
        def write(self, text: str) -> None:
            lines.append(text)

        def flush(self) -> None:
            pass

    saved = sys.stdout
    sys.stdout = Cap()  # type: ignore[assignment]
    try:
        write_report(argparse.Namespace(
            report="/tmp/rrc-selftest.json", binary="unit-binary",
            user="zed", sample_ms=50,
        ), led2, sampler, {"probe": True})
    finally:
        sys.stdout = saved
    blob = "".join(lines)
    check("report fence", RRC_REPORT_BEGIN in blob and RRC_REPORT_END in blob)
    check("report verdict sentinel", '"verdict":"PASS"' in blob)
    begin = blob.index(RRC_REPORT_BEGIN) + len(RRC_REPORT_BEGIN)
    end = blob.index(RRC_REPORT_END)
    one_line = blob[begin:end].strip().splitlines()[0]
    try:
        doc = json.loads(one_line)
        check("fenced json parses", doc["extra"] == {"probe": True})
    except (ValueError, IndexError) as exc:
        check("fenced json parses", False, str(exc))
    try:
        with open("/tmp/rrc-selftest.json", encoding="utf-8") as fh:
            doc2 = json.load(fh)
        check("report file parses", doc2["verdict"] == "PASS")
    except (OSError, ValueError) as exc:
        check("report file parses", False, str(exc))

    if failures:
        print(f"RRC-SELFTEST: FAIL ({len(failures)})")
        return 1
    print("RRC-SELFTEST: PASS")
    return 0


if __name__ == "__main__":
    sys.exit(self_test())
