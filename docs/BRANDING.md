<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
-->
# zylaxion™ — Branding

**Project:** zylaxion
**Author:** rezky_nightky (oxyzenQ)
**Repository:** https://github.com/oxyzenQ-systems/zylaxion
**Contact:** oxyzenQ@proton.me

---

## Name Usage

The project name is **zylaxion** (all lowercase) in every context —
prose, titles, headings, code, CLI output, comments, commit subjects,
and file paths. There is no context where a capital first letter or
an internal capital is correct, including the start of a sentence.

| Context | Format |
|---|---|
| Running text / prose | zylaxion |
| Titles / headings | zylaxion |
| Code / CLI | `zylaxion` (lowercase) |

The one uppercase family that survives is identifiers, never the
name itself: the `ZYLAXION_*` environment variables and build stamps
(`ZYLAXION_BUILD`, `ZYLAXION_BUILD_TIME`, ...), plus the all-caps
banner comment titles heading the scripts/ gate files — shell and
identifier conventions, not brand displays.

Incorrect forms (the name-case gate rejects every one of them):

- a capitalized first letter, or any internal capital, in any
  context — even at the start of a sentence;
- all-caps prose uses outside the identifier family.

Since night-improve-20 the rule is machine-enforced:
`scripts/gates/check-name-case.py` (gate-keepers section 9) scans
every tracked file and path — nothing excluded — and fails the build
on any casing outside the two families above.

## Identity

zylaxion is a premium mechanical keyboard sound synthesizer for Linux.
The brand conveys precision, acoustics, craftsmanship, and zero-leakage privacy.

## Logo

[`assets/zylaxion-original-logo-2026.png`](../assets/zylaxion-original-logo-2026.png)
is the master: 1254x1254 with a 68px corner radius (the recipe in
[`assets/tools.md`](../assets/tools.md)). The README renders it at
width 260px. Its bytes — and every other image and trust anchor in
`assets/` — are pinned by the three-lane evidence sidecars in
[`assets/signature-assets.md`](../assets/signature-assets.md). The
identity's provenance record — the raw pick, the archived iterations,
the byte-identical master twin, and the commit-pinned timeline —
lives under [`IP-EVIDENCE/`](../IP-EVIDENCE/README.md) and is frozen
by [`MASTER-ASSET-GOVERNANCE.md`](MASTER-ASSET-GOVERNANCE.md).

## Immutable Master (LTS Governance)

The master above is the one and only approved master identity,
permanently frozen for the project's lifetime:

- **No redesign** — no regeneration, replacement, or reinterpretation;
  geometry, proportions, emblem, colors, and visual character do not
  move. LTS means no future redesign.
- **Technical conversions only** — format and size changes that
  preserve the original visual identity are permitted; every export
  must reproduce the master, never reinterpret it.
- **The archive is git history, mirrored in-repo** — superseded
  artwork is a commit, and since night-art-master-1 the raw pick and
  the two superseded master states are also archived as files under
  [`IP-EVIDENCE/00-original-master/`](../IP-EVIDENCE/README.md) and
  [`IP-EVIDENCE/01-design-iterations/`](../IP-EVIDENCE/README.md).
  The master landed whole at `15e86a0` (the v80.5.9
  release) and nothing has superseded it since; if a future pass
  ever retires an asset, the commit chain keeps every earlier
  iteration retrievable forever, and the active `assets/` set carries
  only the master.
- **Provenance is time plus bytes** — the commit chain dates every
  change, and the three evidence sidecars
  (`assets/signature.b3sum`, `signature.sha512sum`,
  `signature.shake256`) pin all seven tracked asset bytes including
  the D5 GPG trust anchors; one `b3sum -c assets/signature.b3sum`
  run at the repo root names a swapped or re-encoded logo. The
  repository also carries the provenance record itself
  (`IP-EVIDENCE/`: the human record, the decision log, the conversion
  recipe, the timeline); the owner's private records hold the prompts
  and conversations behind those decisions.
- **The freeze is enforced** — the governance standard
  ([`MASTER-ASSET-GOVERNANCE.md`](MASTER-ASSET-GOVERNANCE.md)) makes
  the freeze a rule the build enforces:
  `scripts/gates/check-evidence-hashes.sh` (gate-keepers section 15)
  verifies the provenance record's three hash lanes and the master's
  byte-identity with its active copy on every run; any edit to a
  master or evidence byte turns the build red before it can reach
  `main`.
- **Scope law** — branding lives in `assets/` and documentation only:
  no image dependencies, no embedded artwork in the kernel, eBPF, or
  runtime components. The binary's identity is the `sig` provenance
  depth system (the `-V` identity matrix), not a picture.
- **The fork boundary rides the same proofs** — a derivative work
  must adopt distinct branding (see Derivative Works below and
  [TRADEMARK.md](../TRADEMARK.md)), and a contribution fork must keep
  the asset bytes digest-identical or name the change in a signed
  commit; see the
  [signature-assets](../assets/signature-assets.md) protocol.

## Color Palette

The zelynic family color contract (night-improve-6). Purple is the branding
color; the semantic tiers below are shared across the toolchain so the clap
surface (`src/cli/styles.rs`) and the application-rendered
output (`src/output/mod.rs`) read as one tool:

| Tier | Value | Used for |
|---|---|---|
| Brand purple | `#A855F7` (bold) | Section headers (`Usage:`, doctor sections) |
| Error red | `#FF5A5A` | The labeled error lane (`zylaxion: error:`) |
| Warning yellow | `#FFEB3C` | The labeled warning lane (`zylaxion: warning:`) |
| Calm grey | `#8B8B8B` | Grammar tier: passive suggestions (`tip:`, `hint:`, `fix:`) |
| Status green | `#50FA7B` | Affirmative verdicts and runnable tips |

Color renders only on a terminal (`NO_COLOR` and `CLICOLOR=0` strip it);
pipes and captures get plain text, byte-identical to the historical
uncolored prefixes so `grep 'zylaxion: error:'` keeps working.

## Badges

Only the Open Collective badge is permitted on the README:

```
[![Open Collective](https://img.shields.io/badge/Open%20Collective-support-A855F7?style=flat-square&logo=open%20collective&logoColor=white&labelColor=111827)](https://opencollective.com/oxyzenQ-systems)
```

No other shields, stats, or tracking badges. No payment addresses of
any kind appear anywhere in the README — the support lane is Open
Collective only, and business goes through Proton Mail (night-business-1: the
retired crypto wallets make any old address dangerous). The badge
carries the brand purple `#A855F7`, not the retired off-family violet
the Ko-fi badge once used (night-cyber-blade-2).

## Copyright Notice

All files must carry:

```
SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
SPDX-License-Identifier: AGPL-3.0-only OR Commercial
```

## Derivative Works

Forks and AGPL-compliant derivatives must adopt distinct branding
(name, logo, identity) to avoid confusion with the official project.

---

© 2026 rezky_nightky (oxyzenQ). All rights reserved.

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
