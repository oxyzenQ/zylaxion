<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
-->
# The night-independent-7 audit — the lane estate honesty re-verification (2026-12-12)

The owner's mandate, verbatim in intent: verify the complete works,
not the claims — prove the wall law, the stalled-bot law and the
witness law are real machinery on this tree (not gimmick), keep
`scripts/gates/check-actions-pins.sh` in its original exclusive
form if it is genuinely functional, and make sure the two incidents
recorded on this repo (the bot-approval wall parking, the
twenty-five-minute auto-merge stall) cannot recur undocumented. One
more seat rode the mandate: every doc the estate carries must state
the live law, never a stale one.

Head commit at audit time: `aae71e1` ("release v80.6.1 so long
horizon stars.", 2026-12-10 19:32 UTC). Every API fact below was
read live on 2026-12-12 with the owner's PAT; every local command
was re-run in a stock Linux sandbox (no root, no Rust toolchain, no
eBPF toolchain) on a fresh `--depth=1` clone.

## The verdict, stated first

**Every mechanical claim the runbook makes about the wall, the
stall, the witness and the pin engine is real and verified live.**
One stale claim was found and is reconciled in this same commit:
the living docs said both rulesets' bypass lists were empty — they
are not (main-quality carries a write-role always bypass, and the
v80.6.1 release commit rode it onto main with no pull request). One
real gap was found and is named for night-independent-8: an
un-blessed weekly lane pull request lingers forever. The pin engine
is functional and stays byte-identical — peak, not over-engineered.

## The instruments and their results

### The actions-pins engine (the gate the owner named by path)

`bash scripts/gates/check-actions-pins.sh` ran live in the sandbox:
exit 0, verdict `0 healed, 0 kept, 108 skipped (mode: warn)` — every
skip an honest rate-limit skip (the sandbox egress shares GitHub's
unauthenticated 60/h pool; the engine refuses to guess), exactly
the design contract in its own header. The pin census (rg over
every `uses:` in `.github/workflows/`): 108 references, 105 pinned
by full 40-hex SHA with version-token comments, 3
`github/codeql-action/*@v4` seats — deliberate moving-tag pins the
engine's `sweep_tag_pin` pass owns (it heals a tag move, majors are
a human call), not unpinned drift. Wiring verified at both seats:
`scripts/gate-keepers.sh` section 7 invokes it, and
`gate-keepers.yml` runs the wholesale gate on EVERY push and pull
request unfiltered, forwarding the run's ephemeral `GH_TOKEN` so
the freshness sweep reads the authenticated 1,000/h pool (no
standing secret, `persist-credentials: false`). The engine's whole
contract holds: cache keyed on the workflows' content hash, cold
re-verification before any block or heal, guarded apply with drift
detection and backup restore, exit-code law (0 healthy or honest
skip, 1 known-stale under strict/auto, 2 indeterminate never
blocks). Verdict: genuinely functional, original form kept —
untouched by this audit, byte for byte.

### The wholesale local baseline

`bash scripts/gate-keepers.sh` on the fresh clone: 16 of 17
sections green (permissions after the documented umask-002 repair —
chmod bits only, zero content bytes; SPDX headers 318 files; LOC
caps; language; emoji; pins honest-skip; release parity; name-case
1752 tokens zero violations; disclaimer placement 58 files; version
parity across five lock surfaces; both version-to batteries). One
section fails locally and owns its failure honestly: package size
needs `cargo` (absent in this sandbox — `build.sh check-all -q`
exits 127 at the same wall, which is the documented division of
labor: the sandbox cannot hold the Rust and eBPF toolchains, the CI
seat owns the required check). The CI board on main HEAD `aae71e1`
answers the rest: 12 of 12 push lanes green (API-read 2026-12-12).

### The ruleset and settings, read live

- `main-quality-oxyzenQ` (id 28302930, active, refs/heads/main):
  `pull_request` required with **zero approving reviews**,
  `allowed_merge_methods: ["merge", "rebase"]` (the merge-method law
  the PR #7 squash incident proved), and the required status check
  `build.sh check-all -q` — the exact string `ci.yml`'s check job
  carries as its `name:` (the name IS the invocation). Bypass: ONE
  actor — `RepositoryRole 5` (write), mode `always`. See the
  finding below.
- `main-safety-oxyzenQ` (id 28302953, active, refs/heads/main):
  `deletion` + `non_fast_forward`, **bypass list empty — no actor,
  admin family included, may force-push or delete main.**
- Repository settings: `allow_auto_merge: true`,
  `delete_branch_on_merge: true` — the auto-merge arm and the
  branch cleanup the lane relies on are on, verified live.

### The two incident laws, re-verified

**The bot-approval wall** (the parked `action_required` runs on
bot-authored pull requests) is a permanent platform law, and the
estate's answer is the runbook's blessing flow — one human
blessing per weekly ship, then full automation. The CREDIBILITY
ledger's 2026-12-11 entry carries the measured arc (PRs #9 and
#10, nine parked workflows each, released through the runs API);
the maintenance lane's dispatch puts the required check on the PR
head so the wall never gates the merge authority itself.

**The stalled auto-merge** (PR #9: green, armed, clean, unmerged
for twenty-five minutes; PR #10: merged within a second of green)
is answered by the runbook's fallback law — after a fair window
the maintainer performs the identical rebase merge by hand, because
the law is the method, never the actor. PR #10's merge commit
`782e324` (committer `github-actions[bot]`, platform-replayed) is
the live proof the platform path exists and fires; PR #11's
`3a78d2f` proves the same lane through the research-PR shape.

**The post-ship witness and the zero-parked-PR law** live in
`maintenance.yml`'s `post-ship-witness` job (read line by line in
this audit): it watches both endings of the pull request it opened
— merge confirmed (and the gate dispatched onto main when the
merge commit carries no check runs) versus a red required check,
which closes the pull request and deletes its branch. Red never
parks; only the un-blessed state could linger — the gap below.

## The finding — the bypass claim went stale

The living docs (`docs/MAINTENANCE.md`, `maintenance.yml`'s
comments) stated: "the owner retired the MAINTENANCE_PAT secret and
emptied both rulesets' bypass lists on 2026-12-10 — no credential
pushes main directly anymore, the owner's own PAT included (the
server answers GH013 and demands a pull request; verified live)."

The live ruleset JSON (2026-12-12) answers differently:
main-quality carries `bypass_actors: [{actor_id: 5, actor_type:
RepositoryRole, bypass_mode: "always"}]`. The provenance of the
change is on the tree: the v80.6.1 release commit `aae71e1`
(parent `3a78d2f`, PR #11's merge) has **no pull-request
association** (`/commits/aae71e1/pulls` is empty — while the
comparison commits `3a78d2f` and `782e324` both answer their pull
requests #11 and #10), its push fired the main push lanes at
19:32:18 UTC, and the `v80.6.1` tag followed at 19:41 with a green
`Dragon Guard - Release` run. The empty-hours timeline: the
bypass lists were emptied and the wall verified GH013 on
2026-12-10 by day; the write-role bypass carried the owner's
release lane that same evening — the version ladder's own law
(versions move only through `version-to.sh`, by the Owner, and a
release commit is the owner's direct push) — and the docs never
caught up.

What is NOT affected: the weekly lane's zero-secret shape — the
bot identity was never on a bypass list and cannot be (the
2026-11-30 runs `46364076567` and `46376783688` are the live
evidence); main-safety bypasses nobody; the research and lane pull
requests ride the required check either way.

Reconciled in this commit: the living prose in `MAINTENANCE.md`
and the three comment blocks in `maintenance.yml` now state the
live law; the CREDIBILITY ledger gains this dated row; the frozen
dated records (the PolinRider audit of 2026-12-10, the released
changelog sections) keep their truth-as-of-then, by the tell-once
law. The ruleset itself is the owner's jurisdiction — reported
here, changed by nobody but the owner.

## The gap — the un-blessed weekly pull request lingers

The witness watches about seventeen minutes past the ship; the
next Sunday lane deletes only a same-day-named branch. A pull
request the owner never blesses — the exact multi-month absence the
owner asked about — would sit in the open queue forever, one new
parked pull request stacking per week. That is the spam the owner
refuses to curate by hand, and it is the mandate for
night-independent-8: the un-blessed weekly pull request expires
after a window (one day by default), closes with a comment naming
the law, and takes its branch with it — the sibling estate's
ported shape (`zylaxium`'s `pr-hygiene.yml`, `zelynic`'s
`pr-expiry.yml`, `zejtron`'s lane-janitor expiry pass).

## The re-runnable battery

| Claim | Instrument | Result (2026-12-12) |
|---|---|---|
| Pin engine functional, wired | `bash scripts/gates/check-actions-pins.sh`; rg census of every `uses:` | exit 0 (honest skips offline); 108 refs: 105 SHA + 3 managed tag pins |
| Wholesale gates | `bash scripts/gate-keepers.sh` (after `--fix-all` bit repair) | 16/17 green; 14 cargo-local (CI-owned), 15/16 honest-skip without b3sum |
| Local build gate | `./scripts/build.sh check-all -q` | exit 127 in the toolchain-less sandbox (CI owns the required check) |
| CI board on main | Actions runs API for `aae71e1` | 12/12 push lanes green |
| Ruleset law | Rulesets API (both ids) + repo settings | required check exact-name match; merge+rebase only; auto-merge on; main-safety unbypassed |
| The bypass state | Rulesets API + `/commits/aae71e1/pulls` | write-role always bypass present; release commit carries no PR association |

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
