<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
-->
# zylaxion Maintenance Handbook

The maintainer lane: the commands and contracts that move versions,
cut releases, and keep the gates green. Everything here is the
Owner's jurisdiction; contributors read this to understand why the
gates exist, not to run the levers.

## The version ladder

The single sanctioned tool is `scripts/dev/version-to.sh`:

```bash
./scripts/dev/version-to.sh v80.2.0 --tagline "growth naturally" --commit
```

What it does (all lanes verified in-situ):

1. Validates the version shape (stable semver and the pre-release
   family `vX.Y.Z-rc.N` are both accepted).
2. Rewrites the package version — the root manifest (night-improve-21:
   one package) and every own-version sibling manifest the scan
   discovers, wherever it sits (night-improve-9 generalized; today
   `ebpf/`, `fuzz/`, `proofs/`, and `scripts/audit/harness/`, each
   carrying its own `version = ` line). night-cafe-mclaren-1: discovery
   is dynamic — a manifest added tomorrow (a new test crate, a
   `cosmostrix-*` lane) rides the next bump with zero script changes —
   and segment-scoped: any `/target/`, `/vendor/` or `/.git/` path
   component is excluded at any depth, so cargo-package extractions,
   vendored upstream manifests, and `.git` trees are never rewritten as
   if they were lanes.
3. Syncs `Cargo.lock` through `cargo update --workspace --offline`,
   then verifies every member's lock entry actually moved (third-
   party entries untouched). Each touched sibling's own detached lock
   resyncs the same way (night-improve-27).
4. Writes the `[Released]` ledger entry into CHANGELOG.md — honestly:
   an absent file, an already-recorded version, or a missing
   `[Unreleased]` anchor is a warning and a no-op, never a fabricated
   entry.
5. Carries the release detail (night-ledger-1, placement fixed by
   night-ledger-3): the notes the cycle accumulated under
   `[Unreleased]` move verbatim into the version's own section —
   `## [vX.Y.Z] — tagline — date` — spliced directly under the
   `[Released]` ledger and above the running section, so everything
   released sits above `[Unreleased]` and a shipped change is never
   read from the unreleased zone (nine releases piled up there before
   this: v80.0.3 through v80.2.1 shipped with no section of their
   own). The date comes from the system clock in UTC; the tagline is
   optional and rides the release commit subject when given. An
   ambiguous ledger (more than one `[Released]` or `[Unreleased]`
   heading) refuses the carry; an empty running section is the
   expected steady state after a clean carry, not a failure.
6. Leaves the tree auditable (night-cafe-mclaren-1):
   `scripts/gates/check-version-parity.sh` — gate-keepers section 11,
   the read-only CI arm — asserts between bumps that every own-version
   sibling manifest equals the root version, every sibling lock equals
   its manifest, and the root lock equals the root package; it imports
   the bump's own scan functions verbatim, so the gate and the bump can
   never disagree about what a lane is. The bump lane itself is
   regression-tested by `scripts/dev/test-version-to-changelog.sh`
   (the ledger and carry battery) and
   `scripts/dev/test-version-to-sibling-scan.sh` (the discovery
   battery: any lane the repo authors rides the bump, generated trees
   stay invisible) — gate-keepers sections 12-13.

The rule around it: versions move ONLY through this tool, by the
Owner, and a release tag is only ever pushed by the Owner. A tag
pushed while `Cargo.toml` still names the previous version fails the
release pipeline's version-contract check before any build cost.

## The release lane

`Dragon Guard - Release` fires on `v*` tags (plus the
workflow_dispatch recovery lane — re-run on the tag ref, nothing
re-pushed). The pipeline: validate the channel and the version
contract, build the x86-64-v3/v4 gnu legs with `--locked` and the
`ZYLAXION_BUILD` platform stamp, verify each artifact (v3 by
execution, v4 by byte-grep — the AVX-512 runner rule), package the
flat tarball, three checksums, GPG signatures when the key secret is
configured, then the inventory tripwire, the DRAFT release, and the
un-draft publish. night-dragon-maintenance-6: the release is created
as a draft and only un-drafted after every asset has uploaded —
GitHub's immutable-release feature locks assets at publish time, so
publish-on-creation would reject the tail of a multi-asset upload
(the mature estate's v80.0.1 incident). A red pipeline leaves a
draft behind, never a half-published release. The full contract
lives in the workflow header (`.github/workflows/release.yml`).

Before pushing a tag, run locally:

```bash
cargo pro-linux-amd64-v3-gnu && ./target/x86_64-unknown-linux-gnu/pro-linux-amd64-v3-gnu/zylaxion -V
# Build: must read local-pro-linux-amd64-v3-gnu — the same label chain
# the release artifact reports (its local- marker is the only delta).
./scripts/gates/check-release-parity.sh
```

## The owner's machine audit

The owner runbook is `scripts/audit/owner-forensic-audit.sh`
(DEPTHBORE-1): five unprivileged tests against the real desktop
machine — idle CPU, active CPU, memory footprint, SIGKILL recovery,
and clean signal stop — run as the user who runs `zylaxion on`, with
the tap already attached. It prints raw measurements next to every
verdict and runs on the owner's machine, never in CI.

## The gate-keepers

`./scripts/gate-keepers.sh` before every push; CI re-runs the same
sections. The sections and their home gates:

| # | Section | Gate |
|---|---------|------|
| 1 | File permissions (644/755, shebang parity) | `scripts/gates/check-permissions.sh` |
| 2 | SPDX headers | `scripts/gates/check-headers.sh` |
| 3 | Rust LOC cap (600) | `scripts/gates/check-loc.sh` |
| 4 | Scripts LOC cap (1000) | `scripts/gates/check-scripts-loc.sh` |
| 5 | Language discipline | `scripts/gates/check-language.sh` |
| 6 | Emoji sweep | inline in `gate-keepers.sh` |
| 7 | Actions pins health | `scripts/gates/check-actions-pins.sh` |
| 8 | Release parity | `scripts/gates/check-release-parity.sh` |
| 9 | Name-case rule (lowercase law, nothing excluded) | `scripts/gates/check-name-case.py` |
| 10 | Documentation disclaimer (placement check; normalize is the explicit repair command) | `scripts/gates/inject-disclaimer.sh --check` |
| 11 | Version parity | `scripts/gates/check-version-parity.sh` |
| 12 | Version-to changelog battery | `scripts/dev/test-version-to-changelog.sh` |
| 13 | Version-to sibling-scan battery | `scripts/dev/test-version-to-sibling-scan.sh` |
| 14 | Package size cap (the crates.io 413 law) | `scripts/gates/check-package-size.sh` |
| 15 | Evidence hashes (IP-EVIDENCE, three hash lanes) | `scripts/gates/check-evidence-hashes.sh` |
| 16 | Prebuilt eBPF parity (the freshness contract's push-time arm) | `scripts/gates/check-prebuilt-parity.sh` |
| 17 | Dependency bans (the serde family law, reachability-guarded carve-outs) | `scripts/gates/check-dep-bans.sh` |

A new gate joins this table and the orchestrator in the same commit —
a gate that is not wired is a wish, not a gate.

## The honest ledgers

Two ledgers the maintainer owns and shrinks over time:

1. **The LOC debt list — paid.** The six pre-gate files that carried
   `// LOC_EXEMPT:` markers were split in night-improve-18 and the
   marker lane is retired for Rust: over the cap means split, the
   same hour (a pure move — new module files, byte-identical
   behavior, gates green before and after). `scripts/gates/check-loc.sh`
   also enforces the layout law: src roots hold only their entry
   file, tests live under the package's test/ tree.
2. **The actions-pin estate** — the SHA-pinned third-party actions.
   `check-actions-pins.sh` self-heals drift in `auto` mode and warns
   otherwise; majors are NEVER auto-healed — a major move is a
   maintainer decision, taken once, deliberately.

## Dependency hygiene

The tree carries no time crate and no regex crate (the
night-improve-13 contract) — keep it that way. When a dependency
wants to join, it answers one question in the PR body: which job,
currently done by std or an existing dependency, cannot be done
without it. Feature-flag off what a dependency pulls but zylaxion
never uses (the env_logger `default-features = false` shape is the
precedent).

The weekly lane (`Dragon Guard - Dependency Maintenance`) refreshes
EVERY tracked lock, not just the root one (night-zen-1): the repo
carries five lock surfaces (root, fuzz/, ebpf/, proofs/,
scripts/audit/harness/), and a bare `cargo update` at the root left
the sibling locks drifting. The lane runs
`scripts/dev/update-deps.sh`, which auto-detects each tracked
manifest via `git ls-files` and updates in place. When the ebpf tree
moves (its lock in practice), the same script regenerates the
prebuilt lane through its one writer
(`scripts/dev/regenerate-ebpf-prebuilt.sh`) — the rebuilt object and
rewritten manifest ride the same maintenance commit, so
`check-prebuilt-parity.sh` never trips on a stale pin. The lane
already bootstraps the ebpf prerequisites before the update step,
which is what the regen path requires.

The same lane carries the Sunday security sweep (AXP1-ZnQ —
Architect's eXecution Protocol 1, born night-solid-defense-1 — the
owner's supply-chain sentinel,
`scripts/dev/security-sweep.py`), the watcher that turns the weekly
run into a security verdict the sleeping owner can trust. It audits
every tracked lockfile with `cargo audit --format json` twice — once
before the update (the HEAD tree snapshot) and once after — and
classifies the diff into the two scenarios that matter: an advisory an
in-range bump clears is reported in the job summary as an urgent
auto-update and the run stays green (the tree was exposed before the
sweep, it is clean now — without the lane it would have carried the
advisory for a week — and the update commit body carries the
sentinel's note); a finding nothing in the current requirement set can
reach keeps the run RED after the update commit lands — the summary
says CALL THE OWNER and names the reason per finding (a patched
release exists but no requirement reaches it, so the manifest must
move deliberately, or no patched release is published at all, so the
dependency wants replacing). Identity (night-solid-defense-1): the
verdict speaks under the owner's sentinel name — every banner,
GitHub annotation, and summary signs as AXP1-ZnQ (Architect's
eXecution Protocol 1), so a red Sunday
names its watcher (the zejtron shape, ported whole). One deliberate
divergence from that reference: zejtron's verdict gates the commit
lane and ships nothing while red; this tree lands the fixable bumps
first and raises the red after — the owner's explicit contract here.
The bar is the canonical lane's bar: remaining unmaintained, unsound
and yanked warnings fail the run the same way `--deny warnings` fails
them in `audit.yml`, a scanner that cannot run is a red verdict (never
a silent green), and the final verdict step is the job's only exit-1
point so fixable bumps always land before the red is raised. The
canonical push lane (`audit.yml`) and the local gatekeeper
(`scripts/build.sh check-all`) scan the same five-lock surface, so no
lane can certify a tree a sibling lock is poisoning. Since
night-independent-5 the family law rides the same surface: `deny.toml`
bans serde/serde_json by name for the root resolve (cargo-deny in the
required check and the audit lane), and gate-keepers section 17
(`scripts/gates/check-dep-bans.sh`) guards the three upstream carve-outs
(ndk / aya-build / proptest) in every tracked lock — the weekly lane's
PR rides both verdicts, so a serde expansion fails the gate before the
auto-merge, and the family's version bumps the owner watched in the
weekly diffs are, by construction, the only movement the law still
allows: upstream passengers inside their guarded chains. The scan-only
dispatch (`scan_only`, the zejtron night-supply-1 red button) runs the
whole verdict on the committed tree any day of the week and ships
nothing — no update, no checks, no commit.

The same lane also carries the address refresh (AXP1-ZnQ —
Architect's eXecution Protocol 1, night-learning-into-darkness-1 —
the protocol's front door is `docs/AXP1-ZnQ.md`): after `cargo test`
and before the commit step, `scripts/dev/axp1znq_refresh.py` re-probes
the whole `repos-for-ci/` catalog concurrently — an address survives
only when it answers AND serves a fresh index (the InRelease `Date:`
header is the freshness witness against `--max-age-days`, default 14)
— and writes the survivors back in their authored order, the dead and
stale left as dated tombstones the owner revives by deleting one
line. The write law is bounded and guarded: the 100-line cap prunes
the oldest tombstones first, an alive pool under the 10-address floor
(`--min-lines`) warns by name, and the never-empty guard holds a
zero-alive catalog untouched — that warning names CALL THE OWNER, the
one critical the refresher escalates. The refresher never blocks the
ship lane (it exits 0 with its warnings recorded); when the catalog
moved, its note rides the weekly commit body next to the sweep's
note, so the one commit carries deps AND addresses. The apt fallback
was the protocol's first consumer; every CI lane now walks the
resolver too (17 fallback sites over 9 workflows, the port landed
estate-wide the same night) — no repoint target is a hardcoded server
anymore, and a catalog with nothing alive fails the lane loud.

The lane's write surface is scope-locked (night-independent-2, the
zejtron staging wall ported): between the refresh and the push, the
diff wall fails the run the moment the tree carries anything outside
the deps contract — every workspace `Cargo.lock`, `ebpf-prebuilt/`
(the lane the one writer rebuilt), and `repos-for-ci/` (the catalog
the refresher just re-tested) are the only paths the weekly commit
may touch, tracked modifications and untracked additions alike (a
`::error::` annotation and exit 1 on anything else; ignored build
output stays invisible). Staging is exact-path on the same three
surfaces — never `git add -A`, the 9708883 staging-leak law — so the
wall's verdict and the staged bytes cannot disagree, and a retired
prebuilt object or a tombstoned address stages its deletion with its
lane. The ship itself is a pull request now (night-independent-4):
the owner retired the MAINTENANCE_PAT secret on 2026-12-10 (the
bypass lists were emptied that day and the wall answered GH013,
verified live; the write-role bypass on main-quality returned the
same evening for the owner's release lane — the v80.6.1 release
commit rode it onto main with no pull request, and
audit-night-independent-7 re-verified the live state on
2026-12-12) — the bot and every non-write actor still meet the
pull-request wall, and main-safety bypasses nobody — so the lane
ships like every other actor: the per-run GITHUB_TOKEN pushes a
dated
branch (chore/deps-YYYY-MM-DD, rebased onto the fetched main tip
first, the night-zen-lts-2 self-heal intact — an owner push landing
mid-run still self-heals into a plain fast-forward), opens the
pull request, dispatches the estate gate onto the branch (a
GITHUB_TOKEN triggers no workflows, the documented recursion rule;
workflow_dispatch is the one event it may fire, and it is exactly
what puts the required check "build.sh check-all -q" on the PR
head), and arms the platform auto-merge (rebase — the merge-method
law the main-quality ruleset carries allows merge and rebase only,
and the first zero-secret lane proved it live: PR #7 armed squash
against that law, stood armed and green-checked for forty minutes
without a merge, and the owner closed it by hand; the rebase arm
keeps the single-commit contract the same way — the branch commit
carries the notes in its body and the platform replays it intact).
Green: GitHub merges — no actor, no secret, no bypass — and the
witness deletes the merged head branch (the green-path
self-delete, night-independent-10: PR #17 left
chore/deps-2026-12-12 standing after its merge while the
repository's delete-head-branches setting read true — the
platform's own auto-delete does not cover a bot-mediated
auto-merge, live-verified 2026-12-12, and "can be safely
deleted" was the owner's manual chore; the witness now finishes
the ending itself, idempotent against a ref already gone). Red:
the post-ship witness closes the pull request and deletes its
branch (the zero-parked-PR law; a red head can never merge, and
the next Sunday lane retries with fresh drift) — neither ending
leaves a branch behind. That same witness confirms
the merge and, when the merge commit carries no check runs,
dispatches the gate onto main — a merge under the
github-actions[bot] identity may not fire main's push lanes, and
the witness settles that by looking, never by betting. The lane's
one hard prerequisite is the repository setting "Allow GitHub
Actions to create and approve pull requests" (Settings > Actions >
General) — its error path names the exact remediation.

The lane's second platform law was met, measured, and made law with
the first live arc (2026-12-11, PRs #9 and #10): a pull request
authored and pushed by github-actions[bot] opens behind the
bot-approval wall — GitHub parks every pull_request workflow such a
PR triggers in action_required and holds each one there until a
maintainer releases it, escalation control the estate found no
setting to bypass (a compromised workflow must never be able to
open a PR and then green-light its own runs). The required check
never depended on the parked runs — the lane's own dispatch puts it
on the head — but the estate chooses the honest shape anyway: the
weekly ship rides one human blessing. The maintainer releases the
parked gates (the PR's awaiting-approval banner, or the runs API),
the full nine-gate suite re-proves the head beside the dispatched
check, and from the blessing on the ship is fully automatic: green
board, platform rebase merge, the witness's head-branch
self-delete (night-independent-10), post-ship witness.
The zero-touch alternative was weighed and rejected the same day —
a PAT or App token held as a lane secret would let the lane author
its own pull requests as a write-capable identity and skip the
wall, at the price of a long-lived credential back inside a
repository that had retired MAINTENANCE_PAT one night earlier.
The wall is the cost of the zero-secret lane, and one blessing per
weekly ship — a human name on the dependency bump before it lands —
is the price the estate pays gladly.

The runbook's one witnessed failure shape: the auto-merge bot can
sit on a green board. PR #9 went all green, armed and clean, and
the bot held it for twenty minutes — no disabling event, no
merge — until the maintainer performed the identical rebase merge
by hand (the merge-method law untouched either way, the
single-commit contract holding, the post-ship witness still
confirming the result); PR #10 ran the same arc untouched and
fired within a minute of the green board. A maintainer facing a
green, armed, unmerged lane PR gives the bot a fair window and
then performs the rebase merge by hand — the law is the method,
never the actor.

The lane's third platform law is the expiry (night-independent-8):
a pull request the owner never blesses must not linger for months
— it is the queue the owner asked to keep clean. The daily
hygiene sweep (`pr-hygiene.yml`, the 03:30 UTC anchor, the
zylaxium sibling's ported shape) closes every open
chore/deps-YYYY-MM-DD pull request older than the window (24h
default, the dispatch input tunes it) with a comment that states
the law, and deletes its branch: human work (night-* research
heads, every other head) is never touched, the next Sunday lane
re-opens fresh drift, and the open queue stays the live review
queue. The sweep is zero-secret (the per-run GITHUB_TOKEN only,
REST + curl + jq), honest-skips on an unreachable or unparsable
queue, and its expiry clock is the pull request's own created_at —
a UTC API fact, never the runner clock. The law proved live on
2026-12-12 (the CREDIBILITY ledger's dated entry): the dispatched
weekly lane shipped pull request #13 behind the wall, and the
sweep — the exact bytes this tree now carries (sha256
e9aab1a24fe42ebad8d7229f89f8bbc37f9dd79d601089984ce53b086da15c90),
the owner's seat, a zero-hour window — closed it with its branch
inside two minutes; the merged workflow's scheduled arm owns the
window from the next 03:30 UTC sweep. A second live proof landed
the same day from the production seat itself: the dispatched
hygiene run 48975430548 closed pull request #15
(`chore/deps-2026-12-12`, opened by the owner identity as the
proof seat) with the law comment posted by `github-actions[bot]`
— the per-run GITHUB_TOKEN, not the owner's script seat — and
deleted its branch; the scheduled arm runs the same bytes.

## The root-owned pycache trap (the zelynic incident, documented)

Anatomy of the incident (observed on the zelynic sibling, recorded
here so the failure shape can never repeat on this tree): Python
scripts that run under `sudo` import project-local modules, and
CPython answers every import by writing
`__pycache__/<module>.cpython-*.pyc` beside the source — as the
invoking user. Under sudo that user is root, so the cache files are
owned by root while the rest of the tree stays user-owned. The next
plain-user `rm -rf` of the checkout then dies mid-flight with
`Permission denied` on exactly those cache files, and the half-deleted
tree looks corrupt for no functional reason.

The prevention now lives at the source, on every entry point that
can reach a root invocation:

- `scripts/supermassive/supermassive-test.py` sets
  `sys.dont_write_bytecode = True` before its first project-local
  import and exports `PYTHONDONTWRITEBYTECODE=1` for every python
  child it spawns;
- `scripts/supermassive/sm_static.py` (also runnable directly) sets
  the same flag before importing `sm_report`;
- `scripts/supermassive/supermassive-test.sh` (the wrapper the CI
  leg drives) exports `PYTHONDONTWRITEBYTECODE=1` before the exec;
- `scripts/resource-contract/resource_contract.py` (the
  night-cyber-blade-4 engine, runnable directly) sets the same flag
  at import time;
- `scripts/resource-contract/resource-contract.sh` (the wrapper the
  resource contract CI leg drives) exports the same env before the
  exec, and `scripts/resource-contract/resource_contract_selftest.py`
  (the direct-run unit battery) carries the flag too.

With bytecode suppression on, a root-run supermassive leg leaves no
cache file behind, so no user-owned tree ever again carries a
root-owned file. The gate scripts that invoke python (`python3 -c`
one-liners, heredoc feeds) import no project module and never had
the exposure. Manual escape hatches, should a foreign script ever
reintroduce the shape: run python with `python -B` (or the env var
above), and clean an already-poisoned tree once with
`sudo rm -rf scripts/**/__pycache__` (or
`sudo chown -R "$(id -u):$(id -g)" <path>`) before the plain-user
removal.

## The tell-once law (the docs' dedup rule)

Every fact, story, and claim lives in ONE canonical home: the kernel
floor story in KERNEL_COMPATIBILITY.md, the licensing tiers and prices
in COMMERCIAL_LICENSE.md, the law book in RULES.md, the threat model
in ZACTRIX_SECURITY.md. Every other doc that needs the fact either
links the home or carries a summary row that cannot drift silently —
never a second full copy. A duplicated table is a drift waiting to
happen; the pricing table that once lived in the README's licensing
section had already drifted from its canonical twin when this rule
landed, which is the whole argument for the rule in one example.

The sanctioned exceptions, by law rather than by accident:

- the per-file disclaimer block — injected, identical by
  construction, and the injector gate holds its placement;
- the doc-header block (owner/repository/license) — structural
  boilerplate every document carries;
- the CHANGELOG and the frozen audit records — they QUOTE the
  canonical docs as historical evidence; they never retell.
- the README's pricing display mirror (night-dragon-maintenance-X1,
  owner call): the Commercial Licensing section carries the tier
  table verbatim from COMMERCIAL_LICENSE.md section 3, its home
  named above the table; a price move refreshes both copies in the
  same commit — the sync rule is what keeps the mirror from
  re-creating the drift that landed this rule.

When a doc must repeat a number, it repeats it with its home named,
so the next reader knows which copy wins. The audit that landed this
rule (night-dragon-maintenance-5) walked every 12-word narrative
shingle shared by two living docs and classified each pair; the
remaining shared text is lawful reference (summary rows that name
their home, threat-model table rows, quoted command recipes, the
historical records above).

## Secrets the pipeline expects

| Secret | Used by | Absent behavior |
|--------|---------|-----------------|
| `MAINTENANCE_PAT` (RETIRED 2026-12-10) | none — the weekly lane ships zero-secret on the per-run GITHUB_TOKEN (branch push, pull request, gate dispatch, auto-merge arm); the bypass-named direct-push shape it carried is gone with the secret (the write-role bypass on main-quality is the owner's own release-lane door, audit-night-independent-7 — never the bot's) | nothing to configure; the lane's one prerequisite is the repository setting "Allow GitHub Actions to create and approve pull requests" (Settings > Actions > General), named by the ship step's error path |
| `CRATES_IO_TOKEN` | crates.io publish job (`CARGO_REGISTRY_TOKEN` mapping) | the publish fails fast on the presence check |
| `GPG_SUBKEY_SEC` | release build job (the LTS key's SIGN-CI subkey `04A4E2E83F008DB5EDD3E3C8FE651912005874A7`, pinned by fingerprint in the release workflow — night-cyber-blade-1) | releases ship checksums-only |
| `GPG_SUBKEY_PW` | release build job | subkey imported without a passphrase |

Neither the signing pair nor the retired `MAINTENANCE_PAT` blocks a
release — the weekly dependency lane now carries no secret at all
(the per-run GITHUB_TOKEN owns its whole ship; the one configuration
it asks of the repository is the Actions PR-creation toggle above).
The signing lane is the upgrade, not the
dependency. `CRATES_IO_TOKEN` is the one hard requirement on its own
lane: the tag-driven publish job refuses to run without it (the
secret maps onto cargo's `CARGO_REGISTRY_TOKEN` inside the workflow —
the repository secret is always named `CRATES_IO_TOKEN`, the same
one-name law the sibling zejtron estate keeps, so no workflow ever
grows a second spelling of the same token). The `GITHUB_TOKEN` the
workflows read is GitHub's built-in `${{ github.token }}` — it is
never a repository secret to configure and never appears under
another name.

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
