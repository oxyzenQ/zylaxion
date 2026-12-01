<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
-->
# The night-zen-lts-Z-4 audit (2026-12-01)

Depth audit of the sharpest skill — the Zactrix engine and the claims
battery that pins it. The question, as always: complete works or
gimmick? The method here is the strictest one available: the
instruments were RUN on this host against a fresh release build, and
their live rows were diffed against the committed corpus and the
committed audit doc. Nothing was trusted from prose. Head commit at
audit time: `f7164cc` (the night-zen-lts-Z-3 commit, v80.5.12 line).

## The instruments, run live (the evidence)

1. **The golden corpus gate (`zactrix-golden.sh`): PASS.** The full
   rates-parity corpus re-rendered on this machine: baseline 144
   rows, live 144 rows, unchanged 144, changed 0, missing 0, added
   0 — every committed render row is byte-identical. The sound IS
   the bytes, on every arch (night-frontier-Z5's own words, now
   proven on a third-party-class container: Alpine-family, glibc,
   2-core x86_64). PROOF 2 inside the same run: the voice-lifetime
   law (the exact c^(R/S) measurand) holds on 24 of 24 presets
   across 44.1/48/88.2/96/192 kHz within the 0.5% law, and every
   per-rate render is byte-stable in-run.
2. **The tamper-sig probe (`tamper-sig-probe.sh`): 2/2 arms PASS.**
   The control arm proves an unsigned HEAD reads honestly UNSIGNED
   with the D5 commit-signature row failing BY NAME; the tamper arm
   flips one byte of the embedded tap object at offset 220660 and
   the sig surface refuses it — exit 2, the D4 tap-object row
   failing with both digests named. The ring-0 asset is inside the
   self-verification circle on the exact binary a user would run.
3. **The per-preset verifier (`zactrix-verify.sh`), five presets
   spanning the space (technical, topre, whisper, clicky,
   ibm_model_m): every verdict matches the committed audit doc.**
   The headline check: the whisper row measured `0 | 0.000 | 0 |
   +43.6 | C` — docs/ZACTRIX_AUDIT.md's table carries the exact
   same numbers. technical and clicky land tier B, topre and
   ibm_model_m tier A, whisper tier C — and the tier rule (A = all
   four in band, B = two or three, C = zero) with the four
   documented C-tier identity shapes (whisper, rotary_encoder, and
   friends: "extremely quiet, short decay" is supposed to measure
   zero drift) explains every OUT mark. No drift, no stale doc, no
   gimmick.

The honest skip: `zactrix-footprint.sh` (PROOF 6, the RSS/threads/
fd footprint) needs a live attached tap — root, bpffs pins, an
input device — none of which a container offers; the lane is the
owner-machine ritual and was not faked. The Kani proof lanes ride
CI (`kani.yml`) where the verifier is installed.

## The hot path, audited for gains (the verdict: peak — skip)

The obvious candidate was `det_tan` (the prewarp): it calls
`det_sin(x) / det_cos(x)`, and each computes BOTH polynomials then
picks one — one quadrant reduction and two Horner evaluations
redundant per call, halvable by construction with bit-identical
output (same operands, same division). Verified against the render
loop, the candidate DIES on the frozen-coefficient lane
(night-depth-hardening-1): the coefficients travel only for the
~3-5 ms onset, the travel bound freezes them at the quarter-bucket,
and "the tan() call plus the a1/a2/a3 derivation leave the per-sample
loop for the whole voice tail" (`src/profiles/mechanical/render.rs`).
The redundancy therefore costs roughly two dozen Horner evaluations
per keystroke — microseconds, on the order of one ULP of audible
time. Changing a certified, golden-pinned, Kani-harnessed module for
that is the exact over-engineering the task says to skip. The win
the engine already carries (the freeze lane) is the real one.

## The carried residuals (unchanged, with their lanes)

1. The loaded-vs-built byte hash confirmation (root host + bpftool)
   — needs an attached tap; this container cannot attach.
2. The six Zactrix proof wrappers on an audio-capable host — only
   the owner's ears close those.
3. The 25-second attach-path sleep — unreproduced; needs attach.
4. The R8/R10 soak-silence split — needs attach + soak.
5. The installed-handover-unit refresh on existing hosts — install
   lane's job.

None is closable from inside this sandbox; all five keep the lanes
that own them, unchanged from the accepted ledger.

## The verdict

The sharpest skill is real and reproducible: the corpus is
byte-stable on a machine its authors never touched, the tamper
circle closes on the shipped binary shape, the verify rows match
the committed doc to the digit, and the hot path is already
optimized by a mechanism (the frozen-coefficient lane) that makes
further tuning a net negative. Peak — the honest skip is the
deliverable here, plus this record.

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
