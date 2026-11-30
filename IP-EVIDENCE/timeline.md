<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
-->

# The master identity timeline

Every row carries its commit pin, so each fact is checkable against
the repository history instead of this page. Byte counts are the
exact blob sizes at the pinned commits.

| Date | Commit | Event |
|---|---|---|
| 2026-06-17 | `22a731e` | The raw artwork pick (`assets/zylaxion-logo-master.png`, 1,638,174 bytes, 1254x1254) enters the repository history; the pick is the identity's origin state and is archived verbatim under `00-original-master/`. |
| 2026-10-26 | `0db8070` | The identity moves onto the active master name: `assets/zylaxion-original-logo-2026.png` (1,383,958 bytes) enters the tree and the retired pick leaves it; the superseded state archives under `01-design-iterations/` as iteration 1. |
| 2026-10-29 | `2543e0e` | First recorded upgrade pass over the master (1,542,813 bytes); the superseded state archives under `01-design-iterations/` as iteration 2. |
| 2026-11-02 | `ba32e02` | The final upgrade pass produces the approved master (1,347,996 bytes) - the bytes active today at `assets/zylaxion-original-logo-2026.png`. |
| 2026-11-28 | `15e86a0` | Release v80.5.9 carries the approved master unchanged; the branding page pins this release as the master's landing point. |
| 2026-11-29 | `61a3a86` | The asset evidence standard goes three-lane: the signature sidecars (BLAKE3, SHA-512, SHAKE256 at a 64-byte output) pin every active asset, the master included. |
| this commit | this commit | The asset-governance standard is adopted for this project (`docs/MASTER-ASSET-GOVERNANCE.md`): the master is frozen for the project's lifetime, the provenance record is built from git-pinned bytes (this directory), and the triple-hash manifests go under gate enforcement (`scripts/gates/check-evidence-hashes.sh`, gate-keepers section 15). |

From this commit forward, the master identity is immutable by rule
and by gate: any edit to the selected master, its active copy, or any
evidence byte turns the gate red before it can reach `main`.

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
