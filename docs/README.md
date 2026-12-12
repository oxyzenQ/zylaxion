<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
-->
# zylaxion Documentation Map

Every document in this tree, with the reading path that fits your
situation. The rule that keeps this tree honest: source code is the
single source of truth — a doc that disagrees with the tree is wrong,
and a PR fixing the doc is welcome (open one; the gate-keepers keep
the tree English-only and header-complete).

## I want to...

### ...run zylaxion

The [README](../README.md) is the user manual: install, the
service setup, the command surface, the compiled preset registry,
presets. Start there; come back here when you want depth.

### ...choose a deployment shape (desktop, server, fleet)

[FAQ.md](FAQ.md) — the usage question bank: the best daily desktop
lane, the server build shapes, and the ultra-scale answers
(fleets, kiosks, CI) with the mechanism that verifies each one.

### ...verify a downloaded binary

[VERIFY_RELEASE.md](VERIFY_RELEASE.md) — the three checksum families
(SHA-512, BLAKE3-256, and the quantum-resistant SHAKE256), the GPG
signature lane when the release carries signatures, and the smoke
check that compares the binary's own `Build:` label against the
tarball's name.

### ...contribute

[CONTRIBUTING.md](../CONTRIBUTING.md) — build prerequisites, the
one-package structure, the gate discipline. [CLA.md](../CLA.md) — the
dual-license contribution grant (one `Signed-off-by:` line accepts
it). [CODE_OF_CONDUCT.md](../CODE_OF_CONDUCT.md) — the community
conduct contract: the pledge, the standards, the enforcement ladder.
[RULES.md](RULES.md) — the non-negotiables in their shortest
form.

### ...report a security issue

[SECURITY.md](../SECURITY.md) — the private reporting route, the
scope (including the input-data discipline: no key content persists,
no network in the audio path), and what is deliberately out of scope.
[audit-night-internal-audit-1.md](audit-night-internal-audit-1.md) —
the standing end-to-end security classification (2026-12-01): the
malware/spyware/ransomware/backdoor threat classes walked with
evidence, the complete write/network/spawn/persistence inventories,
the accepted-posture findings ledger, and the re-runnable
verification battery a skeptic can execute per head commit.

### ...check whether the claims are real

[CREDIBILITY.md](CREDIBILITY.md) — the credibility ledger, the file a
skeptic reads first: the verification battery with the exact
re-runnable command per claim, what the rootless instruments cannot
prove (and which CI lanes carry it instead), the dated misses the
internal audit found and fixed, and the deliberate scope lines that
are decisions, not defects.
[audit-night-independent-7.md](audit-night-independent-7.md) — the
lane estate honesty re-verification (2026-12-12): the ruleset, the
CI board and the wholesale gate suite re-read live, the one stale
bypass claim caught and reconciled, the actions-pin engine verified
functional and kept original, and the un-blessed weekly pull
request gap named for the expiry law.
[audit-night-independent-9.md](audit-night-independent-9.md) — the
sig depth-matrix honesty verification (2026-12-12): the pinned
maintainer key verified live against a real signed release commit in
an isolated keyring, the zejtron gold standard cloned and diffed
side by side, the family exit law (rows pass / unavailable /
refused, TAMPERED names the refusing depth, both non-authentic
classes exit 1) ported whole, and the re-runnable battery.

### ...license zylaxion commercially

[COMMERCIAL_LICENSE.md](../COMMERCIAL_LICENSE.md) — the dual-license
contract, tiers, payment, verification. zylaxion is AGPL-3.0-only OR
Commercial (night-ux-orion-2) for
open use; the commercial lane exists for the uses copyleft cannot
honestly cover. [TRADEMARK.md](../TRADEMARK.md) — the trademark and
intellectual property contract beside the license: the owner row,
the name and mark usage, and the fork/derivative boundary branding
and redistribution must respect.

### ...maintain the project

[MAINTENANCE.md](MAINTENANCE.md) — the maintainer lane: the version
ladder (`scripts/dev/version-to.sh`), the release pipeline, the
gate-keepers, and the honest ledgers (the 600-line-law debt list).
[AXP1-ZnQ.md](AXP1-ZnQ.md) — the maintenance bot's one protocol
(AXP1-ZnQ — Architect's eXecution Protocol 1): the repos-for-ci
address pool, the failover resolver and the Sunday refresher, so no
CI lane marries a hardcoded server again.
[KERNEL_COMPATIBILITY.md](KERNEL_COMPATIBILITY.md) — the kernel floor
and the per-distro bpffs layouts the tap meets, each entry resolved
with its evidence.

### ...understand the design

[PHILOSOPHY.md](PHILOSOPHY.md) — why the boring and stealth.
[INNOVATIONS.md](INNOVATIONS.md) — the innovation ledger: every
mechanism the engine and tap carry, the problem it kills, and the
file where the truth lives.
[EBPF_ONLY_VS_DAEMON.md](EBPF_ONLY_VS_DAEMON.md) — the honest ledger
of the eBPF-only bet: what the daemon deletion wins, what it costs,
and who the trade serves.
[UNPRIVILEGED_BPF_STANCE.md](UNPRIVILEGED_BPF_STANCE.md) — the
kernel's unprivileged-bpf shutdown measured against the tree: what
the sysctl gates per kernel era, why the attach-once / pinned-consumer
design survives it, and the posture-law follow-up the evidence asks
for.
[CO_RE_PORTABILITY.md](CO_RE_PORTABILITY.md) — the CO-RE question
answered with forensics: why the shipped object targets a single
kernel build, what an aya migration would buy, and the one property
that would reopen the case.
[ZACTRIX_AUDIT.md](ZACTRIX_AUDIT.md),
[ZACTRIX_LTS.md](ZACTRIX_LTS.md) and
[ZACTRIX_SECURITY.md](ZACTRIX_SECURITY.md) — the Zactrix engine's
evidence shelf: the headless before/after render audit, the
six-proof stability and resource oven record, and the hardening pass
that closed every named residual.
[BRANDING.md](BRANDING.md) — the palette contract (brand purple
`#A855F7`, the CLI color tiers) and the immutable-master LTS
governance. The asset proofs live beside the artwork:
[`assets/signature-assets.md`](../assets/signature-assets.md) — the
three-lane (BLAKE3 / SHA-512 / SHAKE256) checksum record for every
image and trust anchor, with the re-runnable verification protocol —
and [`assets/tools.md`](../assets/tools.md) — the toolkit and the
digest-refresh ritual that reproduce the asset shapes and sidecars.
[MASTER-ASSET-GOVERNANCE.md](MASTER-ASSET-GOVERNANCE.md) — the
owner's permanent standard for the visual identity: the frozen master
logo, the evidence system, and the gate that protects it.
[QA.md](../QA.md) — verified answers,
one question one honest answer. [GLOSSARY.md](GLOSSARY.md) — the
vocabulary. The historical audit evidence (`audit-v6.0.0*.md`,
`audit-night-*.md`, `release-readiness-v6.0.0.md`, `archive/`)
is the frozen record — never rewritten; future audit rounds
append new files.

## The frozen-record class

`CHANGELOG.md` (root) and the v6.0.0-era files are history: the
gate-keepers exclude them from the emoji/language/header-demand lanes
by name, because history is never rewritten to satisfy a linter. New
facts get new entries, not edited ones.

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
