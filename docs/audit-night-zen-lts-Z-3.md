<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
-->
# The night-zen-lts-Z-3 infra audit (2026-12-01)

Depth audit of the whole infra estate — the gates, the workflows, the
build machinery, the manifest lane — asking one question per lane:
does the claim it makes match the enforcement it runs? The method: a
read-only sweep produced a candidate list; every candidate was
verified against the actual files before it was believed; the ones
that survived became fixes, and two of the sweep's loudest findings
were REFUSED after verification because the code itself proved them
deliberate. Head commit at audit time: `26ecc03` (the
night-depth-hardening-gems-1 commit, v80.5.12 line).

## The headline defect: a contract arm that never existed

The prebuilt eBPF freshness contract's own header names three arms —
commit time (the pre-commit hook), push time (gate-keepers.sh and the
wholesale CI gate), ship time (build/prebuilt.rs's in-process
verifier). Verification showed the push-time arm was a claim, not a
lane: no section of gate-keepers.sh ever invoked
`scripts/gates/check-prebuilt-parity.sh`, no workflow ran it either,
and build/ebpf.rs auto-heals a stale lane on CI's disposable checkout
— so the one ship path the v80.0.0-beta.1 incident (the stale lane
that commissioned the whole contract) rode is still reachable by a
`git commit --no-verify` that CI then heals green. The fix is the
missing arm made real: gate-keepers section 16, wired in the same
commit as the doc table (MAINTENANCE.md's own law: "a gate that is
not wired is a wish, not a gate"), the same honest-skip contract as
section 15 (b3sum absent locally warns and skips; the CI seat
installs the pinned 1.8.7 tool), fail-closed when the tool is
present. Verified live on this host: the gate runs and PASSES all
rows (object blake3 + size, tree pin, phantom-pin sweep, the CO-RE
no-BTF row, the GLOBAL-symbol closure row).

## The second real defect: dormant test trees under build/

`build.rs` pulls `build/*.rs` in through `#[path]` modules — and cargo
never runs test targets for a build script, so the `#[cfg(test)]`
trees under `build/blake3.rs`, `build/stamp.rs`, and
`build/prebuilt.rs` (21 tests, including the manifest parse pins and
the reference-vector suites) were compiled by nobody and run by
nobody, in CI and locally alike. The fix: one declared integration
target (`tests/build_modules.rs`, the explicit `[[test]]`
declaration autotests=false demands for a vetted target) that
compiles the SAME files as one closed crate root — the audit verified
the closure first (their `crate::` references resolve among
themselves and nowhere else; stamp and blake3 are pure std), so the
tests run against the real bytes, not copies. `cargo test` now
executes 356 tests (335 unit + 21 that were dormant), and the four
unsafe blocks in stamp.rs's test that had drifted under the "every
unsafe declares its own safety argument" law got their SAFETY
comments back. Honest note on the shape: TOML table semantics bit
once during the wiring — a `[[test]]` table placed before the
package `include` list would have swallowed it as `test.0.include`;
the block lives after the include list with a comment naming the
trap.

## The hardening: the manifest schema is now read back

The generator writes `schema = 2` into ebpf-prebuilt/manifest.toml;
verification showed every reader ignored the key — a future generator
bumping the layout would have been silently parsed by the old reader,
the exact version-skew shape the lane's other pins (tree hash,
toolchain, version mirror) exist to kill. The fix is the schema law:
`manifest_schema()` reads it, the registry lane refuses anything that
is not 2 by name (naming what the file carries), and the pure
function carries its own test (canonical = 2, bumped = 3, absent =
None, comment = None).

## The honesty drift (verified, then fixed in place)

- `deny.toml` called cargo-audit "the [4/4] gate" — build.sh runs
  five steps; fixed to [4/5].
- `crates-io.yml` claimed "No separate prebuilt-parity gate exists in
  this estate" — false even before this audit (the commit-time gate
  exists); now states the real three-arm shape.
- `.githooks/pre-commit` claimed the shell quad "lints it like every
  other gate script" — no shellcheck/shfmt runner exists anywhere in
  the repo (verified by grep across scripts/ and .github/); reworded
  to "stays shaped for" the discipline, which is true.
- `scripts/lib/miri.sh` was flagged by the sweep as a 755 file
  without a shebang against "the stated 644 contract" — REFUSED, see
  the refused list below: the gate's own contract decided.
- `docs/MAINTENANCE.md`'s gate table stopped at section 14 — section
  15 had broken the table's own join law when it landed; rows 15 and
  16 are now present, and the gate-keepers.yml comment says
  "sixteen".

## The sweep findings REFUSED after verification (recorded honestly)

0. **The miri.sh exec bit.** The sweep flagged
   `scripts/lib/miri.sh` as the estate's only 755 file without a
   shebang, against "the stated 644 contract". The permission gate
   itself settled it: the contract maps GIT-TRACKED MODE to
   filesystem mode (100755 -> 755), and miri.sh is tracked 100755 —
   the shebang rule covers the reverse direction only (a shebang'd
   script demoted to 644 must still be caught). The 755 is the
   contract's own answer; the candidate change was reverted before
   commit and the gate re-run green (370 tracked files, all modes
   correct). The audit's live instruments caught the audit's own
   mistake — the reason every candidate is verified against the
   gate, not against the sweep's prose.

## The sweep findings REFUSED after verification (recorded honestly)

1. **The CodeQL moving tag.** The sweep flagged the three
   `github/codeql-action/*@v4` steps as the estate's only tag-pinned
   actions. The workflow's own header settles it: the moving tag is
   the ONE deliberate exception ("its value is tracking the current
   analyzers and query packs — SHA-pinning it would freeze the
   security scanner itself", the zelynic estate's law). Pinning it
   would have violated the owner's documented design. Not fixed, by
   design.
2. **The bare-tag CHANGELOG lines** (v80.5.10-12 without dated
   entries) — the documented accepted pattern for minor bumps
   (MAINTENANCE.md). Not a defect.
3. The full CI/local gate symmetry, the SHA-pin estate (outside the
   CodeQL exception), the version parity across all manifests and
   locks, the 644/755 permission contract, the LOC caps (599/948
   against 600/1000), the workflow secrets preflights, and the
   stale-reference sweep over ~90 INNOVATIONS.md path claims: all
   verified green on this pass — recorded so the next audit knows
   what was already checked and does not re-litigate it.

## Honest boundaries

- Section 16's fail-closed arm depends on b3sum; on a host without
  it the section honestly skips and the commit-time hook (which
  auto-heals) plus the ship-time verifier still own the contract.
  The CI seat never skips (the pinned install is in
  gate-keepers.yml).
- The build_modules target compiles the build modules with a root
  `#![allow(dead_code)]` — the runtime arms are exercised by every
  real build; the target exists to wake the test trees. The comment
  in the file says exactly that, one allow, one reason.
- No benchmark lane applies: this commit touches shell gates, workflow
  comments, build-time assertions, and test wiring; the synthesis
  engine the metric battery measures is untouched.

## The verdict

The infra estate's self-description is now load-bearing again: every
arm the freshness contract names exists and runs, the dormant tests
run, the schema is read back, and the two deliberate designs the
sweep wanted to "fix" are documented as deliberate. The tree's own
gates own the final green.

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
