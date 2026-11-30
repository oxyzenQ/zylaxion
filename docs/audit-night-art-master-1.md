<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
-->
# The night-art-master-1 audit — the master identity becomes a frozen, gated evidence set (2026-11-30)

One standard, completed in depth: the estate already carried the
three-lane signature sidecars over the live `assets/` bytes
(night-art-master-1, 2026-11-29), but the mature sibling reference
(zejtron) holds one more layer zylaxion lacked - a provenance record
built from git-pinned bytes, a byte-identity freeze on the master,
and a gate that fails the build when either drifts. This audit
records the honesty check that opened the work (verify the existing
lanes are real, not a gimmick), the three commits that closed the
gap, and the mechanical proof that the new gate is not decorative.
Head commit at audit time: `c3ced02`; this document lands as the
third commit of the task.

## The honesty check: what existed, verified rather than trusted

The existing sidecar lanes (`assets/signature.b3sum`,
`signature.sha512sum`, `signature.shake256`, seven tracked assets)
were recomputed with independent implementations: BLAKE3 via the
`blake3` Python package against the `b3sum` CLI's manifest, SHA-512
via `sha512sum -c`, SHAKE256 via the pinned
`hashlib.shake_256(data).hexdigest(64)` call. Verdict: all 21
digests across the three lanes match the bytes - the existing
registry is real. The zejtron reference evidence was verified the
same way (all three lanes, plus the byte-identity `cmp` of its
selected master against its active asset) before anything was
copied from its pattern.

What the comparison against the mature reference found missing here:

- no `IP-EVIDENCE/` provenance record - the raw pick and the two
  superseded master states lived only in git history;
- no byte-identity freeze - nothing failed the build if the active
  master and any archived copy diverged;
- no enforcement seat - the sidecar lanes had no gate; a silent
  re-encode would not fail anything until a human ran the check.

## What shipped

**Commit 1 - the provenance record** (`IP-EVIDENCE/`, 13 files): the
raw artwork pick extracted verbatim from `22a731e`
(`00-original-master/`), the two superseded master states from
`0db8070` and `2543e0e` archived under `01-design-iterations/`, the
approved master mirrored byte-identically under `02-selected-master/`,
the human record, the decision log, and the conversion recipe pinned
to commits under `03/04/05`, the commit-pinned timeline, the README,
and the triple-hash manifests over the nine evidence files, written
by the one recalculation recipe (`scripts/dev/generate-evidence-manifests.sh`).

**Commit 2 - the enforcement seat**: `scripts/gates/check-evidence-hashes.sh`
(structure, three lanes, master byte-identity), wired as gate-keepers
section 15 with the wholesale skip contract (b3sum or python3 absent
locally warns and skips), and the CI seat installs pinned b3sum 1.8.7
(sha256-pinned download) in the Dragon Guard - Gate-keepers lane so
the lane never sleeps on a push.

**Commit 3 - the governance page and the docs sync**:
`docs/MASTER-ASSET-GOVERNANCE.md` states the permanent standard;
BRANDING's immutable-master section now points at the in-repo
provenance record and its gate; the signature-assets page's chronology
gains this completion row; the README's trademark seat names where
the Marks' provenance lives. `assets/tools.md` already carried the
digest-refresh ritual under this task's name - it stays, and the two
registries it serves are now cross-referenced from the governance page.

## Verification

- **Positive**: the gate passes on the intact tree - structure (12
  files + the active master), BLAKE3 lane 9/9, SHA-512 lane 9/9,
  SHAKE256 lane 9/9, and the `cmp` byte-identity of the frozen master
  with `assets/zylaxion-original-logo-2026.png`.
- **Negative (the anti-gimmick proof)**: a tampered evidence byte
  (one appended line on `IP-EVIDENCE/timeline.md`) fails the gate by
  name (`BLAKE3 lane mismatch`); the file is restored byte-identical
  (`cmp` against the committed blob) and the gate passes again.
- **Lint seats**: `bash -n` on both scripts, workflow YAML parses,
  `yamllint -c .yamllint` clean on the edited workflow, `codespell`
  clean on every changed file, the disclaimer-placement gate accepts
  the new markdown, all file modes land 644/755 (the new gate script
  100755, shebang parity).
- **Honest scope notes**: no runtime code was touched, so the
  benchmark lane does not apply (the QCC rule exempts docs/evidence
  work); `cargo` is absent on the local machine, so `build.sh
  check-all` and the wholesale gate's compile-dependent seats ride
  CI's Dragon Guard lanes, which enforce the same contract on every
  push.

## The chronology this system now freezes

| State | Commit | Bytes |
|---|---|---|
| Raw pick | `22a731e` (2026-06-17) | 1,638,174 |
| Master, first active state | `0db8070` (2026-10-26) | 1,383,958 |
| Master, first upgrade | `2543e0e` (2026-10-29) | 1,542,813 |
| Master, final upgrade (the frozen master) | `ba32e02` (2026-11-02), carried by release v80.5.9 at `15e86a0` | 1,347,996 |

Every state shares the 1254x1254 canvas; the approved master's bytes
are pinned by the lanes, not by a re-rendering claim. From this
commit forward the identity is immutable by rule and by gate: any
edit to the selected master, its active copy, or any evidence byte
turns the build red before it can reach `main`.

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
