<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
-->
# zylaxion QA Record

Owner QA rounds and ask-mode sessions: the owner asks, the answer is
researched against the source tree before it is written. Every claim
below was verified against the code at the time of writing (the
night-improve-13 session), and each answer names the
file it came from — this record is evidence, not opinion. Questions
arrive in the owner's own words (translated; the repo is
English-only) and are kept focused: one question, one honest answer,
no padding.

---

## Q1 — How big is the dependency tree, and what is the no-bloat policy?

The package resolves to **132 lockfile crates** (`Cargo.lock`
external count, re-measured at the night-signature-advanced-1 pass; the
67-package
`cargo tree --workspace` count was taken at commit 39586b4, right
after night-improve-21 collapsed the six-crate workspace), and
the standing contract is
that every one of them earns its place:

- **No time crates.** Any wall-clock need is answered by the std clock
  plus Howard Hinnant's `civil_from_days` algorithm — the runtime twin
  lives in `src/info/clock.rs` (log stamps) and the
  compile-time twin in `build.rs` (the `Build-time:`
  stamp). env_logger runs with `default-features = false` because its
  default timestamp feature transitively pulled the jiff tree
  (`Cargo.toml`, night-improve-13).
- **No regex crates in the build graph.** env_filter's regex feature
  went with the same change; RUST_LOG keeps the standard
  comma-separated directive syntax, which was always the documented
  surface.
- **No mock, no async runtime, no HTTP framework — and no socket.**
  The control plane has no protocol at all (night-improve-23): the
  pinned BPF maps are the only control surface; the update check is
  the one deliberate network surface.

When a dependency cannot avoid being pulled (a transitive requirement
of a hardware lane), the honest move is to shrink the feature set
that activates it, not to add a second crate doing the same job.

## Q2 — What exactly does `-V` / `--version` print, and why that shape?

The zelynic reference contract
(`src/cli/`, night-improve-13):

```
zylaxion: v<version>
Keyboard sound for Linux, decided in the kernel, synthesized in pure math. A passive eBPF input tap hears every keystroke; the zero-sample procedural engine voices it. Boring and stealth.
Build: local-linux-amd64-gnu (<short-sha or unknown>)
Build-time: YYYY-MM-DD HH:MMZ
Signature: Pure eBPF builtin — Official Build by rezky_nightky (oxyzenQ)
Depth-matrix: fp=<16-hex> status=verified anchor=b3:<64-hex> layers=d0:masked-words,d1:masked-words,d2:dual-fingerprint,d3:blake3-anchor (runtime depths; d4/d5 ride zylaxion sig)
Copyright (c) 2025-2026 rezky_nightky (oxyzenQ)
License: AGPL-3.0-only OR Commercial
Source: https://github.com/oxyzenQ-systems/zylaxion
```

- The `Build:` label comes from the canonical label chain
  (`src/info/build.rs`): the `ZYLAXION_BUILD` env
  stamp when a release lane exports one (`pro-<shape>` for a
  downloaded release, `local-pro-<shape>` for an alias build), else
  the compile-time arch+libc detection under the `local-` marker
  (`local-linux-amd64-gnu` for a plain build).
- The `Build-time:` stamp is computed in `build.rs` by the Hinnant
  algorithm — UTC-only, no timezone database in the binary, identical
  across build hosts.
- Two surfaces, one body: the first-arg `-V`/`--version` intercept
  renders the brand header in purple on a TTY
  (`src/main.rs`), and clap's own version path shares
  the same `version_body()` — the tests in `cli.rs` pin the line set
  and the ordering so the surfaces cannot drift.

## Q3 — What does `doctor` check, and can it fail a script?

`src/commands/info/doctor.rs`, four sections:

1. **Build facts** — version, commit, variant, build time, rustc,
   profile (compile-time truth, never counts against the verdict).
2. **Kernel / eBPF capability** — the probe in `doctor_kernel.rs`
   reports the BTF/tracing posture, the bpffs pin state, and the
   input-tap verdict; a hostile or missing kernel surface fails the
   station with the exact fix.
3. **`XDG_RUNTIME_DIR`** — the audio server's socket directory is
   resolved here; missing or unwritable is a failure with the export
   fix. zylaxion itself writes no socket or lock file anywhere (the
   no-IPC law, night-improve-23).
4. **Audio server** — probe of the default output device through
   cpal; the doctor opens the device, so a dead audio server fails
   the report.

The exit code reflects the hard checks (the kernel/eBPF capability
station, `XDG_RUNTIME_DIR`, and the audio-server probe), so
`zylaxion doctor` is scriptable as a health probe.
The doctor speaks in word verdicts (green/red lanes through
`src/output/mod.rs`), not glyph decorations.

## Q4 — Where does the 600-line law stand today?

`scripts/gates/check-loc.sh` enforces the cap tree-wide, and
`scripts/gates/check-scripts-loc.sh` enforces 1000 lines for every
script under `scripts/`. The no-mercy era (night-improve-18) closed
the debt ledger: the six pre-gate files that carried the
`// LOC_EXEMPT:` marker are split, and the Rust gate honors no
marker — over the cap means SPLIT, the same hour, a pure move with
gates green in between. The scripts cap is the deliberate exception:
its gate honors the `# LOC_EXEMPT:` self-declaration marker for
tracked migration debt (`scripts/gates/check-scripts-loc.sh`; no
file carries the marker today). The same gate enforces the
layout law beside the cap: the package's src/ root holds only its
entry file (main.rs / lib.rs), and every *.rs test file lives under
the package's test/ tree (the Pattern C #[path] wiring), counted
under the same cap.

## Q5 — How do I verify a downloaded release binary?

[docs/VERIFY_RELEASE.md](docs/VERIFY_RELEASE.md) is the walkthrough:
sha512, BLAKE3-256, and SHAKE256 checksums first, then the GPG signature when the release
carries one, then the smoke checks (`zylaxion -V` should print the
Build facts that match the downloaded tarball's platform label).
The release lane builds `x86_64` gnu binaries at the x86-64-v3 and v4
optimization baselines — pick the artifact whose label matches your
CPU (v3: AVX2-era; v4: AVX-512-era); when in doubt, v3 runs
everywhere v4 does. glibc is the only libc the release lane builds —
every artifact is a dynamic glibc build, and that is the whole matrix.
Every artifact self-reports its
platform id through the `ZYLAXION_BUILD` stamp, and the local alias
parity is gate-enforced (`scripts/gates/check-release-parity.sh`).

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
