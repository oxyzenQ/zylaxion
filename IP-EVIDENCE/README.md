<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
-->

# The IP-EVIDENCE system

This directory is the project's provenance record for its master
identity, organized under the owner's asset-governance standard
(`docs/MASTER-ASSET-GOVERNANCE.md`): one approved master, immutable,
with a verifiable creation history kept beside the code it belongs to.

The layout:

- `00-original-master/` - the original artwork bytes as they entered
  the repository's history (the raw pick, extracted verbatim from the
  commit that carried it).
- `01-design-iterations/` - superseded visual states, archived rather
  than deleted (the archive policy, section 4 of the governance
  standard); the git history remains the canonical chronology, these
  files are the self-contained snapshot.
- `02-selected-master/` - the one selected master, byte-identical to
  the active asset; the gate `scripts/gates/check-evidence-hashes.sh`
  fails the build the moment these two diverge.
- `03-human-design-contributions/` - the human decisions that shaped
  the identity, recorded with their commit pins.
- `04-prompts-and-decisions/` - the decision log in chronological
  order (the prompts-and-decisions seat of the standard).
- `05-source-files/` - the deterministic conversion recipe that
  documents how the master is produced from the original artwork.
- `manifests/` - the triple-hash manifests: BLAKE3, SHA-512, and
  SHAKE256 (64-byte output), one lane per algorithm family. The three
  manifests exclude each other by design; every other file under
  `IP-EVIDENCE/` (nine files) is covered by all three.
- `timeline.md` - the chronological record, pinned to commits.

Verification is mechanical and does not trust this page: run
`bash scripts/gates/check-evidence-hashes.sh` (also gate-keepers
section 15), or recompute any lane by hand from the manifest format
documented inside each manifest file. The active asset set carries its
own sidecar lanes (`assets/signature.b3sum`, `signature.sha512sum`,
`signature.shake256`) - the two registries pin different bytes: the
sidecars pin the live `assets/` estate, these manifests pin the
provenance record.

What this system proves, and what it does not: hashes and commit
chronology establish file integrity and a supporting timeline. They
do not, by themselves, guarantee the outcome of a legal ownership
dispute - the standard's own honesty note, repeated here so no reader
over-trusts the mechanism.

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
