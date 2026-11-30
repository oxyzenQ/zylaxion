<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
-->

# The decision log

The identity's decision chain, in order, each pinned to its commit.
The prompts and conversations that produced these decisions live with
the owner's records; the commits below are the repository-side
expression of each decision.

1. **Select the candidate** (commit `22a731e`): the owner's raw
   artwork pick enters the repository as the design candidate
   (`assets/zylaxion-logo-master.png`, 1254x1254).
2. **Establish the active master** (commit `0db8070`): the identity
   moves onto the active master name
   (`assets/zylaxion-original-logo-2026.png`) with the round-corner
   canvas the toolkit documents (`assets/tools.md`); the pick retires
   from the active tree.
3. **Approve the first upgrade pass** (commit `2543e0e`): the master
   state is superseded by the owner's upgraded export.
4. **Approve the final upgrade pass** (commit `ba32e02`): the
   approved master is produced - the bytes active today, carried
   unchanged by release v80.5.9 (`15e86a0`).
5. **Adopt the three-lane asset evidence** (commit `61a3a86`): the
   BLAKE3, SHA-512, and SHAKE256 sidecar lanes pin every active asset
   including the master.
6. **Freeze the identity** (this commit): the master is declared
   permanent under the asset-governance standard; the provenance
   record (this directory's evidence system), the triple-hash
   manifests, and the enforcement gate are installed; the freeze
   becomes a rule the build enforces, not a sentence in a document.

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
