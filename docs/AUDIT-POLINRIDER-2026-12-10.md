<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
-->
# The PolinRider audit — the supply-chain posture classification (2026-12-10)

The PolinRider campaign (the developer-token supply-chain attack the
audit brief names) wins through three doors: a malicious loader
smuggled into a Python or JavaScript surface the victim never reads, a
hidden auto-run task in an editor config, and — the door that turns a
small theft into a repo takeover — a credential that can push straight
to a protected main. This audit mechanically checks all three doors
against this tree and its GitHub-side configuration, and records the
evidence so a skeptic can re-run every line instead of trusting a
summary.

Head commit at audit time: `096fea9` ("chore: weekly dependency
update"). Every fact below was re-read or re-computed during this
audit session — from the tree with git and pattern scans, from GitHub
with the REST API (version 2022-11-28) — not carried over from an
earlier document.

## The verdict, stated first

**Every mechanical check passes.** No loader patterns in any tracked
Python file, no padded long lines anywhere (the tree carries no
JavaScript or TypeScript at all), no auto-run editor tasks, no
package lifecycle hooks, no git-URL or wildcard dependencies, all
five lockfiles committed with a clean ignore posture, zero forced
pushes in the visible event window, and the branch armor is verified
at the API level: both rulesets on main carry an EMPTY bypass list —
not even the OrganizationAdmin family bypasses, which is strictly
stronger than the classic enforce-admins posture the brief asked
for, because nobody at all is exempt.

Two findings are REPORTED, not fixed — both are owner-jurisdiction
configuration choices with named trade-offs, recorded in the
findings register below.

## Task 1 — file-system anomaly scan

The tree census: 382 tracked files; 25 Python files (the custom
AI-generated test and tooling suites); 0 JavaScript, TypeScript, or
mjs files; exactly one tracked JSON (ebpf/bpfel-unknown-none.json,
the rustc target spec for the eBPF tap).

| Check | Method | Result |
|---|---|---|
| Python loaders (ethereum, eth_, web3, helloipbot, subprocess to node/deno/bun, os.system) | regex scan over every tracked .py | PASS — zero matches |
| Padded long lines hiding payloads (the 2,000-space trick) | every tracked .js/.ts/.mjs/.json line measured; threshold 500 chars | PASS — zero long lines (zero JS/TS files exist; the one JSON is a short target spec) |
| .vscode/tasks.json auto-run (runOn: folderOpen) | tracked-path scan | PASS — no .vscode/ directory is tracked at all |
| package.json lifecycle hooks (postinstall/preinstall/prepare) | tracked-path scan | PASS — no package.json is tracked (pure Rust estate) |
| conftest.py subprocess/network calls | tracked-path scan | PASS — no conftest.py is tracked |

The scan source is preserved in the session tooling as
`scripts/polinrider_scan.py` logic (tracked-file walk via git
ls-files, so only what ships is scanned).

## Task 2 — git forensics and branch protection

### History integrity

- **Forced pushes:** the repository events feed (most recent 100
  events, covering the window back through 2026-12-08) contains zero
  PushEvents with the forced flag. No history rewrites are visible.
- **Commit chain:** the last 12 commits carry exactly two author
  identities — the owner (`rezky_nightky` and `rezky_nightky
  (oxyzenQ)`) and the weekly bot (`github-actions[bot]`) — with
  monotonically increasing author dates and no date/identity
  anomalies of the rewrite-and-redate shape.
- **Signatures:** `git log --show-signature` on the audit sandbox is
  depth-limited (shallow clone), so the authoritative witness is the
  API's verification field: of the last 12 commits, the two release
  commits (`8bae065` v80.6.0, `17735fd` v80.6.0-rc.1) are GPG-signed
  and verify (reason: valid, the pinned maintainer key lane); the
  remaining ten — session research commits and the two bot commits —
  are unsigned. The signature posture is finding F-1 below.

### Branch protection on main (API-verified, 2026-12-10)

Two active rulesets, both conditioned to `refs/heads/main` only:
`main-quality-oxyzenQ` (id 28302930) and `main-safety-oxyzenQ` (id
28302953).

| The brief's expectation | The API-verified actual | Verdict |
|---|---|---|
| enforce_admins = true | bypass_actors: `[]` on BOTH rulesets — no actor, admin family included, bypasses the PR gate or the safety rules | PASS (stronger: classic enforce-admins still let org admins through in some plans; here the list is empty for everyone) |
| allow_force_pushes = false | `non_fast_forward` rule active on main | PASS |
| allow_deletions = false | `deletion` rule active on main | PASS |
| required_pull_request_reviews = true (min 1) | pull_request rule active; required_approving_review_count = 0 | REPORTED (F-2) — deliberate, see register |
| required_signatures = true | no commit-signature rule configured | REPORTED (F-1) — see register |
| bypass_list EMPTY | verified empty on both rulesets | PASS |
| (required status checks, the merge gate) | `required_status_checks`: "build.sh check-all -q" (the ci.yml job of that exact name), loose head-sha policy | PASS — the estate's own gate is the merge authority |

Supporting repo settings verified in the same pass:
allow_auto_merge = true, allow_squash_merge = true, default_branch =
main, delete_branch_on_merge = false, visibility public, not
archived.

### The stolen-credential posture (the campaign's third door)

What a stolen credential can reach, as of this audit: the weekly
dependency lane rides the per-run GITHUB_TOKEN scoped to its one
job's declared permissions and dying with the job — a stolen copy of
anything the lane holds can at most open a pull request that must
then pass the required check; the ruleset lets no credential push
main directly, because the bypass list is empty for every actor.
The owner's fine-grained PATs stay repo-scoped under the one-PAT-
one-project blast-radius law and no longer ride any workflow.

## Task 3 — dependency and supply chain

| Check | Method | Result |
|---|---|---|
| Untrusted-source dependencies (git URLs) | every tracked Cargo.toml scanned for `git =` | PASS — zero git-URL dependencies |
| Unpinned versions (`version = "*"`) | every tracked Cargo.toml scanned | PASS — zero wildcards |
| Lockfiles committed | the five-lock estate (root, ebpf/, fuzz/, proofs/, scripts/audit/harness/) | PASS — all five committed; .gitignore excludes none of them |
| Lockfile matches the source tree | delegated witness: every CI lane builds `--locked` (build.sh check-all, ci.yml, the maintenance lane) | PASS by evidence — the full push estate (13 lanes) ran green on the audited head `096fea9`, and a stale lock cannot pass a --locked build |

### The behavioral witness (the lane's own discipline)

The weekly bot's most recent commit (`096fea9`, 2026-12-09) touched
exactly six files: the root, ebpf, proofs, and audit-harness
lockfiles, and the ebpf-prebuilt lane (object + manifest) the parity
rider rebuilt. Every path sits inside the lane's scope contract
(lockfiles, ebpf-prebuilt/, repos-for-ci/); the strict diff
allow-list and exact-path staging wall verified in night-independent-2
held under live fire.

## Findings register (reported, not executed)

- **F-1 — no commit-signature rule on main.** Ten of the last twelve
  commits, including both bot commits, are unsigned; only the release
  lane signs (the pinned maintainer key). Enforcing signatures would
  require the weekly bot and every automation credential to sign (the
  SIGN-CI subkey exposed to the lane as a secret) — a real trade
  against the zero-secret posture the owner just adopted, not a free
  win. Owner jurisdiction: the ruleset, not this tree.
- **F-2 — required approving review count is zero.** Deliberate: a
  min-1 policy would deadlock the zero-touch auto-merge contract
  (nobody wakes to approve a Sunday bot PR); the required status
  check "build.sh check-all -q" carries the merge gate instead. The
  owner configured this consciously on 2026-12-10 together with the
  auto-merge setting. Recorded so the choice is owned, not
  discovered.
- **F-3 — repo Actions permissions not remotely readable.** The
  audit token cannot read the repo's Actions permission set (HTTP
  403), so the "GitHub Actions may create pull requests" toggle was
  not verifiable from the API. It is exercised for real by the
  night-independent-4 conversion's end-to-end proof run in this same
  session; the remediation path is recorded in docs/MAINTENANCE.md.

## Evidence chain

API queries at 2026-12-10: repository settings, both rulesets (list
and detail, including bypass_actors and conditions), effective rules
on main (4 rules), workflow census (16 active), recent runs (the
13-lane green push estate on `096fea9`), pull request census, the
12-commit verification table, and the 100-event force-push sweep.
Tree scans: the tracked-file census and the five pattern scans of
Task 1, the five-lock commitment check, and the manifest/lock
pairing check. The MAINTENANCE_PAT secret's retirement (owner
action, 2026-12-10) is attested by the owner; the secrets-list API
is closed to the audit token (403), so the file-side cross-check is
the night-independent-4 conversion that removes every reference.

Signed-off-by: rezky_nightky (oxyzenQ) <130107241+oxyzenQ@users.noreply.github.com>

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
