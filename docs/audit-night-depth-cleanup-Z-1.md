<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
-->
# The night-depth-cleanup-Z-1 audit (2026-12-01)

End-to-end total master depth cleaning of the living documentation and
the commented code — archive excluded, source code = truth, the house
law taken literally: a doc or comment that contradicts the code is
drift, and a fact told in N places is told-once or named as a dated
record. The method: two independent read-only sweeps (one over the
living docs, one over every comment in src/, scripts/, build/, ebpf/,
test/) produced candidate lists; every candidate was VERIFIED against
the actual source before it was believed — and two of the sweeps'
loudest findings were refused by exactly that verification. Head
commit at audit time: `e5a8a18` (v80.5.12 line, all twelve Dragon
Guard lanes green).

## What was verified clean (recorded so the next pass skips it)

The dedup pass found the heavy facts in good shape: the kernel floor
5.15 told identically across 9+ docs (KERNEL_COMPATIBILITY.md is the
named canonical home), the preset count 24 and the 6/3/10/5 breakdown
match the registry exactly, the LOC caps 600/1000 align across six
docs, the gate section cross-references match the 16-section
orchestrator, the attestation-log path, the GPG fingerprints, the
b3sum 1.8.7 pin, and the toolchain pins (1.98.1 stable / nightly-
2026-09-18 / bpf-linker 0.11.1) are identical everywhere they appear.
Path sampling across ~30 doc references found every scripts/, src/,
test/, assets/, .github/ path real — with one exception recorded
below. VERIFY_RELEASE.md verified fully against release.yml. The
comment sweep found ZERO TODO/FIXME/XXX/HACK/dbg!/todo! markers in
scope, ~40 path-like comment references all real, and 20+ night-* tag
claims checked against their code — all correct.

## The doc drift fixed (each verified against source first)

1. **The pin estate was wrong in three places** — the highest-value
   find. ZACTRIX_SECURITY.md said "four pinned maps" (attack-surface
   summary), a TCB row without the notice ring, and a dated 6-pin
   measurement; README's architecture diagram omitted `notices`. The
   truth is `src/ebpf/pin.rs`'s `ALL_PINS`: five maps plus the
   relay program (8 pins, the notice ring and relay joined at
   night-frontier-Z2 B1). Fixed everywhere; the dated Dimension 3
   paste keeps its verdict and gained a currency note naming
   ALL_PINS as the told-once inventory (the tell-once law: the
   code is the one list, the docs point at it).
2. **INNOVATIONS entry 20 called the failure taxonomy "nine-variant"**
   — the enum carries eleven variants (wire codes 1..=10, code 9
   shared), verified by counting the enum in `src/ebpf/attach_error.rs`.
3. **INNOVATIONS entry 1 carried the retired 0.45 ceiling** — the
   code clamps to `FC_CERTIFIED_FRAC = 0.44`
   (`src/profiles/mechanical/mod.rs`, used at render.rs:152/214,
   night-cafe-mclaren-2's law). Both spots fixed to 0.44 with the
   constant named; entry 47's `[0, 0.45*pi]` det_tan certificate is a
   different (correct) bound and stays.
4. **README's release-channel law contradicted the release lane** —
   "five channels, CI rejects any other suffix" vs release.yml's
   hyphen law (night-dragon-maintenance-3: any `-suffix` is a
   pre-release, no channel list exists to maintain). The README now
   states the hyphen law.
5. **MAINTENANCE said "four lock surfaces" two paragraphs after its
   own "five-lock surface" line** — five locks exist on disk (root,
   fuzz/, ebpf/, proofs/, scripts/audit/harness/); the list gained
   proofs/.
6. **GLOSSARY's Dragon Guard family list missed codeql and proofs**
   — 15 workflows exist, the list carried 13 (proofs is entry 56's
   own lane).
7. **RULES.md and QA.md pinned the `-V` Depth-matrix line as the
   exact format while the source appends a runtime-depths suffix** —
   `src/info/signature.rs` prints
   `layers=... (runtime depths; d4/d5 ride zylaxion sig)`; both spec
   blocks now carry it (the doc was wrong per the repo law).
8. **ZACTRIX_LTS's PROOF 3/PROOF 1 described retired mechanisms in
   present tense** — the idle heartbeat retired at night-frontier-Z4
   and the libm transcendentals left the audio path at Z5. The
   certification sentences stand as their-time records and gained
   bracketed currency notes naming the supersession (the honest
   shape: a certification record is not rewritten, it is annotated).
9. **INNOVATIONS entry 40's two-tier golden-gate paragraph survived
   its own correction** — gained a currency note pointing at its own
   tail and entry 47 (strict on every lane since Z5).
10. **INNOVATIONS entry "327 test functions"** — the tree carries 335
    `#[test]` functions (verified by count); fixed.

## The comment drift fixed

- **The retired-heartbeat cluster (the biggest single fix): fourteen
  comments across wake.rs, sound/mod.rs, lifecycle.rs, player.rs,
  orphan.rs, preset.rs, control_watch.rs, bpf_syscall.rs described
  the pre-night-frontier-Z4 100 ms/10 s heartbeat as the LIVE
  mechanism.** The watcher is evented: a forever poll over [the
  notice ring, the wake pipe], zero timer wakeups, a 60 s backstop
  that arms only when the poll set is empty. wake.rs's module doc —
  the fullest statement of the dead shape — was rewritten to the
  history-then-today shape; every other site now cites the evented
  wake and the 60 s backstop. One user-visible log string rode the
  same drift (`control wakeup lane unavailable ... the 100 ms
  heartbeat remains`) and now names the real fallback lanes; the
  test tree pins no snapshot of it (verified before the change).
- `src/ebpf/loader/mod.rs`'s layout map pointed at a nonexistent
  `attach.rs` — the orchestration lives in `orchestrate.rs`.
- `ebpf/src/main.rs`'s header said the events ring carries a
  "16-byte record"; the record is 24 bytes (the ring's own declare
  site, 200 lines below, says so). Comment-only fix in the main
  crate's docs is safe; the ebpf/-tree twin is the recorded residual
  below.
- `src/engine/kani_proofs.rs`: "16-byte path" → 17-byte (the BASE
  constant is `/usr/bin/zylaxion` = 17 bytes + NUL + `_play` + NUL =
  24), and the ±550 gain bound's rationale said "100 percent of the
  5.5x default" — ±550 IS 10000 percent (the `--force-this`
  ceiling), fixed to name the ceiling.
- `src/ebpf/bpf_syscall.rs`: the RawTracepointOpenAttr SAFETY note
  said `pathname@0` — that attr's first member is `name` (the
  ObjPin/ObjGet notes' `pathname@0` are correct and stay).
- The split-record notes that named files which no longer exist as
  files (`sound.rs` → today's `commands/sound/`; `loader.rs` →
  today's `loader/`) now name the surviving module so every split
  note stays verifiable.
- The xenric-1 journal note was told verbatim in three init_logger
  sites — tell once: the full note lives on
  `commands::player::init_logger`, the other two carry pointers.

## The sweep findings REFUSED after verification (recorded honestly)

1. **INNOVATIONS entry 56's proof counts ("eleven properties", "11
   tests pass in 0.02 s")** — the sweep claimed the count had grown
   to 16. Refuted by running the suite live:
   `cargo test --locked --manifest-path proofs/Cargo.toml` reports
   **11 passed in 0.02 s** — the doc was already correct. No edit.
2. **The "six proofs" phrasing (README, FAQ, COMMERCIAL_LICENSE)** —
   flagged as divergence from the nine-instrument shelf. Both values
   are defensible (six = the freeze certification; PROOF 7-9 = the
   e2e family named in ZACTRIX_LTS's own section list), the docs are
   internally consistent about which claim they make, and
   COMMERCIAL_LICENSE is a license document. Left as-is, recorded
   here as the accepted reading.

## The honest residuals (named, not smuggled)

1. **`ebpf/rust-toolchain.toml` and `ebpf/.cargo/config.toml` point
   at a nonexistent `docs/PURE_RUST_EVALUATION.md`.** The pointer is
   real drift, but both files live INSIDE the ebpf/ tree whose blake3
   hash is pinned by `ebpf-prebuilt/manifest.toml` — any edit demands
   a lane regeneration (a maintainer-built object), and rebuilding
   the tap object on a foreign host risks shipping non-canonical
   bytes for a one-word comment fix. The owner should fix it on the
   canonical host (or commit the doc's return); the drift stays
   named here rather than risking the lane.
2. **`ebpf/src/main.rs`'s "16-byte record" header comment** — same
   ebpf/-tree pin logic: the 24-byte truth is documented in the main
   crate and the test pin; the ebpf-side twin waits for the next
   legitimate ebpf/ change.
3. **docs/README.md's doc map** does not name
   MASTER-ASSET-GOVERNANCE.md and TRADEMARK.md (completeness, not
   drift — the map's own disclaimer covers living shape).
4. The doc disclaimer itself says perfect sync is a known burden:
   this pass closes every drift the sweeps found in the living set
   (source = truth, verified per claim); what remains is the named
   residual list above and the archive, which is excluded by the
   task's own law.

## The verdict

The living docs and the commented code now tell one story that the
source backs: every count, path, mechanism and bound checked against
its code, two sweep claims refused where the code or a live run said
otherwise, the dedup done by pointing at the code's one list rather
than by copying values into more prose. The tree's gates and the
unit tree own the green.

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
