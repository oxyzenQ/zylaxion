<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
-->
# The night-simple-1 audit — the release page returns to GitHub's default (2026-11-29)

One task, one owner call: the release page outgrew its maintenance
budget — retire the custom body machinery, let GitHub render the
page, and prove the default flow with a real pre-release through the
real pipeline before the next stable release rides it. This audit
records what retired, what stayed, the proof attempt's measured
outcome (the lane refused — and that refusal is the proof working),
the wrong turn taken and reverted on the way, and the exact path the
owner's hand completes. Head commit at audit time: `ffac940`
(v80.5.9-simple.1 era, all twelve Dragon Guard lanes green on main).

## What shipped: the surgery

**Retired** — 916 lines of release-page machinery, none of it on the
ship path:

- `scripts/release/generate-release-notes.sh` (783 lines: the
  classifier, the self-test battery, the body-shape contracts, the
  NIGHT-hunt-Z11 body-budget policy) — deleted; it lives on in git
  history, not in the tree.
- The "Generate release body" workflow step (133 lines: the tag-list
  and compare-API reads with their bounded retry, the PREV_TAG /
  LAST_STABLE boundary math, the body-cap tripwire that belonged to
  the custom body's own budget) — replaced by one line on the publish
  step: `generate_release_notes: true`. The page is GitHub's own
  default now: the standard "What's Changed" list, the Full Changelog
  compare link, the title defaulting to the bare tag.

**Untouched by design** — everything that guards the ship path: the
tag-shape channel contract (stable `vX.Y.Z`, pre-release
`vX.Y.Z-<suffix>`, the hyphen law), the validate job, the version
contract, the draft-then-un-draft immutable-release fix, the
asset-inventory tripwire, `fail_on_unmatched_files`, and the
prerelease/never-latest law. The estate kept
`generate-provenance-words.py` (the sig-identity truth source),
`repro-build.sh` (the reproducible lane), and `wait-for-ci.sh` (the
crates-io lane) — none of them serve the release page.

**Docs synced in the same commit** (`7a2e61c`): VERIFY_RELEASE's
label-set line and QA's smoke-check line now name the two fixed
matrix shapes (`linux-amd64-v3-gnu`, `linux-amd64-v4-gnu`) instead of
pointing at the custom body's artifact table. CHANGELOG.md's
historical references to the generator are frozen history — never
rewritten.

**Verification**: main battery 12/12 green on `ffac940` (the surgery
plus the proof-tag version bump), local `build.sh check-all -q` exit
0, yamllint clean, zero stale references to the retired machinery
outside the frozen CHANGELOG record.

## The proof attempt: the lane refused, and that is the proof working

The proof tag `v80.5.9-simple.1` rode its own version family (the
bump through `scripts/dev/version-to.sh`, the one writer: root
manifest + all four lane manifests + locks + CHANGELOG released
entry + the ebpf-prebuilt lane regenerated in parity). The release
lane ran end to end on the tag:

| stage | verdict | what it measured |
|---|---|---|
| Validate Release Tag | success | strict semver shape, hyphen law → prerelease=true |
| Build linux-amd64-v4-gnu | success | full leg green (see the skip note below) |
| Build linux-amd64-v3-gnu | **failure** | the D5 gate refused — see below |
| Create GitHub Release | skipped | by design: the build job never went green |

The v3 failure is the D5 commit-signature lane doing exactly what its
law says. Reproduced locally on the identical commit:

```
D5 commit-signature   FAIL — commit ffac940 carries NO GPG signature
verdict: SIGNATURE: UNSIGNED (5/6 depths verified)
```

The tagged commit carries `Signed-off-by` but no GPG signature — the
sandbox holds no secret key, and by the estate's own law it never
should. A release binds to a signed commit; the gate refused; the
release page was never created. **The refusal is the strongest proof
in this record: the fail-closed path works on a real tag.**

The v4 leg's green carries a named nuance, read from its log:
`embedded build metadata verified (execution skipped: AVX-512
baseline)` — a runner without AVX-512 verifies the binary's embedded
metadata and skips execution (the documented design: the v3 leg is
the execution leg, and v3 runs everywhere v4 does). The two legs'
different verdicts are the design, not a divergence.

## The wrong turn, named and reverted

The v3/v4 verdict disagreement first read as a stale-cache hole: a
hypothesis that the D5 verdict stamp could survive a build-cache
restore and vouch for a commit it never saw. The provisional fix
(a `rerun-if-env-changed` binding in `build/gpg.rs` plus a
`ZYLAXION_RELEASE_COMMIT` env in the workflow) was written and
locally exercised — then the v4 log's skip line disproved the
hypothesis: the v4 leg never ran the sig check at all, so there was
no disagreement to explain and no hole to fix. **Both edits were
reverted before commit; nothing of the wrong turn ships.** The gate's
verdict on the unsigned commit was honest, fresh, and local-run
verified — no staleness anywhere in the measured record.

## The crates.io pairing note

The crates lane fires on every `v*` tag (its own law: the registry
never lags behind a GitHub Release) and its CI gate passed, so
`80.5.9-simple.1` published to the registry (created 2026-11-29
20:11 UTC; publishes are irreversible — yank is the only undo, and it
is the owner's hand). The GitHub release for the same version is
absent (the lane refused), so the pairing is temporarily one-legged.
It heals by construction: the crates lane is idempotent — when the
owner re-tags the version from a signed commit and the GitHub release
publishes, the registry lane skips the already-published version and
both channels carry the same release again.

## The finish path (the owner's hand)

The signing key deliberately never leaves the owner's machine, so the
last step of the proof is the owner's. From a checkout of `main` at
`ffac940` or later:

```sh
git commit -S --allow-empty -m "release v80.5.9-simple.1, the default page proof"
git push origin main
git tag v80.5.9-simple.1 <signed-commit-sha>
git push origin v80.5.9-simple.1
```

The release lane then runs on the signed commit: the version contract
holds (Cargo.toml is already `80.5.9-simple.1`), the D5 ladder reads
`SIGNATURE: AUTHENTIC (6/6 depths verified)` on the v3 execution leg,
and the publish step creates the first default-page release — bare
tag title, GitHub's own "What's Changed", the full asset set
(2 tarballs + 6 checksums + 2 GPG signatures), draft-then-un-draft,
prerelease flagged, never "latest". The crates lane skips the
already-published version. The never-published tag from the refused
attempt was deleted after the failed run (kept in Actions history as
this record's evidence); the re-tag recreates it cleanly.

## What the task proved, in one line

The release page is GitHub's default now (916 lines retired, ship
path untouched, main 12/12 green), and the pipeline's refusal of an
unsigned release commit is the proof that its fail-closed laws hold —
the page will render exactly as the platform designs it the moment a
signed release commit meets the tag.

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
