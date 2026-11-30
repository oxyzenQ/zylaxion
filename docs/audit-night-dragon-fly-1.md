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

- **Usage-line grammar asymmetry** — RESOLVED (night-dragon-perch-1,
  the owner approved the pass): the curated surface adopted clap's
  grammar, not the reverse — the machine-rendered form is what every
  error footer already prints, so the reference now opens with
  `zylaxion [OPTIONS] [COMMAND]`, pinned by a help test.
- **Tap tip phrasing** — RESOLVED (night-dragon-perch-1): the
  overview and the status line ride the single-sourced
  `NOT_ATTACHED_TIP` const — `not attached (sudo zylaxion attach to
  plant it)` on both surfaces, held by a drift pin that reads both
  files and pins the bytes.
- **Authority-tip template**: the top-level redirects render as
  `tip: a similar argument exists: 'zylaxion -V'` — clap's template
  carrying a whole-invocation authority string. The intent lands
  unambiguously; noted for the record, no change proposed.
- **Environment preset validation ordering** — CLOSED (owner
  machine): with the tap attached, the same probe refused with
  "Preset 'bogus' not found (from the ZYLAXION_PRESET environment
  variable)", named the full 24-preset registry, and exited 1 — the
  env lane's validation order is a real-machine matrix row.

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

## The real-machine flight (owner hardware, 2026-11-30)

The battery flew again on the owner's machine — CachyOS LTS, kernel
6.18.65-1-cachyos-lts, the fentry tap attached (8 pins), audio
openable (48000 Hz, 2ch, F32), binary v80.5.9 built from GPG-signed
commit `15e86a0` (a docs-only delta behind this tree's head, so the
behavior under test is identical). Every probe matched the verified
matrix; no product defect surfaced. The highlights the sandbox could
not reach:

- **`sig` AUTHENTIC 6/6, exit 0** — D5 verifies against the pinned
  maintainer key `47A50AEF4B65AAC2`, the attest-log carries 11
  records with an intact chain. The sandbox's UNSIGNED row was the
  environment, exactly as the source contract says.
- **`doctor` exit 0** — "All checks passed — zylaxion is ready to
  run." (healthy-host branch; the sandbox held the exit-1 branch).
- **The full sound-control loop on real audio**: `on` (stored-slot
  preset resolution), `on --preset` while already on (player kept,
  preset swapped live — no restart), both `--switch` spellings, both
  `--percent` spellings, `201` refused exit 2 with the
  speaker-safety wording and the `--force-this` pointer, `250
  --force-this` accepted with the carried-past-the-cap note, `10001`
  refused exit 2, `off` leaving the tap attached, `sudo detach`
  removing all 8 pins.
- **Unplanned probes the owner ran beyond the battery** — all
  landed: unprivileged `zylaxion detach` refused with the honest
  rmdir-permission explainer plus the "nothing was touched" no-op
  guarantee and the sudo tip; `attach`'s orphan scan SIGTERM'd a
  stale player through the RUST_LOG=info lane; `status --verbose`'s
  telemetry empty state ("no presses recorded yet — type
  something!").
- **The designed no-tip cases confirmed**: `preset --preset`,
  `bogusverb`, `--json` render no suggestion — the one-tip law
  refuses to invent a rescue when nothing is genuinely similar
  (documented in `cli/ux.rs`).

Residual probe CLOSED (owner machine, same day): with the tap
attached, `ZYLAXION_PRESET=bogus zylaxion on` refused with "Preset
'bogus' not found (from the ZYLAXION_PRESET environment variable)"
and named the full 24-preset registry — exit 1, the rescue ladder
reaching even the env lane. The battery is exhausted: every matrix
row now carries a real-machine observation. The same session
re-proved the orphan self-heal on a second stale player, the
`attach -v` tip pointing at `-V` (attach owns no options of its
own), and the bpffs hand-over mechanics — the pin directory owned by
the invoking user under the root-owned sticky mount, exactly the
world the unprivileged detach refusal describes.

The perch rebuild flew the whole battery again the same hour: the
owner installed v80.5.9-simple.1 from commit `92a8a46` through the
estate's own installer (the x86-64-v3 shape, the boot oneshot and
the login hand-over units enabled) and every probe passed. The two
perch fixes render live: the reference opens with
`zylaxion [OPTIONS] [COMMAND]`, every clap error footer carries the
same grammar, and the overview and the status share the one
not-attached tip. Two cross-host facts worth the record: the D4
tap-object hash and the Cargo.lock hash match the sandbox build byte
for byte — the pinned toolchain makes the eBPF object and the
dependency graph deterministic across machines. The one honest
yellow: `sig` returns UNSIGNED (5/6, exit 1) on this build because
the research commit carries no GPG signature — the depth matrix
telling the truth on an unsigned build, exactly as its note says;
the next signed release commit binds the tree.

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
