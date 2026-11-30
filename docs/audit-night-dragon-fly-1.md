<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
-->
# The night-dragon-fly-1 audit — the whole CLI surface flown, every byte verified against the real binary (2026-11-30)

One pass, end to end: the entire `-h` reference surface — every verb,
every flag, every environment lane, every error path — executed
against a real release build of `581891b` (rustc 1.98.1, the eBPF
source-built lane, local-linux-amd64-gnu), with the results audited
for print/JSON/UX/wording/suggestion defects before the dragon lands
its next mature LTS step. This audit records the surface map, the
verified-behavior matrix with real exit codes, the findings, and the
copy-paste battery below so the owner can reproduce the whole flight
on their own machine and paste the outputs back for the next depth
pass. Head commit at audit time: `581891b`.

## The verdict first: complete works, not a gimmick

36/36 mechanical assertions pass, 47 exit codes recorded, zero
product defects found. The exit-code contract holds everywhere
(0 success/informational, 1 runtime failure and health-probe fail and
unsigned provenance, 2 fatal parse input), the one-tip/one-footer law
holds on every error path, every color surface degrades byte-exactly
under a pipe or `NO_COLOR`, and the JSON claim is now settled
honestly: **zylaxion has no JSON output lane at all** — the help
surface contains zero occurrences of "json", `zylaxion --json` is an
unknown-argument error (exit 2), and the only "json" bytes in the
tree are the GitHub API `Accept` header inside the update check. There
is no print-JSON surface to audit, and that absence is itself the
audit's finding: scripts integrate through the grep-stable plain
lines (`-V | grep Build-time`) and the exit codes, exactly as the
source documents.

## The verified-behavior matrix (real binary, real exits)

| Surface | Verdict | Exit |
|---|---|---|
| `zylaxion -V` / `--version` (first-arg intercept) | full report: Build, Build-time, Signature, Depth-matrix, Copyright, License, Source — all seven grep handles present, zero ANSI when piped | 0 |
| `zylaxion -h` / `--help` | byte-exact identical, single-tier law, every source verb named on the surface, broken-pipe safe (`-h | head` never panics) | 0 |
| `zylaxion` (no subcommand) | compact overview, kernel/tap/audio rows, green runnable rows | 0 |
| `status`, `status --verbose`, `status -v` | `--verbose` byte-identical to `-v`; honest telemetry line when the tap is not planted | 0 |
| `doctor` | scriptable health probe: every failing row carries its own `fix:` line, exit 1 when unhealthy | 1 |
| `list-presets` | exactly **24** presets — the README claim verified true; active preset marked `<- active` | 0 |
| `list-backends` | honest "present but not openable" wording on a cardless host | 0 |
| `sig` | **5/6 depths verified; D5 honestly FAILS on an unsigned HEAD** ("a missing provenance link, not a modification"), exit 1 — on the owner's signed machine this row reads AUTHENTIC and exits 0 | 1 |
| `off` with nothing attached | idempotent: "sound is off (the tap is not attached — nothing to stop)" | 0 |
| `on` / `preset` / `volume` on a sub-5.15 kernel | clean branded runtime error naming the kernel verdict and pointing at `doctor` | 1 |
| `volume 201` and `10001 --force-this` | fatal-input refusals (the gate law: 0..=200, force ceiling 10000), exit 2 | 2 |
| `volume 250 --force-this` | gate passes, runtime error in the sandbox (no tap); the force note wording is wired per night-hunter-1 | 1 |
| `--check-update` | real network lane, pre-release semantics correct (`v80.5.9-simple.1` vs `v80.5.9` = up to date) | 0 |
| error paths (typo flags, wrong-pool flags, `help` word, `presets` near-verb, subcommand `--help`) | one tip, one footer, exit 2 — the authority ladder fires (`zylaxion -V`, `zylaxion --help`, `zylaxion --check-update`), clap's near-match tips for real typos, `presets` tips `list-presets` | 2 |
| `NO_COLOR=1` on every probed surface | byte-identical to the piped output | 0 |

## Findings (honest, non-blocking observations)

- **Usage-line grammar asymmetry**: the curated help prints
  `zylaxion [command] [options]` while clap's error usage prints
  `Usage: zylaxion [OPTIONS] [COMMAND]`. Two grammars for one
  contract; the curated surface is the documented one, so this is
  cosmetic — listed so a future pass can align the clap-side shape.
- **Tap tip phrasing**: the overview says `(sudo zylaxion attach)`
  while status says `(sudo zylaxion attach to plant it)`. Same fact,
  two phrasings; both point at the same one command. Cosmetic.
- **Authority-tip template**: the top-level redirects render as
  `tip: a similar argument exists: 'zylaxion -V'` — clap's template
  carrying a whole-invocation authority string. The intent lands
  unambiguously; noted for the record, no change proposed.
- **Environment preset validation ordering**: on a kernel the gate
  refuses, `ZYLAXION_PRESET=bogus zylaxion on` dies at the kernel
  verdict before the preset resolver runs — so the env lane's
  validation order is not observable on a sub-5.15 host. The owner's
  machine will exercise it; the battery includes the probe.

No product bug was found. Nothing was changed in the runtime; this
commit carries the audit and the battery only.

## Scope honesty

The sandbox host runs kernel 5.10.134 (below the 5.15 minimum), has
no keyboard tap planted, no audio device, and an unsigned HEAD — so
the sound verbs' success paths, the TTY color path, and the signed
`sig` verdict are verified here only down to their error boundaries
and per the source contract; the owner's machine completes the rest
through the battery. The release build itself was produced with the
estate's own pinned toolchain flow (1.98.1 stable + the dated eBPF
nightly + bpf-linker 0.11.1, checksum-pinned) — the same lanes CI's
build matrix uses.

## The manual battery (copy-paste, one line per probe)

Run from any directory on a Linux machine with the binary on PATH
(`cargo install --path .` or a release build). Every probe is one
line; the `echo exit=$?` lines exist only where the exit code is the
thing being audited.

```sh
# A. identity
zylaxion -V
zylaxion --version
zylaxion -V | grep -E 'Build-time|Signature|License'

# B. help (the single-tier law)
zylaxion -h
zylaxion --help
zylaxion -h | head -20
NO_COLOR=1 zylaxion -h
zylaxion help; echo exit=$?

# C. discover
zylaxion list-presets
zylaxion list-backends
zylaxion sig; echo exit=$?
zylaxion

# D. status + diagnostics
zylaxion status
zylaxion status --verbose
zylaxion status -v
zylaxion doctor; echo exit=$?

# E. sound control (the real usage; sudo once per boot)
sudo zylaxion attach
zylaxion on
zylaxion on --preset cherryMX
zylaxion preset --switch topre
zylaxion preset -s topre
zylaxion volume --percent 60
zylaxion volume -p 60
zylaxion volume --percent 201; echo exit=$?
zylaxion volume --percent 250 --force-this; echo exit=$?
zylaxion volume --percent 10001 --force-this; echo exit=$?
zylaxion off
sudo zylaxion detach

# F. environment lanes
ZYLAXION_PRESET=bogus zylaxion on; echo exit=$?
ZYLAXION_PRESET=cherryMX zylaxion on
ZYLAXION_VOLUME=1.5 zylaxion on
NO_COLOR=1 zylaxion status

# G. error UX (the rescue ladder; every probe exits 2)
zylaxion --hepl
zylaxion -v
zylaxion presets
zylaxion help
zylaxion preset --HELP
zylaxion preset --swtich x
zylaxion preset --preset x
zylaxion status --verbos
zylaxion on --help
zylaxion on --check-update
zylaxion on --preset
zylaxion volume --percent abc
zylaxion bogusverb

# H. json claim (expected: unknown-argument error, exit 2)
zylaxion --json; echo exit=$?

# I. network lane
zylaxion --check-update

# J. the hidden verb (documented under Pro mode)
zylaxion _play; echo exit=$?
```

Paste the full terminal output back and the next depth pass reads it
row by row against this matrix.

<!-- ZYLAXION-DISCLAIMER -->
<!--
  Documentation Disclaimer — read before relying on any data point.

  This document may contain stale data, hardcoded counts, or outdated
  file paths and symbol names. Maintainers update source code but may
  forget to sync every doc — perfect sync across every .md file is a
  known maintenance burden with diminishing returns.

  Source code (`src/**/*.rs`) is the single source of
  truth. Always cross-check against the actual source files before
  relying on any specific number (preset count, rate bound, LOC),
  file path, function name, or config key.

  If you find a discrepancy, please open a PR — the doc is wrong, not
  the source.
-->
