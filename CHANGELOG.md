# Changelog

All notable changes to zylaxion.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

This file carries ONLY the entries newer than the v10.2.0 release —
the fresh record for the then-current line. night-improve-5 (2026-10-11)
trimmed the legacy bulk out so this file starts clean for the
upcoming version instead of dragging the archive along: the v10-era
history (the v10.0.0, v10.1.0 and v10.2.0 entries plus the v6.0.1
summary stub, as they stood at the end of the v10 line) is archived
in
[docs/archive/CHANGELOG-V10.0.0-ERA.md](docs/archive/CHANGELOG-V10.0.0-ERA.md),
and the pre-v10 release notes live next to it in
[docs/archive/CHANGELOG-v6.0.0.md](docs/archive/CHANGELOG-v6.0.0.md).

## [Released]

v80.6.2
v80.6.1
v80.6.0
v80.6.0-rc.1
v80.5.12
v80.5.11
v80.5.10
v80.5.10-rc.1
v80.5.9-simple.1
v80.5.9
v80.5.8
v80.5.7
v80.5.7-dragon.2
v80.5.7-dragon.1
v80.5.6
v80.5.6-arc.1
v80.5.5
v80.5.4
v80.5.3
v80.5.2
v80.5.2-night.1
v80.5.1
v80.5.0
v80.3.0
v80.2.3
v80.2.2
v80.2.1
v80.2.0
v80.2.0-night.1
v80.1.3
v80.1.2
v80.1.1
v80.1.0
v80.0.4
v80.0.3
v80.0.2
v80.0.1
v80.0.1-zylaxion.1
v80.0.0
v80.0.0-rc.2
v80.0.0-rc.1
v80.0.0-beta.2
v80.0.0-beta.1
v80.0.0-alpha.1

## [v80.6.2] — 2026-12-12

### Added

- night-independent-7: `docs/audit-night-independent-7.md`, the
  lane estate honesty re-verification (2026-12-12) — every
  wall-law, stall-law and witness claim re-checked with live
  instruments (the ruleset API, the pin census, the wholesale
  local gate run, the 12/12 green CI board on main HEAD), the
  check-actions-pins engine verified functional and kept
  byte-identical (105 SHA pins, 3 managed codeql tag pins, the
  honest-skip contract intact), one stale claim caught (the
  "both bypass lists empty" line) and proven against the live
  ruleset JSON plus the v80.6.1 release commit's provenance (no
  pull-request association), and one real gap named for
  night-independent-8: the un-blessed weekly pull request
  lingers forever.

- night-independent-8: `pr-hygiene.yml` and
  `scripts/ci/pr-hygiene.sh`, the un-blessed weekly PR expiry law
  (the zylaxium sibling's ported shape, 99% identical to the
  original): the daily 03:30 UTC sweep closes every open
  chore/deps-YYYY-MM-DD pull request older than the 24h window
  (the dispatch input tunes it) with a comment that states the
  law and deletes its branch — human heads (night-* research
  branches, everything else) are never touched and the next
  Sunday lane re-opens fresh drift, so the queue stays the live
  review queue and no parked pull request outlives its window.
  Zero-secret (the per-run GITHUB_TOKEN only, REST + curl + jq),
  honest-skip on an unreachable or unparsable queue, and the
  expiry clock is the pull request's own created_at (a UTC API
  fact, never the runner clock). Proved live 2026-12-12 on a real
  end-to-end arc — the dispatched weekly lane shipped pull
  request #13 behind the wall (nine workflows parked in
  action_required, the wall re-proved fresh), and the sweep
  closed it with its branch inside two minutes; the production
  workflow seat proved itself the same day — the dispatched
  hygiene run 48975430548 closed pull request #15 (the proof
  seat in the same namespace) with the law comment posted by
  `github-actions[bot]` (the per-run GITHUB_TOKEN) and deleted
  its branch; the CREDIBILITY
  ledger carries the dated entry with the instruments.

- night-independent-9: `src/commands/sig.rs` and
  `src/ebpf/attest/`, the sig depth matrix joins the zejtron family
  exit law (the honesty verification the owner demanded, the
  sibling cloned at its release HEAD 291c1e6 for the diff): rows
  read pass / unavailable / refused (D3-unreadable and the absent
  stamp render unavailable — named, never faked as tampering), the
  TAMPERED verdict names the first refusing depth and its reason,
  and UNSIGNED and TAMPERED both exit 1 through the labeled error
  lane — exit 2 stays this CLI's usage-error code, so a tampered
  binary is no longer indistinguishable from a typo. The loader's
  anchor gate consumes the same three-state verdict fail-closed
  (behavior unchanged), the D5 sentences align to zejtron's exact
  bytes (the no-vcs snapshot arm reads TAMPERED by name — the
  owner's exact scenario), and the CI tamper probe demands the
  family law end to end. Verified honest before the port: the
  pinned maintainer key live-matched its pin file and
  `git verify-commit 291c1e6` answered Good signature in an
  isolated keyring — the verbatim build/gpg.rs method;
  `docs/audit-night-independent-9.md` carries the instruments and
  the re-runnable battery, VERIFY_RELEASE and GLOSSARY state the
  live law, and the CREDIBILITY ledger gains the dated row. The
  push-day re-run of the battery caught and synced the last two
  stale seats: INNOVATIONS carried the old exit-2 law in present
  tense, and this entry itself was missing. The push then taught
  the arc its last lesson: the first board died at the fmt gate
  (five hunks), and once the sandbox re-armed the full toolchain
  the never-run sections caught four more defects — the orphaned
  sig_report seam re-wired to the printer's single pass, the
  derivable ProvenanceView.verified duplicate removed, two clippy
  drifts reconciled — with 345+21 tests green and the exit law
  proven live on the release binary (sig 1 / -V 0 / usage 2)
  before the re-push.

### Changed

- night-independent-7: the stale bypass-claim reconciliation —
  `docs/MAINTENANCE.md` and `maintenance.yml`'s comment blocks
  now state the live law: the write-role bypass on main-quality
  is the owner's release-lane door (the v80.6.1 commit rode it
  onto main with no pull request), the bot and every non-write
  actor still meet the pull-request wall, and main-safety
  bypasses nobody. The frozen dated records stay untouched, by
  the tell-once law.

### Fixed

- night-independent-10: `maintenance.yml`'s post-ship witness now
  deletes the merged head branch (the green-path self-delete) —
  the witness closed red lanes with their branches but left a
  green merge's dated head standing: pull request #17 ended at
  "You're all set — the chore/deps-2026-12-12 branch can be
  safely deleted", the owner's manual chore, while the
  repository's delete-head-branches setting read true the whole
  time (live-verified 2026-12-12: the setting answered true and
  the branch answered 200 — the platform's own auto-delete does
  not cover a bot-mediated auto-merge, a platform gap this lane
  now closes itself). The MERGED arm deletes the branch through
  the ref endpoint with the slash URL-encoded (the pr-hygiene
  house shape), guarded never-main and idempotent against a ref
  already gone; the PR body, the ship step's echo pair and
  `docs/MAINTENANCE.md` now state both endings truthfully —
  neither a green merge nor a red check leaves a branch behind.
  The one-time residue, `chore/deps-2026-12-12`, was deleted by
  hand (the last manual sweep this law exists to make
  unnecessary); the first live proof of the green-path arm is
  the next dispatched or Sunday lane.

## [v80.6.1] — 2026-12-10

### Added

- night-independent-1: `CODE_OF_CONDUCT.md`, the community conduct
  contract (the Contributor Covenant 2.0 shape in the house's
  boring-and-serious register): the pledge, the standards with the
  AI-generated-spam prohibition, the enforcement ladder, and the one
  enforcement address — wired into `CONTRIBUTING.md`'s reporting
  routes, the README's documentation map, and the docs map's
  contribute path. The support lane stays untouched: Open Collective
  remains the one public support lane and the public crypto retirement
  (night-business-1) keeps its word.
- night-independent-3: `docs/AUDIT-POLINRIDER-2026-12-10.md`, the
  PolinRider supply-chain posture classification — the mechanical
  audit of the campaign's three doors (loader patterns in tracked
  Python, padded long-line payloads, editor auto-run tasks), the
  git forensics (zero forced pushes in the event window, the
  12-commit identity and verification table), the API-verified
  branch armor (both rulesets' bypass lists EMPTY, non-fast-forward
  and deletion blocked, the required check named), and the
  dependency census (no git-URL deps, no wildcards, all five
  lockfiles committed). Every mechanical check passes; three
  findings are reported in its register (signature enforcement
  absent, zero approval count by design, the Actions-permission
  toggle not remotely readable), all owner jurisdiction.

### Changed

- night-independent-2: the weekly dependency lane's write surface is
  scope-locked to the deps contract, the zejtron staging wall ported:
  a strict diff allow-list (every workspace `Cargo.lock`,
  `ebpf-prebuilt/`, `repos-for-ci/` — tracked modifications and
  untracked additions alike) fails the lane loud on anything else
  before a byte stages, staging is exact-path on the same three
  surfaces (never `git add -A` again, the 9708883 staging-leak law),
  and the push rebases onto the fetched main tip first (the
  night-zen-lts-2 self-heal — an owner push landing mid-run used to
  kill the weekly lane non-fast-forward with no recovery until the
  next Sunday). Verified by a nine-scenario behavioral harness run
  against the exact shipped run-block bytes (allow-listed surface,
  rogue tracked edit, rogue untracked file, ignored build output,
  empty diff, catalog-only, retired-object deletion, the mid-run
  rebase, and the sentinel note riding the commit body) plus the
  CI-pinned yamllint 1.38.0 and actionlint 1.7.7. Docs synced:
  `docs/MAINTENANCE.md` carries the lane contract, the scope lock,
  and the `MAINTENANCE_PAT` secret row it had drifted without;
  `docs/RULES.md`'s lock list healed to the real five surfaces;
  `docs/AXP1-ZnQ.md`'s `git add -A` reference retired.

- night-independent-2 follow-up: the stale four-lock comment drift
  healed across the live estate — `audit.yml` (both headers),
  `maintenance.yml`, `scripts/build.sh`, and
  `scripts/dev/update-deps.sh` now name the real five lock surfaces
  (root, fuzz/, ebpf/, proofs/, scripts/audit/harness/); every
  scanner already walked the generic `git ls-files` surface, so the
  code never drifted, only the comments had. The frozen audit-night
  records and the released changelog sections quote history and stay
  untouched, by the tell-once law.
- night-independent-4: the weekly dependency lane re-ships as a
  zero-secret pull request — the owner retired the MAINTENANCE_PAT
  secret and emptied both rulesets' bypass lists (2026-12-10), and
  the lane follows: a dated branch push, the pull request, a gate
  dispatch onto the branch (workflow_dispatch is the one event the
  per-run GITHUB_TOKEN may fire, and it is what puts the required
  check `build.sh check-all -q` on the PR head), and the platform
  auto-merge (squash) — no actor, no secret, no bypass; the
  night-zen-lts-2 rebase self-heal, the AXP1-ZnQ verdict, the
  scope wall and the exact-path staging ride unchanged. A
  post-merge witness job confirms the merge and dispatches the gate
  onto main when the merge commit carries no check runs. The
  credential preflight retired with the credential (the
  GITHUB_TOKEN can be neither missing nor expired); its replacement
  fail-fasts the ship shape's moving parts, and the ship step's
  error path names the one repository prerequisite — the Actions
  "create and approve pull requests" setting. Docs synced:
  `docs/MAINTENANCE.md` (the ship paragraph, the secrets table's
  retired row), `docs/CREDIBILITY.md` (the 2026-12-10 era entry);
  the released changelog sections quote history and stay untouched.
- night-independent-5: the serde family law lands as real
  enforcement across the five-lock estate — the owner watched the
  weekly lane bump serde 1.0.229 -> 1.0.230 (commit 096fea9) under a
  ban he had already declared, and the honest answer is that the
  first-party ban held (zero serde in any manifest or source since
  night-improve-23) while three upstream chains kept carrying the
  family transitively: the cpal Android audio chain (root and
  harness locks, ndk -> ... -> toml_datetime -> serde_core/
  serde_derive, inert on every Linux build), aya-build ->
  cargo_metadata (ebpf lock, host-side build probe, never compiled
  into the shipped object), and proptest -> bit-set/bit-vec ->
  serde/borsh (proofs lock, detached publish=false dev instrument).
  The enforcement: deny.toml bans serde and serde_json by name for
  the root resolve (the audit.yml hard gate and check-all's [5/5]
  step now fail on any arrival), and scripts/gates/check-dep-bans.sh
  (gate-keepers section 17) reads every tracked Cargo.lock and
  admits the family only where a member is REACHABLE from the named
  root cause — the zejtron presence-guard strengthened into a
  reachability guard over a (name, version)-keyed graph, because a
  direct serde dependency in a detached workspace does not remove
  the carve-out's root cause from the lock (presence passes while
  the contract is already violated), and a smuggled second version
  beside a legit passenger hides behind a name-keyed graph; the gate
  fails closed on ambiguous lockfile edges and was proven against
  four negative shapes (fuzz arrival, root serde_json, the zejtron
  blind spot, the second-version smuggle). Docs synced: README's
  doctrine section (the documented exception becomes the enforced
  carve-out map), Cargo.toml's dependency history note,
  `docs/MAINTENANCE.md` (the gate table's section 17 row, the
  weekly lane's family-law paragraph).
- night-independent-4 follow-up: the weekly lane's auto-merge arm
  rides rebase inside the ruleset's merge-method law, and red lanes
  close themselves — the first zero-secret weekly pull request
  (#7, 2026-12-10) armed `gh pr merge --auto --squash` against a
  main-quality ruleset that allows merge and rebase only: the arm
  succeeds (the repository still permits squash globally), the
  dispatched required check went green, and the platform then
  refused the only method it had been given — the pull request
  stood armed and green-checked for forty minutes until the owner
  closed it by hand, the manual chore the zero-secret conversion
  exists to abolish. The arm now rides rebase (the method the
  estate's internal research pull requests already merge through;
  the single-commit contract holds — the branch commit carries the
  notes in its body and the rebase merge replays it intact, so the
  squash-only `--body` override retired with the method), and the
  post-merge witness became the post-ship witness: inside a wall
  sized to outlive the check job's own fifteen-minute ceiling it
  watches for both endings — on merge it confirms and dispatches
  the gate onto main as before, on a red required-check conclusion
  it closes the pull request and deletes its branch (the owner's
  zero-parked-PR law; a red head can never merge). Docs synced:
  `docs/MAINTENANCE.md` (the ship paragraph),
  `docs/CREDIBILITY.md` (the dated ledger entry); the released
  changelog sections quote history and stay untouched.
- night-independent-4 law: the weekly ship's bot-approval wall is
  written law — the first full zero-secret arc (PRs #9 and #10) met
  GitHub's escalation control head on: a pull request authored and
  pushed by github-actions[bot] parks all nine pull_request
  workflows in action_required until a maintainer releases them,
  and the estate found no setting that bypasses it. The answer is
  the blessing, not the credential: one human approval per weekly
  ship releases the full nine-gate suite on the head, and from the
  blessing on the ship is fully automatic (green board, platform
  rebase merge, branch deleted, post-ship witness). The witnessed
  fallback is law too: a green, armed, unmerged lane PR the bot
  sits on (#9 sat twenty minutes, no disabling event) receives the
  identical rebase merge by hand after a fair window — the law is
  the method, never the actor; #10 fired untouched within a minute
  of green. The PAT-in-lane zero-touch alternative was weighed and
  rejected the same day: it re-introduces a long-lived credential
  the 2026-12-10 retirement abolished. Docs synced:
  `docs/MAINTENANCE.md` (the blessing law and the stall runbook in
  the ship paragraph), `docs/CREDIBILITY.md` (the dated ledger
  entry); the released changelog sections quote history and stay
  untouched.

## [v80.6.0-rc.1] — 2026-12-08

### Added

- night-cyber-blade-4: the realtime resource contract, the
  McLaren-shed lane that proves the cost the documents promise. The
  engine (`scripts/resource-contract/`) walks the compiled release
  binary through SURFACE / TAP / COLD / WARMUP / HIGH-OP / DRAIN with
  a 50 ms /proc sampler, two uinput keystroke writers (the proven
  storm bytes), a bpftool-backed kernel-side tap-memory witness, and
  a watchdog enforcing the five-minute law; the contract set carries
  the LTS document's verbatim targets (cold < 500 ms, player RSS
  < 50 MB, stability < 1 MB, idle CPU < 1% of one core, sustained
  CPU < 5%, tap memory < 1 MB) plus the owner's realtime precision
  bar (peak RSS < 5 MB) and the derived burst bar (25% of one core
  at five times the LTS schedule). The new CI lane
  (`.github/workflows/resource-contract.yml`, Dragon Guard -
  Realtime Resource Contract) builds the release-shape payload once,
  boots the KVM micro-VM on the newest distro-pocket kernel, and
  enforces every contract from the measured values on every push —
  the verdict relayed through the RRC-* sentinels, the JSON report
  riding the fenced console block into the step summary and the
  evidence artifact. The rootless unit battery
  (`resource_contract_selftest.py`) proves the parsers, the math,
  and the report rendering on any python3 machine.
- night-cyber-blade-1: the GPG trust estate re-keyed to the owner's
  LTS signing key (2026-12-02-era ed25519). The tracked anchor
  `assets/gpg/maintainer-9877FF11433117A3.asc` replaces the retired
  primary's file; the pin file now carries
  `42A3798A67CAA831A6B3A9269877FF11433117A3` and is read unchanged by
  build/gpg.rs and the runtime policy through the same include. The
  new anchor was verified against two independent out-of-band sources
  (keyserver.ubuntu.com and the owner's GitHub gpg_keys record) in
  isolated keyrings: the primary, the AUTH subkey, and both signing
  subkeys reproduce the owner-published fingerprint set and expiries.
  The release workflow signs only with the SIGN-CI subkey, pinned by
  the fingerprint `04A4E2E83F008DB5EDD3E3C8FE651912005874A7` with a
  fail-closed post-import check replacing key auto-selection; the
  secrets rename from `GPG_PRIVATE_KEY`/`GPG_PASSPHRASE` to
  `GPG_SUBKEY_SEC`/`GPG_SUBKEY_PW` rides the same commit. The three
  asset evidence sidecars were regenerated for the new anchor bytes
  and verify read-back on all three lanes. Living docs synced
  (VERIFY_RELEASE.md, MAINTENANCE.md, INNOVATIONS.md,
  signature-assets.md); the frozen records keep the retired key era
  as history.
- night-cyber-blade-2: the public support lane moved from Ko-fi to
  Open Collective (`opencollective.com/oxyzenQ-systems`), the one
  badge surface the branding law allows, now in the brand purple
  `#A855F7` — the Ko-fi badge's `#7C3AED` was the one off-palette
  color the end-to-end branding audit found. README (header badge,
  Support section, support policy), `.github/FUNDING.yml`
  (`open_collective: oxyzenQ-systems`, `ko_fi` retired), the branding
  and rules docs, and COMMERCIAL_LICENSE.md section 7 all name the
  same lane; frozen records keep their Ko-fi wording as history.
- night-business-1 verification: the removal committed earlier this
  day (`e82228a3`) re-proven from the root by the internal-audit
  lane, recorded in
  `docs/audit-night-internal-audit-1.md` (the financial-address
  hygiene section) — a full-tree sweep over every address family
  (bech32, EVM, BTC base58, Monero, Tron, Doge, coin-context words)
  returns zero address-shaped strings, the `qr/` assets are absent,
  the three signature manifests carry no stale rows and verify
  read-back on all three digest lanes, `.github/FUNDING.yml` names
  `ko_fi: rezky` alone, the live Ko-fi page (ko-fi.com/rezky) shows
  no crypto surface, and the git history is intentionally preserved
  as the honest record of the retirement.
- night-internal-audit-1: the end-to-end internal security
  classification of the whole tree, published as
  `docs/audit-night-internal-audit-1.md` for long-term trust — the
  malware/spyware/ransomware/backdoor/covert-collection threat
  classes walked with file-and-line evidence against head `34f5e19`,
  the complete filesystem-write, network, process-spawn, and
  persistence inventories, the ring-0 helper-surface proof (no
  probe_read, no printk, no identity helpers, no network helpers;
  the notice relay is TEST_RUN-driven and never attached to a
  socket), the live re-verification of the prebuilt object blake3,
  the pinned GPG fingerprint (independent RFC 4880 parse), and the
  root-level night-business-1 crypto-address re-sweep (zero
  address-shaped strings, no QR assets, manifests verify read-back).
  Verdict: clean in scope. The findings ledger records four accepted
  postures (keystroke-metadata nature, the codeql tag pin under the
  freshness gate, the system-curl TLS inheritance on the opt-in
  update check, the bounded notices-ring sanity gate) and one
  comment-only staleness (the tap header's "16-byte" line rides the
  next ebpf-touching commit). docs/README.md, SECURITY.md, and
  CREDIBILITY.md now point at the classification.
- night-business-1 (owner call): every public cryptocurrency payment
  address left the project to its root — the README crypto-donations
  section, the COMMERCIAL_LICENSE.md payment apparatus (section 7
  rewritten to the owner-arranged private lane, section 8's
  verification steps reworded, the zelynic crypto-section pointer
  dropped), the three QR images and their rows in the
  asset-signature registry, and the recipes that hashed them; the
  three evidence sidecars were regenerated with the pinned b3sum 1.8.7
  and verify read-back on all three lanes. The public policy is
  final: Ko-fi (ko-fi.com/rezky) is the one public support lane,
  oxyzenQ@proton.me is the business contact, no public crypto
  donation address ever again, personal wallets stay separate from
  project infrastructure. The retired-address warning is published in
  the README and the license document: the old wallets are deleted,
  zero owner — never send funds to any address seen in an earlier
  version of the project. RULES.md and docs/BRANDING.md carry the new
  no-public-address law.
- night-depth-cleanup-Z-1: the end-to-end master depth cleaning of
  the living docs and the commented code (archive excluded,
  source = truth, every claim verified against its code before any
  edit): the pin estate told once via `ALL_PINS` (README diagram +
  ZACTRIX_SECURITY's attack-surface summary, TCB row, and a currency
  note on the dated 6-pin measurement), the eleven-variant
  `AttachError` count, the 0.44 certified ceiling in entry 1, the
  release lane's hyphen law in README, the five-lock list, the
  Dragon Guard family list (+codeql, +proofs), the `-V` exact-format
  blocks carrying the runtime-depths suffix the source prints, the
  ZACTRIX_LTS certification records annotated with their Z4/Z5
  supersessions, the retired-heartbeat comment cluster rewritten to
  the evented wake + 60 s backstop across nine files (one
  user-visible log string included, verified unpinned first), the
  16/24-byte and 16/17-byte numeric slips, the `name@0` SAFETY fix,
  the layout map's orchestrate.rs pointer, the verifiable
  split-record notes, the xenric-1 note told once with pointers —
  and two sweep findings REFUSED where the code or a live run said
  otherwise (entry 56's 11-test count proven live; the "six proofs"
  phrasing accepted). `docs/audit-night-depth-cleanup-Z-1.md`.
- night-zen-lts-Z-4: the sharpest-skill audit
  (`docs/audit-night-zen-lts-Z-4.md`) — the claims battery run live
  on a fresh release build (golden corpus 144/144 byte-identical
  including the PROOF 2 voice-lifetime law, tamper-sig probe 2/2
  arms on the shipped binary shape, the per-preset verifier rows
  matching docs/ZACTRIX_AUDIT.md to the digit), the detmath hot path
  audited for gains and judged peak (the frozen-coefficient lane
  already removes the prewarp from the per-sample loop; the honest
  skip is documented with its why), and the carried residuals
  re-listed with their lanes.
- night-zen-lts-Z-3: gate-keepers section 16 —
  `scripts/gates/check-prebuilt-parity.sh` wired as the freshness
  contract's push-time arm (the arm its own header claimed but no
  lane owned; same honest-skip contract as section 15, fail-closed
  when the pinned b3sum is present), the `tests/build_modules.rs`
  integration target that wakes the dormant `#[cfg(test)]` trees
  under `build/` (21 tests that cargo never ran for a build script,
  now in every `cargo test`), the manifest schema law in
  `build/prebuilt.rs` (`manifest_schema` reads `schema = 2` back and
  the registry lane refuses any other value by name), and
  `docs/audit-night-zen-lts-Z-3.md`.

- night-depth-hardening-gems-1: the per-signal identity
  re-verification in the orphan reaper (`ReapOutcome::Refused` — the
  player identity is re-proved from the live `/proc` surface before
  EVERY signal flies, closing the pid-recycle window the one-shot
  night-total-lts-1 gate left) with its pinning tests, the
  non-positive-pid refusal in `pid_alive` (a planted u32 wrapping
  through i32 would make `kill` read a PROCESS GROUP target) mirrored
  by the planted-data guards in `wake_player` and the detach reaper,
  the failure-lane marker hand-over (`hand_error_marker_to_desktop_user`
  — a failed attach's doctor marker is now readable by the desktop
  user it exists for), the real kprobe-blacklist paths in the
  `KprobeBlacklisted` wording, the pan-law comment corrections, the
  fade-out drain rate floor, and
  `docs/audit-night-depth-hardening-gems-1.md`.

- night-zen-lts-Z-3 (follow-up): the changelog ledger healed to its
  one-anchor law — the audit entries moved under the single
  content-bearing `## [Unreleased]` at its designed spot (directly
  after the newest version section) and the bare stray heading that
  rode mid-file since v80.5.2-night.1 retired (the exact litter the
  night-release-2 heal retires at bump time) — and the version-to
  battery's fixture extraction now includes `heal_bare_ledger_anchors`,
  which the carry calls first (the extraction without it made every
  fixture run skip the heal law behind a command-not-found).

### Changed

- night-zen-lts-Z-3: honesty drift fixed across the infra estate —
  `deny.toml`'s stale step count, `crates-io.yml`'s false "no
  prebuilt-parity gate" claim, the pre-commit hook's shell-quad
  wording, the MAINTENANCE gate table carrying rows 15-16 at last,
  and the four unsafe blocks in stamp.rs's test tree carrying their
  own SAFETY arguments again.

- night-depth-hardening-gems-1: the orphan module doc now states the
  matcher's real contract (two NON-EMPTY tokens, the empty-token skip
  is the tested behavior) instead of the drift the audit corrected.

## [v80.5.9] — 2026-11-28

### Added

- night-cafe-mclaren-5: `scripts/gates/check-package-size.sh`, the
  package-size gate (gate-keepers section 14 and a pre-upload step in
  the crates-io publish workflow): the publish tarball must measure
  under the crates.io 10485760-byte upload cap on the real
  `cargo package --locked --no-verify` output, with the ten largest
  members named in the failure log. The detector axis the crates.io
  413 Payload Too Large incident exposed as missing: the cap is the
  server's own number, and strictly-smaller-than is the law (a
  tarball at exactly the cap fails the gate).
- night-cafe-mclaren-5: `docs/audit-night-cafe-mclaren-5.md`, the
  incident audit: the measured registry baseline (every published
  version rides ~700-718 KB against the cap, dragon.1 and dragon.2
  both live at 701869 and 702388 bytes), the tarball composition
  today (173 members, zero webp/png/gif members, the README and the
  CHANGELOG aboard), and the live-registry proof that crates.io
  rewrites the README's relative asset references against the
  repository, so the registry page renders without any README
  rewrite.

## [Unreleased]

## [v80.5.8] — 2026-11-27

### Added

- night-cafe-mclaren-1: `scripts/gates/check-version-parity.sh`, the
  read-only CI arm of the version bump — every own-version sibling
  manifest must equal the root version, every sibling lock its
  manifest, the root lock the root package, with the discovery law
  imported verbatim from the bump script itself. Wired as gate-keepers
  section 11.
- night-cafe-mclaren-1: `scripts/dev/test-version-to-sibling-scan.sh`,
  the discovery battery — a future `cosmostrix-*` lane (or any manifest
  the repo authors, at any depth) rides every bump, while cargo-package
  extractions, vendored manifests, `.git` trees and `version.workspace`
  members stay invisible. 11 checks, wired as gate-keepers sections
  12-13 alongside the changelog battery, which rides CI for the first
  time.
- night-cafe-mclaren-2: `docs/audit-night-cafe-mclaren-2.md`, the
  engine and architecture depth audit — RT-safety, determinism, ring
  budget math, and the honest enforcement map, with the numeric
  proofs committed beside it (`scripts/audit/mclaren2_math.py`).

### Changed

- **night-learning-into-darkness-1, AXP1-ZnQ (Architect's eXecution
  Protocol 1) — no CI lane marries a hardcoded server again.** The
  owner named the bottleneck after the v80.5.8 week (an apt lane dead
  on a runner-image repo answering 403 "no longer signed", the
  fallback's repoint target itself a hardcoded address): the answer is
  a tested address pool the bot curates, `repos-for-ci/apt-mirrors.txt`
  (12 candidate Ubuntu mirrors, probe-verified at authoring time — 12
  of 15 candidates answered 200 on `dists/noble/InRelease`;
  `security.ubuntu.com` excluded on purpose, it serves the security
  pocket, not the archive). Two stdlib-only commands share one probe
  core (`scripts/dev/axp1znq_probe.py`): the failover resolver
  (`axp1znq_resolve.py --first`) walks the catalog top to bottom and
  hands the lane the first address that actually answers — the owner's
  scenario proven live with four planted dead lines (NXDOMAIN,
  blackhole timeout, closed port, 404-on-probe-path) all detected DOWN
  and the first live address winning; the Sunday refresher
  (`axp1znq_refresh.py`) re-probes the whole catalog after the
  dependency update, keeps an address only when it answers AND serves
  a fresh index (the InRelease `Date:` header is the witness, default
  max age 14d), writes the survivors back in their authored order
  (never a latency leaderboard), leaves the dead as dated tombstones,
  prunes oldest-first at the 100-line cap, and carries the
  never-empty guard (zero alive = the file is NOT rewritten, the lane
  warns and names CALL THE OWNER — the one critical it escalates).
  The wiring: the refresher rides the maintenance lane after `cargo
  test`, so the one weekly commit carries deps AND addresses (its
  note lands in the commit body beside the sweep's), and the apt
  fallback's repoint target is the resolver's pick — a catalog with
  nothing alive fails the lane loud, never a dead default. Every
  mention of the bot's name now carries its expansion, by the owner's
  standing law. Proof-of-law tests all pass: idempotent rerun writes
  nothing, dry-run writes nothing, the never-empty guard holds, the
  cap prune drops the oldest tombstones first. The follow-up pass
  closes the claimed-but-unenforced gap: the floor law is real
  (`--min-lines`, default 10 — an alive pool under it warns by name
  while the survivors still write), the probe timeouts say what they
  bind (an HTTP probe rides the whole-request timeout alone, the
  connect timeout binds only the host:port kind), the protocol docs
  carry their first runner verdict (2026-11-27: the maintenance pass
  found mirrors.kernel.org dark and the catalog now holds its dated
  tombstone), and the docs index links the protocol's front door.
- night-learning-into-darkness-1, the follow-up pass: the resolver
  adoption went estate-wide — every apt fallback lane in the CI
  workflows now repoints at the AXP1-ZnQ (Architect's eXecution
  Protocol 1) pick instead of a hardcoded `archive.ubuntu.com`:
  `ci.yml`, `codeql.yml`, `miri.yml`, both `kani.yml` seats,
  `proofs.yml`, `rates-parity-arm64.yml`, all seven `supermassive.yml`
  seats and both `supermassive-e2e.yml` seats (16 sites this pass,
  17 over 9 workflows with the maintenance lane's original wiring;
  zero hardcoded repoint targets remain). The in-container `deb`
  fixture lines the e2e guests write stay as they are — sandbox
  fixtures, not host repoint lanes, and the honest open adoption
  surface. The probe laws moved from claimed to proven: the new
  loopback harness `scripts/dev/axp1znq_edge_proof.py` controls a
  fake InRelease's `Date:` header and walks the verdict paths end to
  end (stale refusal with the never-empty guard holding, the
  failover pick ignoring a reported age, the all-dead exit-1 loud,
  the fresh survivor written back — all four green), doubling as the
  probe core's regression gate. Docs synced: the protocol page's
  adoption paragraph, the maintenance page's consumer claim.
- night-cafe-mclaren-2: the TPT prewarp clamp ceiling rides one
  certified constant (`FC_CERTIFIED_FRAC = 0.44`) at all three call
  sites — the former `0.45 * sr` ceiling let the f32 argument land one
  ULP past det_tan's `0.45 * PI` certificate at the 48k/96k/192k device
  rates, and the init side's broadband ceiling could hand the render
  loop exactly that fc. Shipped presets are bit-identical (their
  broadband start sits under both ceilings), so every golden
  coefficient and hash row reads what it read before.
- night-cafe-mclaren-2: the audio rate negotiation now matches the
  default config's own (channels, sample format) family — the former
  any-family match could apply a rate from a foreign combo's range and
  fail startup on a device that never offered it.
- night-cafe-mclaren-2: the parameter-bounds docs name the true
  enforcement — registry-authored constants, CI-proven in-range and
  bit-stable by the registry test tree, detmath domain asserts as
  tripwires, `validate_and_clamp` as the contract any future loader
  must call (it had zero production call sites while two doc blocks
  claimed it ran at load time).
- night-cafe-mclaren-2, the release blockers named and fixed: the
  Kani lane died at "Install system dependencies" on the runner
  image's packages.microsoft.com noble repo answering 403 Forbidden
  ("no longer signed") to every plain `apt-get update` — kani.yml
  (both seats) and maintenance.yml now ride the ci.yml fast-path
  idiom (install from the image's own lists, which the broken repo
  cannot touch), with the fallback disabling the third-party repos
  the payload never needs; and PROOF 7's relative law rides each
  lane's FLOOR across the interleaved rounds instead of the totals —
  the LTS-6.8 leg watched the early-exit totals invert (unmapped 5.8%
  above press while the sibling early exit sat below it), and drift
  only ever adds time, so the floor estimator cannot be sunk by it
  (burst-model Monte Carlo: totals false-fail 15/500, floors 0/500).
  The same leg's RECORD table had divided by the repeat count twice
  and printed 0.0 for every class — mean and floor now print true
  ns/call values.
- night-cafe-mclaren-1: the bump's sibling discovery excludes any
  `/target/`, `/vendor/` and `/.git/` path segment at any depth —
  planted manifests under a lane's `target/package/` extraction and
  under `vendor/` were discovered by the shipped scan and would have
  been force-rewritten to the release version (corrupting vendor
  checksums); the four real lanes still list, and the script header's
  stale sibling list gains the `proofs/` lane it forgot.
- night-cafe-mclaren-1: the changelog battery's F1 fixture seeds its
  body directly under the anchored `[Unreleased]` heading — the old
  append-at-EOF builder assumed the running section is last, the live
  ledger carries the archive sections below it, and 6 checks went red
  on the shipped tree while the carry itself was healthy. 24 passed,
  0 failed.

## [v80.5.7] — 2026-11-26

### Changed

- **night-arc-gems.3, every live license claim names both doors.**
  The help reference closed with a stale single-door line
  (`License: AGPL-3.0-only | …`) that predated night-release-2 and
  carried its own copy of the string — the exact drift the shared
  const exists to prevent. It rides `cli::LICENSE_LINE` now
  (byte-identical to the `-V` signature's line), the pinned footer
  test asserts against that same const, and the sibling manifests
  that still advertised the copyleft door alone (the eBPF tap, the
  proofs crate) carry the SPDX-honest dual expression the root
  manifest publishes, story comment included. The eBPF license
  comment names both doors too; the prebuilt lane re-baked through
  its one writer (object bytes unchanged, tree digest refreshed).

## [v80.5.7-dragon.2] — 2026-11-26

### Changed

- **night-arc-gems.2, the zero-warning law goes unconditional — a
  warning is a failure in every build, not only in CI.** The
  night-strict-warnings-1 gate rode `ZYLAXION_STRICT_WARNINGS`: CI
  exported it, so CI compiled one-warning-fails, while a local build
  without the env printed warnings nobody ever saw — and the audit
  harness's #[path]-included profiles bridge hid its unused names
  behind a blanket strict-only allow (`Preset` and `registry_names`
  surfaced exactly that way in the owner's `zactrix-audit.sh` run).
  Every crate root now carries `#![deny(warnings)]` directly (the
  root crate, the audit harness, the three fuzz targets, the eBPF
  tap), the four build scripts' env machinery is deleted (the two
  scripts that had no other job are gone), every workflow's env
  export is removed, and the registry bridge is split honestly: the
  four live names ride with no allow at all, the registry identity
  name carries the same documented-pending-consumer allow as the
  engine identity, and the harness-only exemption is named by a
  per-includer marker cfg (`zylaxion_audit_surface`, emitted by the
  harness build script) — root builds verify every name live again,
  this time under a gate that cannot be switched off. The eBPF
  source change rides its one-writer re-bake: the prebuilt object and
  manifest are regenerated in the same commit.

## [v80.5.6] — 2026-11-24

### Added

- **night-netrunner-Z1, the eBPF supply-chain attestation — the
  loader refuses what the seal does not name.** Three circles, one
  module (`src/ebpf/attest/`): the GPG commit-signature stamp
  (`build/gpg.rs` + `assets/gpg/`: HEAD's signature verified against
  the pinned maintainer key in an isolated throwaway keyring,
  `ZYLAXION_VCS_COMMIT_SIG`), the sig ladder's D5 commit-signature
  row (six depths now; an unsigned HEAD honestly reads 5/6 TAMPERED,
  exit 2 — never a silent pass; a foreign signer is named by
  fingerprint, the MITM shape), the loader's anchor gate (attach
  re-hashes the embedded tap object against the build-time stamp
  BEFORE anything else it does and refuses the load as
  `AttachError::ObjectUnsealed`, marker code 10 — until now a binary
  that failed `sig` still attached its ring-0 payload), and the
  attestation transparency log (`/var/lib/zylaxion/attestation.log`:
  every successful attach appends one hash-chained record — the
  loaded object's digest, the commit, the commit-signature state,
  the chain step, the timestamp; `sig`'s new `attest-log` field line
  replays the chain and names the first break by line number). The
  object-anchor verification core moved from `info/signature.rs`
  into `ebpf/attest/` so the D4 row and the loader gate share ONE
  implementation; the Kani marker-code proofs and the tamper-sig
  probe's control arm were widened to the new shapes (the probe now
  derives its expectation from the repo's own HEAD, so CI builds
  from unsigned commits verify the honest 5/6 verdict). Docs:
  VERIFY_RELEASE.md (the sixth depth and the gate), GLOSSARY.md
  (anchor gate, attestation transparency log), INNOVATIONS.md entry
  55.

- **night-netrunner-Z2, the sampled tier — the proof layer between
  unit pins and solver theorems.** The zelynic night-frontier-Z6
  lineage names two proof instruments; this estate carried only the
  for-all half. Landed, adapted to this tree's own law: the gain-law
  core extracted to ONE crate-path-free, std-only module
  (`src/engine/gain.rs`: the volume clamp cell, the
  percent-of-default gain law, the default constant, the PRNG's
  signed-float mapping — a pure move, every former site keeps its
  compatibility seat); the detached `proofs/` package (the fuzz
  workspace's own detachment shape, the five-lock estate — the root
  manifest's Cargo.lock never sees proptest) whose harnesses
  compile the law files by `#[path]`, the SAME bytes the binary
  ships; and the per-push CI lane (`.github/workflows/proofs.yml`,
  rootless, stable-only on the pinned 1.98.1 toolchain, the
  fifteen-minute estate ceiling) running eleven properties over the
  included cores — the volume clamp and band identity, the gain
  monotonicity, the end-to-end control-map write path, the signed
  mapping's symmetric range (the old divisor bug's +3.0 escape is
  the regression it exists to catch) and injectivity, and the
  Hinnant calendar's month-length and monotone laws. A red is a
  real counterexample with a shrunk witness; the regression store
  (`proofs/proptest-regressions/`) replays every one ever caught.
  Measured: 11 tests in 0.02 s locally, the lane's run step the
  exact CI command. Docs: INNOVATIONS.md entry 56; the audit
  counts synced (41 test files / 327 functions, the five-lock
  estate named in RULES.md and MAINTENANCE.md).

- **night-frontier-Z17, the concurrency census — the interleaving
  theorem weighed and answered NO, on the record.** The zelynic
  lineage's one missing tier (an exhaustive interleaving theorem
  over a multi-actor concurrency protocol) was asked the honest
  prior question: does the target class exist in this tree at all?
  The census enumerated every cross-thread and cross-CPU share —
  the SPSC `HeapRb` bridge, the volume cell, the ArcSwap snapshot,
  the crossbeam channel, the kernel `fetch_add` counters, the flat
  signal/wake flags, the per-instance PRNG cells — and the finding
  is structural: zero `compare_exchange`, zero CAS retry loops,
  zero packed-word multi-actor protocols; every share is
  vendor-owned, already-subsumed by a standing Kani for-all
  theorem, or commutative by construction. Verdict: STAND-DOWN,
  recorded — no instrument lands, no dependency joins, and the
  census itself is the deliverable (`docs/audit-night-frontier-
  Z17-census.md`), so the LTS claim stays honest on the refusal
  side too. Live evidence: the census's own fresh runs
  (`ring_lanes` 2/2, `live_lanes` 2/2, 0.01 s each). Docs:
  INNOVATIONS.md entry 57.

### Fixed

- **night-release-1: the v80.5.5 release lanes went red on two
  first-exposure gaps the Z1 night left behind — both fixed, no
  weakening of any gate.** The Release lane's post-build gate still
  grepped the five-depth verdict literal `SIGNATURE: AUTHENTIC (5/5
  depths verified)` while the ladder has printed six depths since
  the D5 commit-signature row landed; the gate now greps the same
  literal the test tree pins
  (`test/commands/sig_tests.rs`, `6/6`), with a comment naming the
  sync duty. And `cargo publish`'s verification build died with
  `couldn't read build/../assets/gpg/pinned-maintainer-fpr.txt`:
  build/gpg.rs and the runtime attest policy `include_str!` the
  pinned fingerprint at compile time, but the package `include`
  list never carried the file — the fingerprint now rides the
  package, while the armored public key deliberately stays a
  repo-side lane (a tarball build has no HEAD to verify; the lane
  fail-closes to the honest `no-vcs` state). Evidence: the Release
  run 72 log (the gate error line) and the crates.io publish run
  33 log (the build-script compile error); reproduced locally on
  `d5574d4` — the built binary printed
  `SIGNATURE: AUTHENTIC (6/6 depths verified)` while the gate asked
  for `5/5`, and `cargo package` lacked the pin file. The re-cut
  tag must be signed (the D5 row fail-closes on an unsigned HEAD —
  that is the verdict working), so the tag move belongs to the
  signing machine.

- **night-release-2: the crate's license metadata went back to
  naming both doors — `AGPL-3.0-only OR LicenseRef-Commercial`.**
  v80.5.0 taught the registry law the hard way (bare `Commercial`
  is not an SPDX identifier; the server answered 400 and the
  release never landed) and the field retreated to the copyleft
  door alone, so crates.io advertised a single AGPL-3.0-only license
  while the commercial door lived only in COMMERCIAL_LICENSE.md.
  The SPDX-honest dual form is the `LicenseRef-*` namespace — a
  locally defined license the registry never has to resolve — and
  the sibling zejtron line has published exactly
  `AGPL-3.0-only OR LicenseRef-Commercial` on every release since
  2026-11-21, so the expression is proven registry-accepted. The
  manifest now carries it (night-release-2), the comment above the
  field tells the whole refusal-and-return story, and the fixed
  metadata lands on the NEXT version bump — the already-published
  80.5.6-arc.1 is immutable on crates.io, versions are never
  rewritten.

## [v80.5.2-night.1] — focus and be honest — 2026-11-21

### Changed

- **night-depth-hardening-4, the second measurement round — the
  deep proofs ride push, nothing skips.** The Kani deep job's
  `workflow_dispatch`-only gate is retired: the owner's no-skip
  verdict on the skipped deep legs is answered with walls, not
  words. The gate existed because five legs outmeasured any push
  wall; three rounds of probe-ladder forensics (every number
  measured on the pinned Kani 0.68.0) found the bombs INSIDE the
  production bodies, not in the harness shapes: `str::lines()`
  ran CBMC out of memory at the 90 s mark on a seven-byte FULLY
  CONCRETE probe; the cmdline matcher's `split(closure).filter()`
  iterator died at the 300 s mark on an eight-byte probe with ONE
  symbolic byte; the cap arm's per-char `collect()` ground the
  121-character probe past the six-minute mark even after the
  char-boundary slice. The three bodies are flattened to manual
  scans the verifier's pointer model carries flat —
  `keep_last_lines` walks `\n` directly (the trim already eats the
  CRLF `\r`; the equivalence is pinned), `cap_and_join_at` carries
  the cap-generic cut mechanism (production binds the 120 constant,
  the unit tree's 200-character probe pins the binding), and
  `cmdline_matches_player` walks NULs in one flat pass (every
  refusal shape pinned, including un-NUL-terminated and
  empty-token forms). The harnesses follow the measured shapes: the
  keep selector's calls ride inside the match arms (an indexed
  `LOGS[count]` read phis symbolic pointers into the instance), the
  cap probes quantify the mechanism at a small cap, and the cmdline
  law rides the REAL 24 production bytes — every deep leg now
  measures 2-12 s locally (the classifier trio 2/3/2 s, the tail
  pair 12/8 s, the cmdline 9 s) against the fifteen-minute cap.
  The classifier trio graduated to the fast lane's new
  `errno-classifiers` family; the deep job's matrix is the three
  remaining legs, on every push. Two equivalence pins joined the
  unit tree (327 tests); the bodies' own doc comments record every
  measurement so the next reshape starts from evidence.

- **night-fly-1, the stale verification prose — the release notes
  answer with the live UID reality.** The verification block every
  release page prints (`### GPG signature`, emitted by
  `scripts/release/generate-release-notes.sh`) still told verifiers
  to expect `Good signature from "Rezky Cahya Sahputra (cosmic
  dragon)"` — a shape gpg stopped printing once the proton UID
  became the signing key's primary: a live `gpg --verify` against a
  real v80.5.1 artifact answers `Good signature from "rezky_nightky
  (oxyzenQ) <oxyzenQ@proton.me>" [ultimate]` with the noreply
  identity as the `aka` line, so the expected verdict the notes
  taught was stale. The generator now emits that live reality (the
  proton-primary Expected line with the aka noreply identity), and
  the 19 published release pages that carried the stale line were
  patched in place by exact-string replace (nothing else touched; a
  full re-fetch of all 37 releases re-verified zero residual). The
  depth audit found nothing else stale: the tree carries no legacy
  contact-address variant anywhere (plain or obfuscated), the other
  contact surfaces (SECURITY, CLA, NOTICE, QA, CONTRIBUTING) name
  the proton or noreply identity only, and the fingerprint claims in
  docs/VERIFY_RELEASE.md were recomputed and all three match their
  layers (manifest `247d2835ac8bde6a` byte-proved on a live `-V`,
  proton authors `66771e5f273b9cae`, retired authors
  `c97b13f816035d55`). VERIFY_RELEASE.md's GPG lane — which named
  no fingerprint and no expected verdict at all — now carries the
  keyserver import line, the out-of-band fingerprint, and the same
  expected verdict the release notes print. Verified live: the
  generator's emitted block byte-matches the owner's actual gpg
  output; the identity surfaces byte-proved on a source-built eBPF
  build (`Signature: Pure eBPF builtin — Official Build by
  rezky_nightky (oxyzenQ)` year-free, `sig` five-depth AUTHENTIC,
  contact proton); full test suite 308/308 green.
- **night-fly-1, the fifteen-minute wall and the two-layer
  fingerprint — the estate's CI clocks come down and the verification
  prose answers the signing subkey.** Two owner laws landed together:
  no auto-triggered CI may run past fifteen minutes, and no test lane
  keeps a schedule — every test wakes on a commit to main alone, and
  only the maintenance and publish contracts keep their clocks. The
  close retires the four Sunday schedules (audit, fuzz, kani, miri;
  the header and inline comments re-taught to the live posture),
  returns the five atomic Kani proofs to the on-demand lane with the
  fifteen-minute cap replacing the ninety-minute one (the fast
  fourteen ride every push under their measured twelve-minute caps),
  moves the fuzz deep session onto the manual dispatch at 300s per
  target (the 900s weekly shape overran the job's own ten-minute cap
  — the scheduled session could never have completed honestly), and
  retires the claims lane's twenty-minute cap whose
  night-frontier-2B justification lives in other lanes now. The docs
  follow the law (RULES.md's CI contract and INNOVATIONS.md's two
  cadence phrases re-taught), and the verification prose gains its
  second fingerprint: the release signature is made by the primary's
  active signing subkey, so `gpg --verify` prints `using EDDSA key
  3EE4A49C78630A16E176DB2B3C9EB25BF0407781` while the primary
  `F5324E0967F104D58CE025F347A50AEF4B65AAC2` stays the import and
  trust anchor — VERIFY_RELEASE.md, the release-notes generator, and
  the published release pages now carry both roles (the generator
  self-test pins the subkey line), and a verifier greping the live
  output byte for byte answers everywhere. Verified: keyserver
  fetches by both fingerprints return the same keyblock (the primary
  ed25519 [SC] certificate with the proton and cosmic-dragon UIDs and
  the 3EE4A49C signing subkey), the generator self-test is green, and
  every auto-triggered job in the estate parses at or under fifteen
  minutes with the schedule grep answering maintenance.yml alone.

- **night-solid-defense-1, AXP1-ZnQ (Architect's eXecution Protocol 1)
  — the Sunday security sweep gets
  its sentinel name and the owner's red button.** The owner sleeps
  through the Sunday 10:00 WIB run, so the weekly dependency sweep now
  carries a supply-chain sentinel instead of a bare updater:
  `scripts/dev/security-sweep.py` audits every tracked lockfile with
  `cargo audit --format json` twice — once before the update (the HEAD
  snapshot) and once after — and classifies the diff into the two
  scenarios that matter. An advisory an in-range bump clears is
  reported in the job summary as an urgent auto-update (the tree was
  exposed before the sweep, it is clean now) and the run stays GREEN,
  with the update commit body carrying the sentinel's note; a finding
  nothing in the current requirement set can reach keeps the run RED
  after the update commit lands — the summary says CALL THE OWNER and
  names the reason per finding (a patched release exists but no
  requirement reaches it, so the manifest must move deliberately; or
  no patched release is published, so the dependency wants watching or
  replacing), with the CVE alias rendered beside the RustSec id when
  the advisory carries one. Identity (night-solid-defense-1, the
  zejtron shape ported whole): the verdict speaks under the owner's
  sentinel name — every banner, GitHub annotation (`::error::` /
  `::warning::`) and summary signs as AXP1-ZnQ (Architect's eXecution
  Protocol 1), so a red Sunday names
  its watcher and the run list reads like a sentinel on watch. The
  scan-only dispatch rides the same port (`scan_only`, the zejtron
  night-supply-1 red button): one dispatch, the advisory state of
  every tracked lockfile, ship nothing — no update, no checks, no
  commit. One deliberate divergence from the reference: zejtron's
  verdict gates the commit lane and ships nothing while red; this
  tree lands the fixable bumps first and raises the red after (the
  owner's explicit contract here). The final verdict step is the
  job's only exit-1 point (`if: always()`, a missing verdict file is
  RED), so fixable bumps always land before the red is raised;
  remaining unmaintained, unsound and yanked warnings fail the run
  exactly the way `--deny warnings` fails them in the canonical lane;
  and a scanner that cannot run is a RED verdict, never a silent
  green. The closure rode two holes on the way through: cargo-audit
  0.23.0
  replaced the old bare `--json` flag with `--format json` and
  reshaped the report schema (vulnerabilities top-level, warnings as a
  per-kind map) — the parser was trained on the real 0.23.0 output and
  the scanner install is now pinned (`--version 0.23.0`, both lanes)
  because a scanner bump is a deliberate move, the same law the
  actionlint pin keeps; and the canonical lane's root-only scan left
  fuzz/, ebpf/ and scripts/audit/harness/ unaudited on every push —
  audit.yml and the local gatekeeper's [4/5] step now scan all four
  locks (the same surface the sweep classifies), so no two lanes can
  split a verdict on a sibling lock. maintenance.yml's job clock moves
  10 → 15 minutes for the measured additions (the cargo-audit install
  plus eight advisory invocations), inside the fifteen-minute
  auto-trigger ceiling. Verified: the parser answered real 0.23.0
  captures (a real vulnerable lock — time 0.1.45, RUSTSEC-2020-0071 /
  CVE-2020-26235, patched >=0.2.23; a real warnings-only lock — atty
  0.2.14, unmaintained + unsound; the repo's own four clean locks); a
  harness (unit + a fake-cargo end-to-end over the red call-owner
  scenario with a landed fix, an unreachable patch and an
  owner-review warning, the green-after-fix scenario with the commit
  note, the scan-error red, and the missing-verdict-file red) ran all
  green; the canonical verdict (`cargo audit --deny warnings`) over
  all four tracked locks exits 0 on the current tree; yamllint and
  actionlint 1.7.7 parse both touched workflows; the full
  gate-keepers run answers green; the naming commit's ten-lane
  battery answered all green (the Security Audit lane running the
  sentinel's four-lock loop twice, once per commit); and the red
  button was exercised LIVE on the real runner — the scan_only
  dispatch (maintenance run 44935331012, on the naming commit) shows
  the ship lane skipped at every step (no update, no eBPF bootstrap,
  no checks, no commit) while the sentinel's logs read
  `AXP1-ZnQ` (Architect's eXecution Protocol 1) pre-pass over the
  four lockfiles one by one and answer
  `AXP1-ZnQ: verdict: GREEN` — the first watch of the sentinel
  (Architect's eXecution Protocol 1),
  real, not claimed.

- **night-remake-1, the estate email sweep — the proton address is
  the only address the tree names.** The owner's OPSEC close: every
  trace of the retired provider address (and its obfuscated
  spellings — the dot-separated prose form and its partials) is
  hunted out of the estate end to end, the contact surface naming
  `oxyzenQ@proton.me` only. The sweep is verification-led because
  the migration already landed in stages: the masked authors layer
  (the previous night-remake-1), the `Cargo.toml` authors row, the
  `-V`/`sig` runtime surfaces, and every doc contact row
  (`COMMERCIAL_LICENSE.md`'s three licensing rows, `README.md`,
  `docs/BRANDING.md`, `docs/RULES.md`, `AI_AGENTS_READ_THIS.md`)
  already carry the proton address, so a case-insensitive sweep of
  the tracked and hidden files for the retired address, its
  obfuscated spellings, and the old provider's name returns only two
  historical prose notes naming the provider's NAME without the
  address — the fp= provenance note in `src/info/signature.rs` and
  the same note in `docs/VERIFY_RELEASE.md` — and both are reworded
  to the neutral "estate-wide retired address form", so the tree now
  carries zero provider residue at all (this entry deliberately does
  not quote the retired address either: a sweep note that carried it
  would re-contaminate the tree it closes out). The audit goes past
  the working tree: the repository is unshallowed and all 642
  commits are swept both by commit metadata (every author and
  committer email is the noreply GitHub identity, the oxchin
  collaborator identity, or the actions bot — no provider address
  anywhere) and by a per-commit blob grep across every revision —
  zero hits, the retired address never rested in any blob in the
  repository's history, so no history rewrite and no force-push is
  needed. The GPG verification path stays untouched by design: the
  release-notes generator's
  `recv-keys F5324E0967F104D58CE025F347A50AEF4B65AAC2` instruction
  pins the fingerprint, which is unchanged by the UID email update
  (the same key now carries the proton UID). Verified on the real
  artifact: the release binary's `-V`/`sig` render the proton
  contact, a strings(1) sweep over the binary finds zero retired
  provider bytes at rest (the contact materializes only at runtime,
  from the masked authors layer), and the full local gate (fmt,
  clippy, 308 tests, gate-keepers) is green.

## [v80.5.1] — the release gate learns the year-free claim — 2026-11-21

### Added

- **night-ux-orion-1, the loading helix — the indeterminate wait
  narrates itself.** A slow operation and a hung one were
  indistinguishable: `--check-update` shells out to `curl` (up to a
  15 s ceiling) and the terminal sat silent the whole time. The
  loading lane arms a background redraw on stderr whose first frame
  lands only after the operation crosses 100 ms — a fast path never
  draws, a slow one shows the DNA helix: two braille strands running
  the same ten-frame sweep in opposite directions (`⠋⠏ ⠙⠇ ⠹⠧ ...`),
  the request out and the answer back. The fallbacks are detection,
  never flags: a NO_COLOR terminal or one without a UTF-8 locale
  drops automatically to the rotating ASCII dash (`- \ | /`), and the
  paint rides the calm-grey tier (`#8B8B8B`) through the one-gate
  color law — plain wherever the gate lands Mono, and the indicator
  deliberately stays alive on a NO_COLOR terminal (as the unpainted
  dash) because a hang looks like a hang with or without color. The
  line uses the family's bracket grammar and is erased before the
  verdict prints — and only when a frame actually landed: a fast
  path's stderr stays byte-for-byte silent (no frame, no clear
  bytes), the clear blanks the drawn CELL width (a braille strand is
  three bytes per cell, and a byte-width clear would overshoot the
  screen footprint), and the redraw thread sleeps in poll slices so
  the finish join never adds a whole sleep leg to a fast verdict's
  latency. A piped stderr stays byte-silent. Zero new dependencies
  (std threads only), zero new CLI surface: the machine lives in
  `src/output/spinner.rs` (the zejtron night-ux-orion-1 loading lane
  ported beside the journal lane; the deltas are the documented,
  deliberate ones — no countdown sibling lives in this crate, and the
  paint rides this crate's one-gate law), wired into the one
  indeterminate site (`src/commands/update.rs`), with the frame
  tables, the style ladder, the lazy slot clock, and the clear
  contract pinned in `test/output/spinner_tests.rs`, and the live
  bytes — the piped silence plus both pty seats and their clears —
  witnessed by the `sm_ux.py` loading-lane probes.

- **night-ux-orion-2, the masterclass disclosure — the `-V` report
  names both doors.** The version report's ownership block was the
  one surface an auditor's scanner reads where the estate's
  dual-license truth was half-told: the report carried
  `License: AGPL-3.0-only` (the manifest's own field said the same)
  while the Commercial License shipped in the tree next to it, and
  the `Copyright:` row broke two conventions at once — a colon after
  the Copyright word where the Linux kernel, the Rust compiler and
  the rest of the family put none, and a materialized contact string
  where the masterclass form wants one universal line. The close is
  the zejtron night-ux-orion-2 disclosure ported byte for byte: the
  report renders `Copyright (c) 2025-2026 rezky_nightky (oxyzenQ)`
  (no colon, the year range naming the first and the current year of
  the holder's claim — the trailing year moves when a release lands
  in a new calendar year and freezes the day the claim changes
  hands) and `License: AGPL-3.0-only OR Commercial` (the dual-license
  SPDX OR expression, the exact string the manifest's license field
  now carries too, so `cargo search` and every corporate scanner see
  both doors in one field and one line). Both lines are ONE
  contiguous literal each (`src/cli/mod.rs`'s `LICENSE_LINE` /
  `COPYRIGHT_LINE`) — a line the release lane greps out of `strings`
  output must never ride a format! inline capture, so the bytes stay
  contiguous by construction and the verbatim pins
  (`test/cli/version_report_tests.rs`) fail in the unit run on any
  drift. The masked provenance law is untouched: the Signature
  manifest and the Depth-matrix still materialize from the masked
  layers (night-signature-advanced-1), the obfuscated author contact
  stays the family-wide registry posture (night-improve-10), and the
  owner credit rides plain exactly where every source header already
  carries it. The RULES.md and QA.md `-V` blocks and the GLOSSARY
  version-report row carry the same shape, so the docs cannot teach
  the old grammar.

- **night-ux-orion-2, the loading helix grows its estate — the local
  large-data loads narrate themselves.** The estate's three local
  waits were silent loads: `on`'s settle loop polls the control map
  while the detached player boots its engine, opens the audio server
  and voices the preset; `off`'s stop loop waits out the fade the
  player's watcher runs after the gate clears; the doctor's audio
  probe rides the device open and the audio server's own handshake.
  On a slow device, a busy host or a wedged audio server each
  crosses the 100 ms lazy threshold and the terminal sat
  frozen-looking — the same perception bug orion-1 closed for the
  update fetch, still open on the three local surfaces. The close
  rides the SAME machine, byte for byte: the same Spinner, the same
  HELIX table, the same lazy threshold, the same style ladder and
  clear contract — the helix seat on all three (`starting the sound
  engine`, `stopping the sound engine`, `probing the audio device`),
  a fast path never drawing (byte for byte silent stderr, piped and
  pty alike). The two lifecycle loops restructured their exits so
  the bracket wraps exactly the wait: the settle loop lands its
  three exits as a verdict enum (the loop cannot print or exit
  inside the bracket), the stop loop's budget verdict breaks out as
  a flag — the machine finishes and erases its drawn line before
  either verdict prints, the orion-1 law; the doctor collects the
  probe into a value first (the station's rows print after the
  finish, so no stdout print rides inside the bracket). Zero new
  dependencies, zero new CLI surface, zero new machinery. Pinned by
  the supermassive suite's loading-estate surface (`sm_ux.py`): the
  piped byte-silence law on all three seats, the pty draw's frame
  legality against the helix seat, the full-width clear contract,
  and the clean-stdout law — frames drew or did not, both green
  wherever the suite runs.

- **night-ux-orion-2, the estate standardization — every file carries
  the masterclass SPDX disclosure.** The tree's headers were the one
  place the dual-license truth stayed machine-unreadable: 265 files
  carried the legacy house form (`Copyright (C) 2026 rezky_nightky`
  + `SPDX-License-Identifier: AGPL-3.0-only`), a form no corporate
  scanner resolves to a holder and none names the Commercial door
  the tree ships. The close is the zejtron night-ux-orion-2 header
  standardization ported tree-wide: every code, config and doc file
  now opens with the masterclass SPDX form —
  `SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)` (the
  ISO-recognized holder line, the year range naming the first and
  the current year of the claim) over
  `SPDX-License-Identifier: AGPL-3.0-only OR Commercial` (the
  machine-readable OR expression — AGPL-3.0-only, or the Commercial
  License for closed-source use) — with the Markdown files carrying
  it as the four-line HTML-comment block and the shell scripts
  keeping their OS line. The gate that enforces the shape
  (`scripts/gates/check-headers.sh`) now accepts only the canonical
  form, so a legacy header cannot re-enter the tree through an
  unnoticed edit. The manifest's author row joins the masterclass
  posture (the holder name and contact exactly as the sibling
  manifests carry them), and the generators whose templates emit
  file headers (`scripts/engine/generate-detmath.py`'s HEADER, the
  prebuilt-manifest heredoc in
  `scripts/dev/regenerate-ebpf-prebuilt.sh`) emit the same form, so
  a regeneration cannot resurrect the legacy bytes. The RULES.md,
  BRANDING.md and CONTRIBUTING.md header templates and license rows
  teach the same shape, the masked provenance layers stay untouched
  (the D1 authors oracle still binds the claim it always bound —
  the anti-rebind machinery is not part of a header sweep), and the
  frozen CHANGELOG.md record keeps its exclusion.

### Changed

- **the v80.5.1 release close — the release gate learns the year-free
  claim, and the manifest license speaks SPDX.** The v80.5.0 tag's
  release CI failed on two gates, both taught by the tag push that
  branch CI never exercises. First, the release workflow's Verify
  binary step still pinned the retired year-suffixed manifest
  (`... Official Build by rezky_nightky (oxyzenQ) 2026`) — the shape
  night-ux-orion-3 retired — so the correctly year-free binary died
  on `Expected materialized signature manifest in -V`; the pin now
  matches the year-free claim the orion-3 task shipped (the release
  gate rides the same shape every other surface renders). Second, the
  first crates.io publish answered
  `400 Bad Request: unknown or invalid license expression`: the
  manifest's `license` field named the dual door as
  `AGPL-3.0-only OR Commercial`, but the registry accepts SPDX
  identifiers only and "Commercial" is not one. The field now carries
  the copyleft door alone (`AGPL-3.0-only`, the term the code is
  actually available under); the commercial door stays documented in
  `COMMERCIAL_LICENSE.md`, which ships inside the crate package, and
  the `-V` report's License line still carries the dual expression
  verbatim — the line is its own const (`src/cli/mod.rs`
  `LICENSE_LINE`), never derived from this field, so no runtime pin
  moved. The burned v80.5.0 tag stays retired with its gate records
  (a GitHub tag is immutable; the crates.io version was never
  consumed by the failed publish), and the estate releases as
  v80.5.1: the four manifests (root, ebpf, fuzz, audit harness) bump
  in one step, the lock files follow, and the prebuilt tap object is
  regenerated by the one-writer recipe (fresh object blake3
  `445e8a19b15b51d4c93d256812ad5adec15bdaace59ba49065a630abb7bfb128`,
  tree pin `7d98e4a9bcf95a3ef696ecc0af46bc87888e107a93db3f42b4f190a704af3f31`,
  the version mirror law holding across root, ebpf/, and the
  manifest's [contract]).

- **night-ux-orion-3, the claim loses its year — the holder renders
  without a claim year.** The Signature line ended with a year
  suffix (`... rezky_nightky (oxyzenQ) 2026`), a shape the owner
  ruled wrong: a year belongs to the front of a Copyright line,
  never as a suffix trailing the identity, and the masked manifest
  now carries the identity alone. The close is one generator truth
  edit and a re-run: `scripts/release/generate-provenance-words.py`
  drops the `" 2026"` tail from the `MANIFEST` truth string, the
  re-run emits the new 63-byte, 8-word masked layer (the at-rest
  invisibility assert still holds — no printable run of four or
  more bytes in the masked words), the fresh manifest fingerprint
  (`247d2835ac8bde6a`) and the fresh blake3 depth anchor
  (`b3:0f4a2f66ed24b96421509ec4f5e3b4f5688d984e8d6aacdfede18a27db451b0e`)
  are pasted into `src/info/signature.rs` (the authors layer keeps
  its night-remake-1 words untouched — the dual-layer fingerprints
  stay independent). The identity-binding machinery follows the
  manifest: `identity_core()` extracts the tail after the
  `"Official Build by "` marker verbatim (the old year-strip would
  have read the year-free shape as a tampering signal, and so would
  the `sig` report's D1 row — both are simplified to the marker
  split, and the retired year-suffix shape now fails the binding
  test by name). The output contract the user sees is the point of
  the task: `-V/--version` renders
  `Signature: Pure eBPF builtin — Official Build by rezky_nightky
  (oxyzenQ)` with no year suffix, the `sig` depth matrix renders
  `identity    rezky_nightky (oxyzenQ)` the same way, and the
  year-front `Copyright (c) 2025-2026` line is the only year the
  report carries. The pins follow the bytes:
  `test/info/signature_tests.rs` (the oracle literals, the framing
  offsets at the 63-byte manifest, the retired-shape tamper case),
  `test/cli/version_report_tests.rs` and `test/commands/sig_tests.rs`
  (negative pins: no `(oxyzenQ) 2026` anywhere on the rendered
  surfaces), the doc samples in `QA.md`, `docs/RULES.md`,
  `docs/VERIFY_RELEASE.md` and `docs/INNOVATIONS.md`, and the fp=
  provenance note (zelynic still carries the retired year form until
  its own remake lands, so the sibling `fp=` values differ by
  design). Verified on the real artifact: the release binary's
  `-V` renders the year-free line with `status=verified`, `sig`
  reports AUTHENTIC 5/5 with the fresh anchor and self-hash, and a
  strings(1) sweep over the artifact finds zero year-suffixed claim
  bytes.

## [v80.3.0] — night-frontier-Z4: the last timer dies — the parked player and the evented stop — 2026-11-18

### Added

- **night-frontier-Z4: the parked-player witness rides the E2E
  battery** — `scripts/supermassive/sm_idle.py`, its own no-mercy
  module: attach, `on`, a 20 s silent window, and the per-thread
  context-switch deltas from `/proc/<pid>/task/<tid>/status` — render
  +0, bridge +0, watcher ≤ 1 — plus the park's survival row and the
  evented `off` row, on every micro-VM kernel leg. The in-tree pin
  (`idle_park_emits_zero_wakeups`) and `idle_cpu_sanity` phase 1
  witness the same zero without root or a tap.

### Changed

- **night-frontier-Z4: the last timer dies — the player parks while
  silent** — the render loop's silent wait is a blocking select over
  the event channel and the new `ControlStop` stop lane with NO
  timeout (the 1 ms pacing arms only while voices render); the
  bridge's events-ring poll is a forever block (its one exit lane is
  a wind-down pipe the teardown writes); the watcher's poll lost its
  timeout and the 10 s heartbeat demoted to a 60 s backstop that arms
  only when the poll set is empty — a timer is the only remaining
  wake channel when both evented lanes are dead, and `off` must
  always land. Every stop decision is now a message — a flag cannot
  wake a parked thread — and the idle heartbeat log ladder retired
  with the timer it rode. Witnessed: ZERO voluntary context switches
  on the parked loop (the `/proc` witness; getrusage 0.004% of one
  core on the audit machine — the full progression 1.131% → 0.035% →
  0.004%, the last step zero events, not a smaller percent), and the
  render bytes are exactly the pre-Z4 bytes (the golden corpus's
  structural gate identical on both sides of the change — the
  documented libm/CPU dispatch boundary, not a render change). The
  full law lives in `docs/INNOVATIONS.md` entry 46; the README row,
  the FAQ, the eBPF-only ledger, and the LTS proof carry the synced
  figures.

### Removed

- **night-frontier-Z4: signal-hook left the dependency tree** — the
  graceful shutdown handlers are the house's own sigaction lanes (the
  same async-signal-safe shape the SIGUSR1 handler documents, plus
  the control wake byte the evented stop needs). 12 → 11 direct
  dependencies, 136 → 129 lockfile crates.

## [v80.2.2] — 2026-11-17

### Changed

- **night-zen-ci-1: the runner estate pinned against the Ubuntu 26
  flip** — GitHub's x64 `ubuntu-latest` label migrates to Ubuntu
  26.04 in a gradual rollout of October 19 through November 19, 2026
  (actions/runner-images #14748), so every floating lane could change
  its operating system mid-flight without an owner decision. The
  fourteen remaining `ubuntu-latest` jobs (audit, the ci check and
  eBPF build lanes, gate-keepers, kani, maintenance, supermassive,
  supermassive-e2e) now run `ubuntu-24.04` — the image the release,
  crates-io, fuzz, miri and arm lanes already pin — and the whole
  estate sits on one image: the flip changes nothing here, and a
  26.04 upgrade becomes a deliberate, benchmarked move instead of a
  silent drift.

### Fixed

- **night-ledger-3: the version's own section sits under the Released
  ledger** — the night-ledger-1 carry spliced the new version's
  section below `## [Unreleased]`, which still filed a shipped record
  in the unreleased zone — the owner reads top-down and a released
  section under the running notes reads as unreleased (the exact
  v80.0.6 trap, one step removed). The carry now lands the section
  directly under the `## [Released]` ledger and above the running
  section: everything released sits above `## [Unreleased]`, nothing
  released is ever read from below it. The ambiguous-ledger probe now
  guards both headings, and the battery pins the invariant (the
  carried section's line must precede the `## [Unreleased]` line).

- **night-ledger-1: the bump record lands in the released history** —
  `scripts/dev/version-to.sh` used to file a bare version line under
  `## [Released]` and leave the cycle's notes stuck under
  `## [Unreleased]` release after release (v80.0.3 through v80.2.1
  shipped with no section of their own — the owner read a shipped
  change from the unreleased section and had to re-file the record by
  hand). A bump now carries the running notes verbatim into the
  version's own section — `## [vX.Y.Z] — tagline — date`, newest
  first, under the `## [Released]` ledger — with the date from the
  system clock in UTC, an optional `--tagline` that rides the release
  commit subject, and fail-closed probes: an ambiguous ledger
  (duplicate `## [Unreleased]` headings) or a foreign `[Released]`
  shape writes nothing. Verified by a ten-fixture harness run
  against the functions as shipped (real-shape carry, byte-verbatim
  body, idempotence, fresh ledger, every refusal path).

### Documentation

- **night-ledger-2: the released history carries its notes** — the
  ledger backfill: the twenty-two release notes that had piled up
  under this running section (v80.0.3 through v80.2.1 shipped with
  no section of their own) moved verbatim into the released sections
  above the running section, each attributed from git history (the
  introducing commit of every bullet mapped to the release that
  shipped its work; the night-frontier series rides v80.1.0, the
  hardening and depth series ride v80.2.0-night.1, the zen-lts series
  rides v80.2.1). The running section holds only the current cycle
  again, and the next bump's carry (night-ledger-1) files each cycle
  where it belongs from now on.

## [v80.2.1] — growth naturally — 2026-11-18

### Added

- **night-zen-lts-6: the owner-machine CLI UX battery** —
  `scripts/audit/cli-e2e.sh` turns the review-loop test plan into one
  runnable script: eight batches — discovery, the write surface,
  volume boundaries, typo rescue, the env lane, telemetry + the
  foreground player, privilege refusals, lifecycle idempotency —
  with the four fixes the draft plan needed: the detach lane runs
  LAST (detaching before the telemetry batch would starve it of
  keystroke events), the 10000% force write is restored before any
  later batch can spawn a player (the spawn writes VOLUME_PCT_SLOT,
  lifecycle.rs:126), the foreground `_play` probe runs under
  `timeout 5` (a live takeover would hold the terminal forever), and
  every expectation is written from the code it tests — the registry
  is exact-case so `--switch TOPRE` is an error with a tip, not a
  silent success, and the env gain is visible in `status` (182% at
  the 10.0 ceiling). The captured state (preset, volume, running)
  is restored at the end; batches run singly
  (`./scripts/audit/cli-e2e.sh b3`) or all. Smoke-proven in the
  map-less sandbox: b1 and b4 green, `sig` 4/4 depths, the rescue
  tips exact.

### Changed

- **night-zen-lts-5: the review loop's micro-gaps, closed** — the
  install script now names the build skew it used to leave silent:
  after [4/4], a player that is already running keeps the previous
  build's engine in memory (the pins and the maps are shared, so live
  retunes still land — only the code waits), and the script prints
  the one honest remediation, `off && on` (a bare `on` answers
  "already on" for a live registration; the orphan-sweep takeover
  fires for dead pids only). The help's env lane now maps the two
  scales into each other — "gain 5.5 = percent 100 (the compiled
  default), the 10.0 cap ≈ percent 182; no force escape lives on the
  env lane" (the law in preset.rs: DEFAULT_MASTER_VOLUME 5.5,
  MAX_VOLUME_GAIN 10.0, volume_percent_from_gain) — and
  ZYLAXION_PRESET stops saying "persistent" for what is an override
  order (the env beats the stored slot, the CLI flag beats both).
  The CLI battery at HEAD: the force ceiling refuses 10001 (rc 2),
  the 200% cap refuses 201 without --force-this (rc 2), the
  synopsis's <0-200> holds (0 passes the gate, 201 refuses), sig
  recomputes D0-D2, list-presets marks the active row, the
  no-subcommand quick status degrades honestly, and the residue
  sweep is clean.

- **night-zen-lts-4: the tagline says what the code proves** —
  "computed in the kernel" is retired estate-wide (the README hero
  and paragraph, the Cargo.toml description that both `-V` and
  crates.io inherit, the CLI banner and its pinning test): the
  kernel does not compute the sound — `ebpf/src/main.rs`'s `tap()`
  filters, gates, maps and publishes (~1-2 µs per keystroke,
  PROOF 7), and the zero-sample procedural engine in `src/engine` +
  `src/audio` does the synthesis. The sharpened claim — "decided in
  the kernel, synthesized in pure math" — points each clause at its
  checkable half: `tap()` for the deciding, the engine for the math.
  "The tap voices every keystroke" became "the tap hears every
  keystroke" — the engine voices what the kernel already heard, the
  phrasing the architecture section always carried. The README lines
  that were already true (the synthesis split, the branch table) are
  untouched.

### Fixed

- **night-zen-lts-3: the volume force-note closes its parens** —
  `--force-this` past the 200% cap printed the cap note with a stray
  close paren and the percent stranded outside the inner paren
  ("(force ceiling 10000)%))" — three closes on two opens, the value
  line's own parens unbalanced on the user's screen). The note now
  ends "(force ceiling 10000%)" so the composed confirmation reads
  "...(force ceiling 10000%))" — balanced. The fix rides a
  paren-balance audit over every string literal the CLI prints
  (a tokenizer separating strings from char literals, lifetimes and
  nestable comments): exactly one slip estate-wide, this one; the
  clap-classifier prefix "(possible values" the same sweep flagged
  is a prefix match by design, not a print.

## [v80.2.0] — growth naturally — 2026-11-17

### Changed

- **night-consistent-1: one schedule day across the estate** — the
  four weekly lanes still carrying Monday crons (audit.yml, fuzz.yml,
  kani.yml, maintenance.yml) move to Sunday 03:00 UTC = 10:00 WIB,
  the day miri.yml already keeps: every scheduled lane in the estate
  now fires once a week on the same day at the same hour — the
  owner's Sunday-morning window — and the lane-header comments read
  true (fuzz.yml's stale "Monday 07:30 WIB (00:30 UTC)" prose and
  miri.yml's stale "(00:00 UTC / 07:00 WIB)" parenthetical are
  corrected to the real clock).

- **The estate clock (night-consistent-1)** — all four scheduled
  workflows ride 10:00 WIB: audit.yml and maintenance.yml move to
  Monday 03:00 UTC (from 07:00), fuzz.yml to Monday 03:00 UTC (from
  00:30), miri.yml to Sunday 03:00 UTC (from 00:00). The days stay;
  the clock becomes one spelling.

## [v80.2.0-night.1] — depth test — 2026-11-17

### Added

- **night-hardening-2, gap 3: the decision laws pinned exhaustively**
  — a std-only verification battery (no new dependency) over the
  full input domains the example pins only sampled: the attach-error
  classifiers swept across every errno (-2..=133) on all three
  syscall lanes plus the marker wire format's whole code space; the
  privilege verdict matrix over its entire fact space (including all
  eight detach cells); the orphan ladder total over the whole stage
  domain (1024 cells); the volume gate enumerated over its whole
  percent domain in both override states; the preset resolver's whole
  presence space (36 cells); the percent lane's gain law monotone
  over 0..=10000 in one sweep; and the live control-plane lanes
  (volume cell, ArcSwap model) hammered under concurrent render with
  the render net's finite-and-clamped invariant pinned per sample.

- **The proven datapath, landed (night-depth-hardening-2)** — the
  Kani bounded-model-checking lane (`Dragon Guard - Kani`, the
  estate's 10:00 WIB clock) proves three pure laws over their WHOLE
  reachable input spaces: the volume clamp cell (every f32 — finite
  inputs clamp inside [-100, 100] with a lossless bit round-trip,
  non-finite falls back to the compiled default), the gain law (the
  untrusted control-map percent across the whole u32 domain —
  finite, non-negative, monotone), and the noise mapping (every u32
  bit pattern stays inside [-1, 1]). The harnesses compile under
  cfg(kani) alone, declared in Cargo.toml so the rustcfg check stays
  silent. Loom is honestly refused: the SPSC ring is the third-party
  ringbuf crate and the one first-party lock-free surface is the
  single-atomic volume cell the lane already proves.

- **The unsafe audit's score law (night-depth-hardening-3)** —
  `clippy::undocumented_unsafe_blocks` rides the three crate roots
  at deny, and all 64 unsafe blocks across the estate carry honest
  per-site `// SAFETY:` comments (the syscall attr laws, the fd
  ownership edges, the FP control-register asm, the ringbuf record
  casts, the pipe and sigaction wires, the test tree's env and
  self-wake blocks). Comments only, zero logic moved.

- **The PROOF 1 soak's runtime determinism evidence committed**
  (`scripts/audit/soak-evidence.txt`): two independent full runs of
  the one-million-keystroke soak, the final-1000-sample FNV-1a hash
  byte-identical (`b1a485622e6e5eca` both runs), RSS growth 0 KiB
  (target < 1024), all 16 pool slots returned.

### Changed

- **night-hardening-2, gap 2: the control plane is evented** — the
  verbs raise a zero-payload SIGUSR1 after the map write (gated on
  the RUNNING state and the zombie-aware liveness probe; the player
  installs its handler before registering its pid), the watcher wakes
  in poll(2) on a pipe byte instead of sleeping through the
  heartbeat, and `off` / `preset --switch` / `volume` now apply in
  microseconds instead of up to 100 ms. The pinned map remains the
  only authority; the 100 ms re-read stays as the liveness heartbeat
  and the 10 s read-failure budget is untouched. A failed wake lane
  degrades to the heartbeat alone.

- **night-hardening-2, gap 4: the stale volume-setter lane retired** —
  the orchestrator pair (`Orchestrator::set_master_volume` /
  `Orchestrator::master_volume`) and the pool's convenience pair
  (`VoicePool::set_master_volume` / `VoicePool::master_volume`) sat
  unwired: the volume hot-reload lane shipped through the watcher's
  direct `volume_factor` cell store (always via the `volume_bits`
  clamp law), because the render loop owns the pool mutably and pool
  methods are unreachable there. Four dead entry points into one
  atomic cell deleted; the cell remains the single volume law.

- **The e2e battery's notice-drive drain rides the uapi ringbuf
  header law** — struct bpf_ringbuf_hdr is len u32 + pg_off u32, and
  the drain read it as one u64, so every record length carried its
  pg_off high word (slice end 12884902008 on an 8192-byte mapping;
  the Z2 CI guest named the panic). The length now rides the low
  word only, and a record whose body would cross the mapped window
  is skipped. The echo search also rides the two-consumer fact (the
  player's watcher and the drain race one ring): the echo is
  searched across every record the drain holds, and a miss names
  every record shape it saw. The guest leg turned fully green: the
  wake rows 12-27 us, the retune applied through the evented lane,
  the authority row held, the notice-drive echo passed.

- **The PROOF 7 relative-law gate rides a 3% jitter band** — one
  floor leg measured unmapped 0.7% above press (timer noise at
  microsecond scale on a shared runner) against a law whose every
  observed round sat at 93-97%; a true break still fails loudly.

### Documentation

- **night-hardening-2, gap 1: the reserved sound-class lane recorded
  honestly** — the ring record's four-byte `slot` rides the same
  keymap lookup that gates unmapped keys (zero added per-event cost);
  the userspace mirror's field record and the innovations ledger now
  state that the lane is deliberately unwired, that wiring it is an
  owner decision (per-class parameters would re-baseline every preset
  row through the audit harness), and that the record shape stays
  stable until that decision.

- **The innovations ledger carries entry 44** (the proven datapath —
  bounded model checking over the pure laws, with the Loom
  refusal's facts) **and entry 45** (the unsafe audit's score law),
  and the verify section names the Kani lane and the clippy gate.

## [v80.1.0] — frontier — 2026-11-12

### Added

- **night-frontier-Z3, C1: the mode-state fold, measured and
  refused** — the freeze bar's referee ran before any engine change:
  the harness grew the saturation-boundary instrument
  (`--fold-proof`, `scripts/audit/harness/src/foldproof.rs`) — a
  fixed 20-press burst through the REAL pool at 10 ms spacing (a
  100 Hz repeat, already faster than any keyboard, autorepeat, or
  macro) reporting the boundary voice's own remaining tail energy
  against its own onset. The measurement refused the proposal: the
  oldest voice at the boundary carries −403.5 dB (technical) and
  −719.3 dB (glass_tactile) of its onset energy; the forced-ceiling
  shape (every stage's resonance at the legal maximum, the slowest
  ring the parameter space allows) carries −108.7 dB — some 48 dB
  under the −60 dB measurand floor; the one regime where a cut
  carries audible energy (2 ms spacing at ceiling resonance, −18.6
  dB) is a 500 Hz repeat no keyboard produces. The fold never lands:
  the steal stays, the engine stays frozen, and the committed run
  (`scripts/audit/fold-proof-steal.txt`) keeps the refusal
  checkable with one command. The ledger carries the refusal as
  entry 43.

- **night-frontier-Z2, B1: the evented control plane — the notice
  relay and the pinned ring** — the last polling hole closed on the
  5.15 floor: every CLI verb, after writing the control map, writes
  kind and value into the map's two request slots and drives one
  `BPF_PROG_TEST_RUN` on the pinned UNATTACHED relay (a
  socket-filter program aya loads natively); the kernel sanity-gates
  the kind, stamps `bpf_ktime_get_ns`, and publishes the 16-byte
  record into the newly pinned `notices` ringbuf (the slot transport
  — the packet-reading shape was refused by the floor-leg verifier,
  its reason beyond the captured log tail). The player's
  watcher polls the notice ring AND the wake pipe in one `poll(2)`
  (the SIGUSR1 wire stays as the fallback), re-reads the control map
  as the only authority, and says "authority held" when a wake
  carried no change. The 100 ms control poll demoted to a 10 s
  liveness heartbeat (the night-dragon-lts 10 s read-failure patience
  re-derived from a count to a clock); the bridge keeps its 100 ms
  cap; the tap body and the engine stay frozen; the record schema is
  structurally zero-leakage (timestamp, kind, value, seq — no keycode
  field). A queue/stack notice map was refused (5.15 has no
  `map_poll` for them — EPOLLERR, a busy loop) and the relay is a
  socket filter (the 5.15 floor answers its TEST_RUN; a SYSCALL
  program needs the sleepable flag and no aya section maps to it) —
  both refusals recorded. Proven in the e2e guest as PROOF 8 (the
  real verb's kernel-timestamped wake row, the same-value authority
  row, and the harness `--notice-drive` kernel lane: relay runs, ring
  wakes, mmap drain echoes the frame). Files of truth:
  `src/ebpf/notice.rs`, `ebpf/src/main.rs`, `src/ebpf/pin.rs`,
  `src/ebpf/loader/chain.rs`, `src/ebpf/bpf_syscall.rs`,
  `src/commands/sound/mod.rs`, `src/session/wake.rs`,
  `src/commands/player.rs`,
  `scripts/audit/harness/src/noticedrive.rs`, and the PROOF 8 block
  in `scripts/ci/supermassive-init.sh`.

- **night-frontier-Z1, A1: PROOF 7 — the tap's in-kernel cost measured
  by the kernel itself** — a harness-native `BPF_PROG_TEST_RUN` lane
  (`scripts/audit/harness/src/progrun.rs`, wired into the e2e
  micro-VM guest battery) drives the production tap object (the
  blake3-pinned prebuilt bytes) through the loader's own aya-obj
  parser — raw `bpf()` map-create/update/lookup, map-fd relocation,
  unattached program load — with synthetic input_event args in a
  real x86_64 pt_regs as `BPF_PROG_TYPE_SYSCALL` — the one type whose
  test-run the kernel supports since the 5.15 floor (the round-6 run
  recorded that a KPROBE program answers ENOTSUPP on every mainline
  kernel) — and gates the relative law (gate-off, unmapped, autorepeat
  all below the full press path). Absolute ns/call numbers are
  recorded with the repeat count in the row; a witness proves the
  measured path is the real render path; the floor kernels measure,
  nothing is skipped. (The first CI
  attempt named the wall: bpftool/libbpf v1.0 refuses the object's
  legacy map definitions outright — the lane speaks the loader's
  parser instead.)

- **night-frontier-Z1, A3: the golden render corpus gate** — the
  committed render corpus re-rendered and compared row by row with a
  machine-readable verdict naming every delta
  (`scripts/audit/zactrix-golden.sh`); strict byte identity on the
  fleet-homogeneous lanes (the arm64 native lane, the owner's A/B
  machine), the structural gate plus named-delta recording on the
  heterogeneous x86 claims lane (the init-time transcendental
  boundary is real and stays visible, named, every run); the engine
  freeze becomes a byte gate ("the sound IS the bytes").

- **night-frontier-Z1, A2 remainder: the SPSC ring's interleaving
  pins** — the ring's laws (FIFO integrity under any interleaving,
  produced == accepted + refused, every accepted frame delivered, the
  drop contract at the full boundary, the vacancy-after-drain
  contract) pinned with real threads and boundary cells, std-only.

## [v80.0.3] — signature — 2026-11-02

### License

- **Three-tier expansion + OEM repricing.** Professional ($999/year)
  fills the 22x gap from Individual ($99) to Business ($2,199) —
  teams up to 5 seats, priority support. Enterprise Internal
  ($19,999/year) is split out of the conflated "Company" tier as
  internal-only (no redistribution). OEM / Redistribution is the
  renamed "Company" tier, repriced from $29,999 to $79,999/year
  to reflect the tool's unique position (only eBPF input→audio in
  the Linux ecosystem), with a perpetual path ($129,999 one-time +
  20%/year). Existing Company-tier buyers at $29,999 are
  grandfathered. Individual $99 and Business $2,199 byte-identical.

## [v80.0.2] — be honest — 2026-10-31

### Changed

- **Company tier repriced** from $9,199 to $29,999/year. The Company
  tier licenses the embeddable DSP architecture (five patterns), not
  the keyboard sound binary. Existing Company-tier customers at
  $9,199 keep their purchased price for their purchased term. See
  COMMERCIAL_LICENSE.md.
- **`-V` format aligned with the zelynic family** — Build /
  Build-time / Signature / Copyright / License / Source, in that
  order, one line each. The build label self-reports its lane
  (`local-pro-*` for alias builds, `pro-*` for release downloads).
- **Musl lanes removed** — glibc-only from v80.0.2 onward. A musl
  cross-build from a glibc host welds the host's libasound onto a
  musl CRT: it links but cannot run. Removed honestly rather than
  left as a trap. See README.md.
- **Logo updated** — the project logo was refreshed (asset only, no
  behavioral change).

### Fixed

- Miri CI instability from `isatty` answer drift across nightly
  dates (pinned gate law + byte-exact color assertions).
- Palette consistency: clap's `RgbColor` and the SGR escape output
  now share four crate-visible constants with a sync pin, so the
  brand palette cannot drift between the two representations.

### Documentation

- FAQ added — the deployment question bank (desktop, server, and
  ultra-scale) with its documentation disclaimer — and extended with
  the three objections raised in the wild: "why eBPF for keyboard
  sound", "isn't this just a keyboard sound", "how was this built
  with AI".
- Pricing rationale (Company tier = architecture, not binary) is now
  a first-class section in COMMERCIAL_LICENSE.md.

## [Carried record — shipped before v80.0.2]

### Frozen

- **night-private-research-2xblade-4** — the freeze. Declared
  2026-10-14 (UTC, read from the system clock at declaration time —
  not hardcoded): the Zactrix Engine is LTS-frozen as of the
  certified commit c028ae6f907055807125c9a20c156cb16a3a2038, the
  head of night-private-research-2xblade-3.6X, the pass that closed
  the security audit. From this commit forward, a change to the
  engine requires one of three admission paths, verbatim:
  (a) a security fix — a CVE in a dependency, or a vulnerability
  reported through SECURITY.md, that reaches the engine;
  (b) a compatibility fix — a kernel, glibc, cpal, PipeWire, or
  sample-rate change that the engine must adapt to in order to keep
  running; (c) a measurable improvement proven by the same audit
  harness that certified the engine (scripts/audit/zactrix-*.sh), on
  a published before/after matrix, with no tier regression in any
  preset. A change that cannot name which of the three it belongs to
  does not land. Cosmetic changes do not land. Tuning by taste does
  not land. The Zactrix Engine is frozen as of
  c028ae6f907055807125c9a20c156cb16a3a2038. It was built, sharpened,
  measured, and audited across seven passes; every proof and every
  audit finding is recorded in docs/ZACTRIX_LTS.md and
  docs/ZACTRIX_SECURITY.md. From this commit forward, changes
  require a why that passes the maintenance bar: a security fix, a
  compatibility fix, or a measured improvement proven by the same
  audit harness. The engine is whole.

### Security

- **night-private-research-2xblade-3.6X** — the security hardening
  pass, the follow-up the 3.6 record pre-named. The security audit
  examined six dimensions and found 0 finding(s) and 1 INCONCLUSIVE
  dimension(s): privilege boundaries. The inconclusive dimensions
  could not be measured in the sandbox and are named with what would
  be needed to conclude. The remaining dimensions pass.
  Evidence in docs/ZACTRIX_SECURITY.md. The two LOW residuals the
  3.6 record pre-named are fixed in this pass; both live-verified in
  the sandbox, both inside the audit-pass fix budget (77 LOC across
  the 2 authorized files; the proof harness is a third file because
  the layout law requires tests in the test/ tree, never inline):
    - The coredump carrier (Dimension 1's residual) — the player now
      forces `RLIMIT_CORE = 0` (soft and hard) at start, before any
      scancode-capable buffer exists, so a file-backed core dump of
      the player is no longer producible by the player itself; the
      hard-limit drop also bars quiet re-raising without
      CAP_SYS_RESOURCE. Best-effort by contract; piped `core_pattern`
      stays the operator's policy, named in the record. Two new test
      pins hold the 0/0 fact and the idempotence
      (test/commands/player_tests.rs).
    - The unsigned bpf-linker download (Dimension 5's LOW) —
      bootstrap-ebpf.sh now pins the measured sha256 of both musl
      release assets beside the version constant and dies at the
      checksum gate (both hashes printed) before extraction or
      execution. Verified live on both paths: a tampered pin is
      refused with nothing installed or executed; the honest archive
      passes and installs. The pin's root of trust is the repo's own
      commit process — the same epistemic class as Cargo.lock.
  - Verdicts this pass: keystroke confidentiality LOW, narrowed (the
    coredump carrier closed; same-uid memory reads and operator-piped
    dump policy are the named remainder); BPF program safety NONE (no
    byte of ebpf/ moved; the loaded-hash confirmation stays the named
    inconclusive measurement inside the passing dimension);
    privilege boundaries INCONCLUSIVE (carried, measurement named);
    network surface NONE; supply chain NONE (the 3.6 LOW closed;
    cargo-audit 0.22.2 ran this pass with --deny warnings: exit 0 on
    all three lockfiles — 150 + 31 + 119 packages, 1314 advisories;
    the ebpf-prebuilt manifest enforcement stays the freeze pass's);
    update path and version honesty NONE (the -V build stamp
    re-measured matching git rev-parse at the same tree).
  - Full battery green at this tree: fmt, clippy -D warnings, 340
    tests, rustdoc -D warnings, cargo audit x3, build.sh --check-all,
    gate-keepers all sections. No DSP math, no preset registry, no
    CLI surface, no attach chain touched; the version stays
    owner-decided.

- **night-private-research-2xblade-3.6** — the security audit. The
  security audit examined six dimensions and found 2 finding(s) and
  1 INCONCLUSIVE dimension(s): privilege boundaries. The inconclusive
  dimensions could not be measured in the sandbox and are named with
  what would be needed to conclude. The remaining dimensions pass.
  Evidence in docs/ZACTRIX_SECURITY.md.
  - Verdicts: keystroke confidentiality LOW (no counterexample to the
    zero-leakage claim; the named residency class is recent scancodes
    recoverable from process-memory artifacts — ring pages, the event
    channel, active voices — and the kernel-resident aggregate
    counters; the coredump `RLIMIT_CORE` hardening is pre-named as a
    residual for a hardening pass, not fixed here); BPF program
    safety NONE (every map access bounds-checked, the ring record
    fully initialized before submit, no loops, the `dev` pointer
    never dereferenced; the loaded-hash confirmation is the one
    inconclusive measurement inside the passing dimension);
    privilege boundaries INCONCLUSIVE (the pinned-file permission
    modes after attach need a real bpffs host: `stat
    /sys/fs/bpf/zylaxion/*` plus a second-user dump probe — the
    source-level analysis attaches: root-only attach, the sudo-user
    chown hand-off, and the kernel's own cross-uid `kill()` EPERM
    boundary); network surface NONE (zero socket call sites, the
    only outbound is the constant-URL curl in `--check-update`,
    root-refused before any I/O, the response parsed for one field
    and never executed); supply chain LOW (bootstrap-ebpf.sh
    authenticates the HTTPS channel but not the bpf-linker artifact —
    no pinned checksum, no signature; named residual, the fix edits
    the dependency policy this pass may not touch); update path and
    version honesty NONE (`-V` rides the build.rs-computed git hash,
    the release pipeline emits exactly the three checksums plus the
    GPG lane docs/VERIFY_RELEASE.md documents).
  - Verified against the committed tree: the ebpf-prebuilt object
    hash matches its manifest byte for byte, the lockfile carries no
    time crate, no serde, no toml (the lock's `tokio` entry is the
    wasm32-gated cpal transitive and never compiles for the Linux
    production target), and the production-path scancode grep names
    only the disclosed aggregate telemetry render.
  - Three stale claims corrected, text only, no code behavior:
    SECURITY.md's supported-versions row now matches the manifest
    version family (80.x, was 11.x), README no longer describes a
    nonexistent `--dump-scancodes` examples lane (the examples
    synthesize fixed scancodes for audio sanity runs), and the
    daemon-era drop-order comments in `src/session/signals.rs` and
    `src/main.rs` now describe the actual teardown set. No DSP math,
    no preset registry, no CLI surface, no attach chain, no player
    lifecycle change; the version stays owner-decided.

- **night-total-lts-1 (the skill audit: the map-pid kill path,
  closed)** — the depth audit's security finding, fixed end to end.
  The detach-side player reaper (night-improve-27) read the pid from
  the control map — a map the pin-owning user can write — and drove
  the SIGTERM/SIGKILL escalation at it with no identity check, while
  the attach-side orphan sweep validated its pids with the exact
  cmdline matcher: a planted `PLAYER_PID` slot turned `sudo zylaxion
  detach` into a root-mediated SIGKILL aimed by map data at an
  arbitrary process the moment an admin ran the documented command.
  The fix is one identity gate: `orphan::pid_is_our_player` (pure,
  reusing `cmdline_matches_player`) is called in
  `reap_player_from_map` after the enabled-gate clear and before the
  ladder — the candidate's `/proc/<pid>/cmdline` must decode to
  exactly this binary plus the hidden `_play` verb, and an unreadable
  cmdline or a failed `current_exe` refuses by construction. A
  refused candidate loses only the signals: the cleared gate stays
  the real player's stop signal, and the detach proceeds to the
  unpins. Pinned by `the_map_pid_gate_admits_only_the_player_shape`
  (eleven assertions: the honest shape, foreign cmdlines, a
  different-install player, wrong verb, extra args, empty cmdline,
  and all three unverifiable shapes); the live stub-reap leg proves
  the honest path unregressed. The same audit reconciled the freeze
  bookkeeping: `docs/ZACTRIX_LTS.md`'s closing record now carries the
  `c028ae6f` re-stamp (night-private-research-2xblade-4) the engine
  module doc and the CHANGELOG already pinned, with the drift audit
  that verified it — `git diff` across `3dedb8ab → c028ae6f → HEAD`
  shows the DSP trees byte-identical at every step, so the six
  proofs' measurand never moved. `docs/ZACTRIX_SECURITY.md`
  Dimension 3 carries the addendum naming the gap and its closure.

### Changed

- **The Company tier moves to $29,999/year (owner pricing call)** —
  the ladder-climbs-with-the-work law in action: Personal stays free,
  Individual holds at $99/year, Business holds at $2,199/year, and
  only the Company tier moves, from $9,199/year to $29,999/year
  (the canonical table in COMMERCIAL_LICENSE.md; the README carries
  the tell-once pointer and duplicates no number). Grandfathering is
  the standing rule, written before the first buyer: existing
  Company-tier customers at $9,199 keep their purchased price for
  their purchased term; new Company licenses follow the current
  table. The tier licenses the embeddable DSP architecture — the
  eBPF input tap, the daemonless control plane, the LTS-frozen
  Zactrix Engine with its six proofs, the zero-sample DSP
  discipline, the micro-randomization law — the architectural
  surface, not the proof-of-concept application. Docs only: no code
  path changes.

- **night-dragon-maintenance-6 (the sibling's two CI laws land)** —
  the leak and the lock, both taken from the mature estate's shape
  (zejtron). (1) Credential-leak closure: actions/checkout persists
  the runner token in the local git config by default, so every
  step after the checkout — and every third-party action — could
  read the repository token back out of `.git/config`. Fourteen
  checkouts across eight workflows (audit, ci, crates-io,
  gate-keepers, miri, release, supermassive) now run with
  `persist-credentials: false`; the one maintenance checkout that
  feeds the weekly `git push` keeps its credentials by design, the
  same push-lane exception the sibling estate runs. Token lifetime
  is now step-scoped estate-wide. (2) Immutable-release survival:
  GitHub's immutable-release feature locks assets the moment a
  release becomes published, and the publish action publishes on
  creation — on an immutable repo the tail of a multi-asset upload
  gets rejected mid-flight (the sibling's v80.0.1 incident: 7 of 10
  assets landed, 3 rejected). The release lane now creates the
  release as a DRAFT, uploads every asset against the still-mutable
  draft, and a follow-up step un-drafts it atomically — with the
  prerelease and latest flags set explicitly at un-draft time
  (pre-releases are pinned off the latest pointer) and a
  post-condition `gh release view` tripwire that turns a
  still-draft state into a red pipeline instead of a silent
  half-publish. A red pipeline now leaves a draft behind, never a
  broken published release.

### Added

- **night-dinner-13** — the host-truth audit lands:
  `scripts/audit/zactrix-host.sh` instruments the measurement the
  security ledger named but could not run (Dimension 3's pinned-file
  permission matrix on a real bpffs host, plus Dimension 2's
  loaded-program identity facts), and adds the operational rows a
  sandbox structurally cannot produce: the boot posture, kernel-log
  verifier hygiene, claim B live while the player runs, the
  real-input telemetry delta, the player on the real audio backend,
  and (with `--full`) the detach/re-attach lifecycle with session
  state restored. Read-only by default; every INCONCLUSIVE row names
  its unlock command.

- **night-dinner-5** — the Supermassive battery now replays the
  night-dinner-3 first-run frictions on the micro-VM floor
  (`scripts/supermassive/sm_journey.py`, root lane, between the tap
  lifecycle and the real-usage chain): the guest's bpffs front door
  is driven to mode 0700 — the Debian 13 posture from the live
  transcript — and the battery pins all three night-dinner-3 fixes
  against the regression that commissioned them: the doctor must FAIL
  the bpffs reach station instead of the old blanket all-clear, `on`
  must name the walk-block and its one-command fix instead of the
  false "the tap is not attached", and root's attach must relax the
  door by exactly one bit and say so before the real user's player
  lives and stops behind it (snd-dummy stays the code-chosen sound
  output for a machine with no audio hardware). The unprivileged-bpf
  verdict honesty is pinned in all three worlds — value 0 (allowed
  arm), value 2 with the boot parameter planted (the boot-lock arm),
  and value 2 without it (the runtime-default arm with the sysctl
  remedy, the claim the transcript refuted). The journey attempts the
  transcript's own posture flip (a root write to the runtime default);
  when the kernel takes it, the real-usage chain after it runs at
  full depth (uinput, telemetry, the PCM witness), and when the
  kernel refuses, both batteries ride the classified-refusal branches
  the product ships for that world. All three release-shape CI lanes
  now also assert `regenerate-ebpf-prebuilt.sh --check` after their
  builds — the night-dinner-4 auto-refresh is itself under test, and
  the beta.1 incident shape (a build shipped with the prebuilt lane
  behind its `ebpf/` tree) is asserted against in CI. The first live
  chain the posture flip unlocked also surfaced and closed a
  guest-assembly gap: `zed` had no path to the PCM devices (the
  driver's own `root:audio 0660` node mode, no logind ACLs in an
  initramfs guest), so the player's first ALSA open died EACCES at
  startup — the engine now grants the real user the audio group (the
  desktop posture, minus the input group, whose absence stays the
  law), the guest carries a hostname (killing the resolve noise sudo
  printed into every captured row), and the journey's failure rows
  carry the player's own stderr instead of a 140-character truncation.
  The 5d round carried the cure one layer deeper — the sound node
  posture itself (udev never runs in the guest, so the desktop's
  `root:audio 0660` /dev/snd shape was never applied and every
  user-side ALSA open answered `cannot find card '0'`; the init now
  applies it by hand) — and the player then lived for the first time
  on the micro-VM floor, which exposed the last harness bug: the
  uinput injector's legacy `uinput_user_dev` setup packed 1120 bytes
  where the kernel reads exactly 1116 (a missing u16 in the format
  string, plus native-alignment padding), so the first live injection
  ever attempted died EINVAL before a single keystroke; the format is
  fixed, the size is asserted, and every setup step labels its errors.

- **night-dinner-4** — the prebuilt eBPF lane regenerates itself.
  The manual rule ("regenerate `ebpf-prebuilt/` after any change
  under `ebpf/`") is now enforced by the build instead of by memory:
  after every successful source-built staging, `build.rs` runs the
  generator script's new read-only `--check` verdict
  (`scripts/dev/regenerate-ebpf-prebuilt.sh` — same tree-sha recipe
  as the parity gate, so detection and enforcement cannot disagree)
  and, when the manifest pins lag the `ebpf/` tree (or the staged
  copy no longer matches its own pins), the script regenerates the
  lane with no human in the loop — a `cargo:warning` names what refreshed so the refreshed
  `manifest.toml` and `zylaxion-tap` are committed together with the
  change that staled them. The v80.0.0-beta.1 incident shape (an
  `ebpf/` commit riding a stale manifest pin) can no longer be
  produced by a build-then-commit flow; the parity gate stays as the
  second line of defense (dormant builds and refresh-less checkouts),
  and the script stays the one writer of the lane. The refresh is
  best-effort by law: a checkout where it cannot run degrades to a
  warning naming the manual command, never a failed build.

- **night-private-research-2xblade-3.5** — the resource footprint:
  the sixth proof, the one pass the LTS certification was missing.
  The instrument (`scripts/audit/zactrix-footprint.sh`, harness
  modes `--footprint-state-b/-c/-cold`) reproduces the player's
  exact process topology — the production `Orchestrator::run` loop,
  the 16384-frame stereo ring, the `VoicePool` at the default
  posture, a wall-clock event source on the bridge's 100 ms cadence,
  the control watcher, and a device-clock thread — and samples its
  own `/proc` footprint at the anchors, cross-checked by the
  wrapper's external reads of the same files (the two instruments
  agreed tick-for-tick at every shared anchor). The instrument's own
  artifact is part of the record: the first run drove every state
  through cpal against the ALSA null PCM and its idle state burned a
  full core — per-thread `/proc` attribution named `cpal_alsa_out`
  (the null device is POLLOUT-always-ready, so the callback thread
  spins writing silence), not the player, whose orchestrator loop
  cost 8 ticks per 10 s; the 2xblade-2 lesson held again, and states
  B/C moved to `PacedNullSink` — the same ring and back-pressure
  with the device thread replaced by a wall-clock drain at the
  desktop's 1024-frame quantum — before any engine claim was made.
  Measured (Xeon sandbox, 2 vCPU, CLK_TCK 100; the locked CPU
  formula Δ(utime+stime) ÷ wall x ncores, the per-single-core
  figure printed beside it): STATE A — 60/60 samples with zero
  `zylaxion` processes (idle CPU 0% because no process exists); the
  kernel-tap memory half is INCONCLUSIVE, named — no root, no
  `CAP_BPF`, `/sys/fs/bpf` unwritable, `bpftool` absent; the
  compiled map definitions (about 76 KiB of map data) are recorded
  as definition, not measurement. STATE B (5 keys/s, 60 s) — RSS
  3712 KiB flat at t = 5/30/60 (growth 0 KiB in-window; the +96 KiB
  the final external sample caught is the teardown boundary), CPU
  1.075% (2.15% of one core), 299 presses + 299 releases at
  48000 Hz. STATE C (zero keystrokes, 60 s) — RSS 1580 KiB at both
  anchors (zero in-window growth), CPU 0.642% (1.28% of one core;
  the input bridge, the watcher, and the device clock all measured
  0 ticks — the remainder is the orchestrator's 1 ms
  `recv_timeout` cadence, ~10 us per wakeup on this Xeon). The
  README's "the player's epoll loop costs nothing between
  keystrokes" names the bridge lane and is confirmed as scoped; no
  claim was weakened and none needed correcting. COLD-START —
  device open 0.438 ms, first output sample pushed 0.439 ms, first
  rendered sample pushed 0.475 ms (the real null-PCM open path; the
  null device's fast open is named). No engine file changed, no
  preset changed, no CLI surface changed; the audit harness gained
  the three crates the main package already pins (`cpal` 0.15.3,
  `ringbuf` 0.5.3, `crossbeam-channel` 0.5.17) so the driver could
  run the real production audio stack. The required sentence,
  adapted to the one honest delta (the tap-memory clause states the
  INCONCLUSIVE fact instead of a number, because no number was
  measured):

  > The sixth proof — resource footprint — PASSed on every
  > measurable dimension: idle CPU 0% (60/60 process-absence
  > samples), player RSS bounded and flat in both the active and
  > inter-keystroke states, player CPU bounded in both states,
  > cold-start latency bounded. The kernel-tap memory dimension is
  > INCONCLUSIVE in this sandbox — the tap cannot be attached
  > without privileges — and is recorded as definition, not
  > measurement. docs/ZACTRIX_LTS.md now carries six verdicts; the
  > LTS certification stands.

- **night-private-research-2xblade-3** — the LTS certification: the
  pass that tests the sword, not forges it. The reading (the audit
  end to end, the render path from the cpal callback to the
  per-sample SVF stages, the volume law, the pool) found the
  architecture the proofs measure: the DSP render is NOT inside the
  cpal callback — the callback is a lock-free ring-buffer drain
  (`try_pop`, `is_finite`, clamp, one relaxed atomic load), and the
  render runs on the producer side, where `VoicePool::process_sample`
  iterates a fixed 16-voice array, loads the master volume from one
  relaxed atomic f32-bits cell, and hard-clamps the mix to +/-1.0 —
  that clamp IS the master limiter, and the NaN/Inf-to-silence branch
  IS the safety net every raw-path proof must bypass. The volume law
  is percent x 5.5 into a pool-side clamp of [-100, 100] linear gain
  (the 200% CLI cap is gain 11.0; `--force-this` at the 10000% force
  ceiling lands on the internal ceiling 100.0). The pool never
  allocates: trigger steals the oldest slot, release ramps over
  ~2 ms, and a voice dies only when its envelope crosses the
  threshold. The engine exposes no attack-time axis (the attack shape
  is the excitation burst plus the per-preset decay coefficient), so
  the attack-max/attack-zero axis the contract named is not
  applicable and is documented as such. One sandbox fact shaped the
  instrument: at ~2 tan() evaluations per active voice per sample,
  the render path costs ~0.4-1.6M pool samples/s here, so the
  long-run soak renders its one million keystrokes on a max-pressure
  schedule (the pool saturated, voice stealing continuous) instead of
  natural pacing — the compression is named in
  docs/ZACTRIX_LTS.md, and the natural-lifetime dimension is covered
  by the hot-reload session (one hour of audio at 5 keystrokes/s with
  releases) and the million-sample raw battery. The proofs, in
  execution order: PROOF 4 (numerical stability) — 144 combinations
  (24 presets x 44.1/96 kHz x three volume axes derived through the
  shipped laws), zero NaN, zero Inf/overflow, post-limiter peak
  1.0000 everywhere, the forced-Q battery above it byte-identical to
  the 2xblade-2 record; PROOF 2 (sample-rate span) — the voice
  lifetime, the c^(R/S) law's exact measurand, spreads 0.0068-0.0628%
  across 44.1/48/88.2/96/192 kHz on all 24 presets (target 0.5%),
  every per-rate hash byte-identical across independent runs, the
  -60 dB tail endpoint recorded as the excitation statistics the
  2xblade-2 control experiment already named; PROOF 3 (RT-safety) —
  the written no-alloc/no-lock/no-syscall audit of the callback and
  the per-sample path, plus the jitter measurement (natural pass
  max/p50 2.60x, saturated pass 3.58x, worst block 2.23 ms against
  the 5 ms target, on the named Xeon sandbox); PROOF 5 (hot-reload
  safety) — one hour of audio time, 120 ArcSwap preset stores, 360
  volume_bits stores, 18,000 keystrokes: zero artifacts above the 10x
  baseline, zero net-concealed blow-up signatures, pool fully
  returned after the drain; PROOF 1 (long-run soak) — one million
  keystrokes round-robin over all 24 presets, two independent runs:
  final-1000-sample hashes byte-identical
  (`0abf267b6833e0c7`), RSS growth 0 KiB, per-1000-keystroke CPU
  drift +0.93%, 19 raw-path spot checks clean, pool end state zero
  active voices. New instruments: `scripts/audit/zactrix-soak.sh`,
  `zactrix-rates.sh`, `zactrix-rt.sh`, `zactrix-reload.sh`, and the
  volume-axes extension of `zactrix-stability.sh`; the audit harness
  gained one justified dev-dependency (`arc-swap`, the crate the main
  package already pins, for the driver's faithful watcher mutation).
  The required sentence, verbatim:

  > The Zactrix Engine is certified LTS as of commit
  > `3dedb8ab26a6267066499702429d3b891f60d64f`: five independent
  > proofs — long-run soak, sample-rate span, RT-safety, numerical
  > stability, hot-reload safety — all passed on the instrumented
  > path, and docs/ZACTRIX_LTS.md carries every raw measurement. The
  > engine is frozen. Future changes require a why that passes the
  > maintenance bar: a security fix, a compatibility fix, or a
  > measured improvement proven by the same audit harness.

### Fixed

- **night-last-total-lts-5 (the zero-mute clobber — the stored
  posture's blind spot)** — the night-dinner-18 restore lane folded
  `Ok(0)` into the default volume lane on the comment's premise that
  "a zero volume slot reads as the fresh-attach shape (never a user
  mute)". The premise was false twice over: the plant SEEDS the
  control plane at attach (the loader's init writes the default
  preset id and volume 100, so a fresh attach never leaves a zero
  volume slot), and the only way a stored zero exists is
  `zylaxion volume 0` — a deliberate mute that `on` then silently
  restored as the compiled default, breaking the exact "takes effect
  on `zylaxion on`" promise the lane exists to keep. The fix is the
  `stored_volume_or_fallback` law: a successful read is always
  user-meaningful and is honored verbatim (a mute is a mute); only a
  FAILED read defers to the resolved default, and the posture writes
  that follow fail loudly if the map stays dead. The false comments
  in lifecycle.rs and the preset module header are corrected in the
  same commit — a doc lie that blessed the behavior was half the
  bug. Found by the third night-total-lts depth pass
  (docs/audit-night-total-lts.md), pinned by
  `stored_volume_law_honors_the_mute`, full local battery green
  (225 tests, fmt, clippy -D warnings across --all-targets
  --all-features on the ebpf-feature build).

- **night-dinner-21** — the host audit's R5 judged through a door the
  invoking user may not hold. The "this boot's attach" row gated
  everything behind `journalctl -b -u zylaxion-attach` run as the
  invoking user: on the reference host (uid 1000 without the
  systemd-journal group) the read came back empty and the row read
  INCONCLUSIVE while `systemctl status` said `0/SUCCESS` — the row's
  "try re-running with sudo cached" hint was false (this one
  journalctl was never wrapped in `as_root`, unlike R6's), its
  start-unlock could not flip the row either (the same user re-read
  the same empty journal), and the parse-hygiene leg (byte-identity
  sha256, also journal-free) hid behind the same gate and vanished
  from the output entirely. The evidence order is inverted:
  systemd's own verdict (`systemctl show`: `ExecMainStartTimestamp`
  / `Result` / `ExecMainStatus`, readable by any user) is asked
  first and decides; the journal text is corroboration, reported as
  such when readable and named as absent when not; the
  never-started and start-failed FAIL lanes keep the night-dinner-17
  scoped-tail archaeology as depth, not as a gate — which also makes
  the never-started unlock actually work, since the re-run no longer
  needs the journal to read the verdict. Per night-dinner-16: the
  reader is not dead here, so there is nothing INCONCLUSIVE about
  it. On the reference host with zero posture changes the R5 lane
  now emits three rows, all PASS: PASS 23 / FAIL 0 / INCONCLUSIVE 0.
- **night-dinner-20** — two defects the green-light commit carried
  home. (1) The CI `check` job went red on the aa9316c push:
  `clippy::collapsible_if` twice (the `$SUDO_USER` gate in
  `chain.rs`, the pin-ownership gate in `doctor.rs`) under
  `-D warnings` — both nested gate pairs collapse into let-chains,
  semantics identical; the documented sandbox gate gap (no
  libasound2-dev, so clippy cannot run in-sandbox) is what let them
  through, and CI owns the full battery. (2)
  `zylaxion-handover.service` looped itself into systemd's start
  limit on the real host ("Start request repeated too quickly"):
  a path unit re-evaluates its watch at every re-arm and
  `PathExistsGlob=/run/user/*` stays true for the whole login
  session, so a oneshot without `RemainAfterExit` gets re-fired
  immediately after every exit — five starts in ten seconds, every
  boot. The unit now stays `active (exited)` with
  `RemainAfterExit=yes`, every later trigger is a no-op start job,
  and the hand-over runs once per boot at the first desktop login —
  exactly what the unit's own Description promises. The hand-over
  lane itself was never the patient: every loop iteration exited
  `0/SUCCESS`.
- **night-dinner-19** — the boot lane hands the pins over: after a
  reboot every unprivileged verb stayed broken until the owner ran
  `sudo chmod o+x /sys/fs/bpf` plus a detach/re-attach cycle. The
  boot oneshot runs as plain root BEFORE anyone logs in, the
  hand-over resolved its recipient from `$SUDO_USER` only, and the
  o+x relax lived inside that same gated lane — so the pins it
  planted were root-owned behind a shut front door, while
  `sudo zylaxion attach` early-returned "nothing to do" without
  healing either. The recipient now resolves in two lanes
  (`$SUDO_USER` first, then the first `/run/user/<uid>` desktop
  runtime, lowest uid wins; a named-but-unresolvable `$SUDO_USER`
  still reads as its own honest note, never a silent fallback), the
  idempotent early return runs the same hand-over (root only), and a
  sibling unit pair (`zylaxion-handover.path` + `.service`, installed
  and enabled by both installers) fires the attach at the first
  desktop login — boot, log in, `zylaxion on`. The doctor gained the
  matching ownership verdict (a walkable control map owned by another
  uid now FAILs with the one-command heal instead of an all-green
  report the first `on` refutes), the bpffs-reach tip stopped
  over-promising (the relax fires whenever attach has a recipient,
  not unconditionally), the attach unit's stale `User=` advice
  (attach as a non-root user cannot pin anything) is gone, and the
  uninstaller removes the new units with the old one.

- **night-dinner-18** — `zylaxion on` honors the posture the control
  map holds: the owner hit `on` resetting a stored `alps_skcm` to the
  compiled `technical` right after `preset --switch` had promised
  "takes effect on `zylaxion on`" — the resolver's lanes stopped at
  the compiled default and then wrote over the slot. `cmd_on` now
  layers the stored selection between the environment and the
  default (CLI flag > `ZYLAXION_PRESET` > the map's preset slot >
  the compiled default), and the volume follows the same law
  (`ZYLAXION_VOLUME` > the map's percent slot > the compiled 100).
  A fresh attach leaves both slots at zero, and zero is safe by
  construction — preset index 0 IS the compiled default's registry
  position, and a zero volume slot reads as the fresh-attach shape,
  never a user mute. The already-playing `on` becomes a true tuning
  no-op: the stored lanes round-trip what is playing instead of
  resetting it live. Same round, the host audit's own regression:
  night-dinner-16's gate restructure dropped R2's dump-preview
  capture and `set -u` killed the preview subshell under a PASS
  verdict ("DUMP_HEAD: unbound variable") — the capture rides in
  front of the gate again, and the R10 volume restore rides the
  `--force-this` lane when the recorded posture exceeds the 200%
  safety cap, so a force-authored live state is returned instead of
  silently downgraded to 100%.

- **night-dinner-17** — the host audit reads the boot lane from
  systemd's own verdict, not from journal text alone: the second
  run's R5 tail printed five stale Unknown-key parse lines from a
  unit file the hygiene row had already proven replaced
  (byte-identical PASS), while the unit had never started this boot —
  text archaeology and unit state said opposite things. The
  zero-marker branch now asks `systemctl show` directly: no
  ExecMainStartTimestamp means the boot lane never fired (FAIL with
  the start unlock), a non-success Result names ExecMainStatus with
  the hand-run unlock, and a successful run PASSes on systemd's own
  Result where the journal's text markers went missing. The journal
  print is scoped to entries newer than the installed file's mtime,
  so pre-fix archaeology can no longer masquerade as a live failure.
  R10 gains the root guard: the lifecycle ends in `zylaxion on`,
  which spawns the player into the invoking user's audio session —
  as root the spawn cannot reach the desktop's PipeWire and the soak
  measures nothing, so the row reads INCONCLUSIVE before mutating
  anything and names the re-run as the desktop user (the same run
  measured it live: a sudo'd audit failed the player spawn and left
  R1/R2 unable to see the hand-off posture they exist to measure).

- **night-dinner-16** — the host audit stops measuring with a dead
  reader: the second real-host run hit a bpftool whose libLLVM soname
  had vanished under it (a partial system upgrade), and the script
  turned the loader's error text into verdicts — R2 and R4 failed with
  loader noise, R8's keymap census reported `0 mapped keycodes` out of
  a tool that never ran, and R10 declared `no tap is planted` while
  the R1 census counted all six pins and the stats counter answered
  status. R0 now probes bpftool once (`bpftool version` must exit 0),
  stamps the health on the environment line, and every
  bpftool-dependent row routes through the fault: rows that can still
  measure (the unprivileged walk and stat, the parity hash, the
  stats-map press counter) keep measuring, the rows that cannot read
  INCONCLUSIVE with the repair unlock. R5's failed-marker branch
  prints the unit journal's last lines, so the paste itself names why
  the boot lane never completed (a start with all pins present is the
  idempotent no-op — it still logs `Finished` and the row passes).

- **night-dinner-15** — the host audit's measurement artifacts from
  the first real-host run (CachyOS, kernel 6.18.50, an older bpftool)
  closed as one instrument pass: R5 strips journalctl's
  `-- No entries --` placeholder before the emptiness test, so a unit
  that never ran this boot reads INCONCLUSIVE with its unlock, never
  a FAIL; R10's detach-cleanliness row asks the global program table
  for the pre-detach id (plain text first, JSON second) instead of
  re-reading a pin path detach just removed — on some bpftool builds
  the read error lands on stdout, survives `2>/dev/null || true`, and
  a clean kernel read as a live program (the empty `(id )` in the old
  FAIL text was error text parsing no id); R8 and the R10 soak read
  run_cnt from plain-text output when the JSON field is absent (older
  bpftool builds print it in text only), the deaf branch now carries
  the keymap census and the corrected bpftrace unlock
  (`interval:s:3` — the old `interval:s3` one-liner did not parse),
  and the soak's unreadable-run_cnt branch names both attempts
  honestly.

- **night-dinner-14** — the host audit's own instrument bugs, caught
  by its first real run: R9's resource-summary awk carried an
  unterminated string (a stray quote after the last field) so the row
  rendered empty parens; R0's bpffs stamp grepped for the literal word
  "bpffs" and printed "<bpffs NOT mounted>" on a host whose pins were
  very much mounted (the fstype is `bpf` on modern distros); R5's
  success row grepped for `status=0/SUCCESS` — systemctl's own
  rendering, which `journalctl` output never carries, so the row could
  never pass — and its Unknown-key hygiene row grepped the whole
  boot's journal, failing on historical lines even with the fixed
  unit installed (now: sha256 of the installed unit against the
  tree's asset, with the journal archaeology scoped to parses after
  the installed file landed).

### Changed

- **night-last-total-lts-6 (the infra pass closes the greeter-uid
  watch)** — the hand-over path unit's trigger and the attach's
  recipient filter spoke different laws:
  `PathExistsGlob=/run/user/*` matched ANY runtime directory while
  `first_desktop_runtime_user` accepts uid >= 1000 only — on a host
  whose login manager creates its own runtime directory (GDM's
  greeter user, the classic /run/user/120), the watch fired at the
  greeter login, the attach found no desktop recipient, and
  RemainAfterExit kept the service active so the REAL login's
  trigger became a no-op: the pins stayed root-owned and zero-touch
  silently degraded to the doctor's FAIL row plus a manual attach.
  The fix is one glob — `/run/user/[1-9][0-9][0-9][0-9]*` — four-plus
  digits starting 1-9 never match the system uid range and always
  match the desktop range, so the trigger speaks the same law as the
  filter. The same pass killed the audit script's bare `cd`
  (SC2164 — the fail-fast class night-total-lts-4 established for
  the gates) and appended the third-pass section to
  docs/audit-night-total-lts.md. Host note: installed units predate
  the fix — the install lane refreshes them, and the audit's
  parse-hygiene row names the byte mismatch until it runs.

- **night-dinner-14** — the host audit verifies effects, not exit
  codes: R10's lifecycle now proves each step did what it claims
  (off must retire the registered player pid, detach must leave a
  kernel that answers no `bpftool prog show pinned` query, attach
  must replant a NEW program id — an unchanged id is the attach's
  idempotent no-op and the soak is skipped rather than measured
  against a stale generation — and on must register a fresh pid),
  with a D-state pre-flight naming a wedged player before it can
  make the rows lie, and the restore reading back what actually
  stuck. R8's deaf branch discriminates the two failure shapes via
  the program's own `run_cnt` — fired-but-gates-dropped versus
  link-dead (the kernel never calls the attach point) — with a
  keymap census in the same branch and a bpftrace one-liner as the
  named unlock. The correction the first host paste commissioned:
  its `--full` run scored seventeen PASS while the pinned program's
  `loaded_at` predated the run's own lifecycle.

- **night-total-lts-4 (the infra pass tightens its own gates)** —
  the second depth pass ran shellcheck 0.11.0 over every repo
  script and closed the three warning-class findings, all in gate
  infra: the wholesale gate's bare `cd $REPO_ROOT` gained the
  fail-fast (`|| exit 1` — a failed cd would have left every gate
  silently policing the wrong tree), the actions-pin gate lost its
  dead `EDIT_KEYS` variable, and the parity gate's deliberate
  single-object loop now carries its reason in writing (the
  shellcheck directive + the growth-path comment). The audit
  report gained the full second-pass section
  (docs/audit-night-total-lts.md): the fresh nd3/nd4/nd5/nd6
  surface read end to end, the hostile-input stress against the
  real binary, and the first pass's sandbox limit (no local
  battery) honestly closed.

- **night-dinner-1 (the README signs off in the house voice)** — a
  closing footer line, `built with curiosity`, set
  centered under the existing tagline block in README.md. Cosmetic;
  no technical claim touched.

- **night-dinner-2 (the release checksum lane upgrades from BLAKE2b
  to BLAKE3)** — the release tarballs now carry `*.b3sum` files
  (BLAKE3-256, the official `b3sum` CLI) instead of `*.b2sum`
  (BLAKE2b-512), keeping the three-family defense in depth: SHA-2,
  BLAKE3, SHA-3 XOF. The workflow installs the helper
  version-pinned (`cargo install --locked b3sum@1.8.7`) inside the
  Prepare step itself — reproducible digest, no unpinned drift, and
  the host-vs-target split documented (the matrix `--target` never
  touches the helper build). The asset-inventory loop, the
  enumerate-assets `find`, the release page's verification section,
  and every checksum claim in the docs tree moved to b3sum in the
  same commit so no page asserts the dead lane. Older releases keep
  their `*.b2sum` files and VERIFY_RELEASE.md carries the legacy
  verification command for them.

- **night-improve-30 (the release page speaks the reference format,
  and speaks it from the API)** — the depth audit's second finding:
  the v80.0.0-beta.1 pre-release page shipped a bespoke body (a
  hand-rolled Artifacts/Platform-labels table) whose Changes section
  came out EMPTY — the inline renderer read its changelog boundary
  from the local clone, a shallow checkout carries no previous tag,
  `git log` answered empty, and nothing downstream noticed — and the
  page looked nothing like the zelynic releases the owner holds up
  as the reference. The zelynic cosmostrix release-page shape ports
  over as one implementation in the tree:
  `scripts/release/generate-release-notes.sh` — the compare-API
  renderer (no clone dependency, no local refs), the
  "Internal research:" classifier with its pinned self-test battery,
  the category `<details>` sections with per-commit links, the dual
  range line pre-release testers get (N commits since the previous
  build · M commits since the last stable), the honest compare-API
  truncation note, the 120,000-byte body budget that trims the
  full-changelog listing from its tail instead of losing the
  Verification section to GitHub's silent ~125,000-character
  storage cut, and the GPG + checksum policy block rendered last.
  release.yml's body step now computes the boundary from the tags
  API (retry-wrapped, three attempts five seconds apart), renders
  through the generator after its self-test passes, and carries the
  independent 124,000-byte platform-cap tripwire; the publish step
  takes its title from the generator's output (the bare tag, the
  cosmostrix convention). The live v80.0.0-beta.1 page was
  re-rendered through this exact path and patched in place —
  1,282 characters of half-empty bespoke body replaced by the
  6,062-character reference format with all 18 commits since
  v80.0.0-alpha.1 classified and linked (163 since v11.0.0, the
  last stable).

- **night-improve-31 (the prebuilt lane enforces itself at commit
  time)** — the depth audit's finding, closed end to end: the release
  commits (v80.0.0-alpha.1, v80.0.0-beta.1) touched `ebpf/Cargo.toml`
  and `ebpf/Cargo.lock` and shipped with the prebuilt lane untouched —
  the manifest's `ebpf_tree_sha256` pinned a tree the checked-out
  commit no longer matched, and no gate anywhere noticed. The zelynic
  NIGHT-dinner-1 shape ports over as three files and one wiring:
  `scripts/gates/check-prebuilt-parity.sh` (the object's ELF sanity +
  GLOBAL-symbol surface, every manifest row against the disk bytes,
  the live `ebpf/` tree against the pin, and the phantom-pin guard
  for assume-unchanged/skip-worktree churn), `scripts/gates/
  check-commit-gate.sh` (the fail-closed parity and pairing arms — a
  commit that stages `ebpf/` must stage `ebpf-prebuilt/` in the same
  commit — plus the advisory actions-pin lane), and the trivial
  `.githooks/pre-commit` shim. `gate-keepers.sh` self-installs
  `core.hooksPath=.githooks` (repo-local, never global) on its first
  wholesale run, so every commit on a clone runs the gate even when
  the wholesale run is forgotten. The tree-pin recipe moved to the
  zelynic shape — the sha256 over the LC_ALL=C byte-sorted,
  NUL-separated sha256sum listing (digest plus path per line) — in
  the generator and the gate in the same commit, so the two cannot
  drift: the hashed listing now carries each file's path, and a
  content-preserving rename under `ebpf/` still stales the pin. The
  lane itself regenerated honestly: the tap object rebuilt from the
  current `ebpf/` tree under the pinned toolchain
  (`nightly-2026-09-18` + `bpf-linker` 0.11.1), the manifest
  rewritten by the generator (fresh object sha256 `4765f080…`,
  tree pin `96790f82…`, size unchanged at 2936 bytes), and the gate
  re-run green after the refresh — the same drift the gate exists to
  catch is the drift it opened with.

- **night-hunter-5a (the personal-machine lane moves in with the
  package lane)** — `install-on-my-machine.sh` left the repo root
  for `scripts/package/`, beside the baseline installer it mirrors:
  one directory owns every install posture. The move is pure — the
  script's `REPO_ROOT` math gained the two-level climb its new
  home requires (`dirname`/`../..`), the header and usage text
  now describe the baseline lane as the sibling it lives next to,
  and every cross-reference was re-pointed (README's one-command
  block, scripts/package/install.sh's prose, docs/RULES.md). A
  path-math regression here would have failed loudly (no
  Cargo.toml at the computed root), and the recomputed root was
  verified against both required files before the commit.

- **night-doc-1** — the honest surface. The musl-dormant phrasing
  and the design-bounded philosophy are now stated in plain language
  where a reader will find them: the dormant lane's reason is
  technical (cpal → ALSA → no static libasound.a for musl; glibc
  static-shape covers the 99%), and the freeze is framed as a
  decision the engine earned, not a shortage of ideas. No code,
  tests, or frozen surfaces touched. Two paragraphs the engine
  earned: the musl lane is dormant for a reason, not a promise, and
  the freeze is a decision, not a shortage. Both are now written
  where a reader will find them.

- **night-private-research-2xblade-2** — the Range Question: one
  decision, taken from the audit data, executed in one direction.
  The reading (the audit end to end, the engine's clamp sites, the
  registry's descriptions, the range pins) found three facts: the
  contract's written rationale ("resonance > 10.0 becomes
  numerically unstable in single-precision TPT SVF") is contradicted
  by the tree's own pin — `test_svf_high_q_does_not_blow_up` runs
  the SVF at Q = 50 for 44,100 samples and asserts finite output —
  so the ceiling was inherited, never measured; the contract is
  enforced at four sites (the ranges constants, `validate_and_clamp`,
  the two per-sample safety-net clamps on the click and spring
  curves, the registry test tree); and the description scan is wider
  than the mission's five — "long ring" is verbatim in
  `ibm_model_m` and `clicky`, "long mid ring" in `retro_typewriter`,
  "long bass sustain" in `oceanic`, beside the promised
  resonant/thock/hollow/ping language on `buckling_spring`,
  `alps_skcm`, `gateron_yellow` and `classic`. The owner's decision:
  EXPAND — the Q range contract moves from `[0.1, 10.0]` to
  `[0.1, 30.0]`. The Q range contract expanded because the audit
  named it as the ceiling and the reading confirmed five presets
  whose own text promises a ring the old contract could not deliver.
  The engine's architecture is now the shape its descriptions
  promise. No preset regressed; every tier change is named in
  docs/ZACTRIX_AUDIT.md. Path A ran in order: the numerical
  stability battery (`scripts/audit/zactrix-stability.sh`, a new
  harness mode rendering each scan-set preset with every stage
  forced to the 30.0 ceiling, one million samples per rate, through
  the raw model path with no VoicePool safety net) came first and
  came back clean — zero NaN, zero Inf, zero output denormals, every
  TPT integrator state bounded, and the c^(R/S) retention law's
  direct measurand (voice lifetime) agreeing across 44.1/48/96 kHz
  within 0.02%; the two honest residues it found (denormal
  integrator dust at voice death, and a rate-dependent -60 dB tail
  endpoint) are control-proven pre-existing properties of
  noise-driven synthesis, recorded in the audit doc. Then the
  re-tune, fit-surface-first (`--fit`, `--modal-debug`): eight scan
  presets re-tuned, five rose B -> A (ibm_model_m, classic,
  buckling_spring, alps_skcm, retro_typewriter — the modal column
  went from one non-zero row to six), three hold B with zero
  regressions and the reason named (clicky: its 1 ms spring cannot
  reach the modal picker without breaking the flatness and
  attack/tail bands; gateron_yellow: a lubed linear's spring is
  deliberately ringless — the thock is the identity; oceanic: its
  100 Hz mode sits on FFT bin 1, below the tracker's bin-2 pickup
  floor — the ring is delivered and now measured inside the energy
  band, +18.6 -> +11.6). topre holds A untouched; the four identity
  refusals hold C untouched; the sixteen untouched presets reproduce
  the 2xblade after matrix byte-for-byte. The audit instrument gained
  the stability mode and the fit surface; the metric definitions
  did not change, and `zactrix-audit.sh` stays byte-reproducible
  (two consecutive runs diff-clean). Full battery green: fmt, strict
  clippy all-features, 209+38+38+53 workspace tests + 55 harness
  tests, rustdoc -D warnings, build.sh --check-all (cargo-audit
  skipped: not installed in the sandbox), gate-keepers all sections.

- **night-private-research-2xblade** — the Zactrix Engine: the
  acoustic engine's spectrum learns to move. The pass started as a
  measurement, not a feature: a headless audit harness
  (`scripts/audit/zactrix-audit.sh`) rendered all 24 presets through
  the real render path at 96 kHz and scored four physical movement
  metrics per preset against conservative physical bands
  (`docs/ZACTRIX_AUDIT.md`). The frozen-coefficient engine measured
  A = 1, B = 17, C = 6 — 21 of 24 presets carried 99+ percent of
  onset energy in the first 5 ms — and the Phase 0 gate opened. The
  Zactrix Engine makes the spectrum evolve with the actuation it is
  voicing. The change is architectural: the three TPT SVF stages
  gain time-varying cutoff and Q, driven by physics-derived curves.
  Every preset was re-audited; every tier change is named in
  docs/ZACTRIX_AUDIT.md. No preset regressed. Stage A (click)
  collapses from broadband to the click band over ~3 ms, stage B
  (spring) travels from the click band into the spring band over
  ~5 ms while Q wakes, stage C (housing) keeps the constant whose
  long ring stays the existing envelope's job; the curves are
  authored in seconds and Hz and are sample-rate invariant by
  construction. The engine struct carries the Zactrix name (the
  historical `MechanicalClick` remains as a documented alias). The
  re-tune raised the housing resonance on 20 presets under the
  level-preserving `mix x Q` law, with click/spring/decay/ambient
  rows untouched; four presets refused the fit on identity grounds
  and are recorded as exceptions. Same-instrument before/after:
  centroid drift and flatness evolution roughly doubled on the
  fitted crowd, six voices now sit inside the physical attack/tail
  band (three before), `ibm_model_m` and `buckling_spring` rose
  C -> B, `topre` holds A untouched. The honest residuals — the
  Q <= 10 range ceiling on ring survival, the modal column's
  32-48 ms late frames, and the four refusals — are named in the
  audit doc, not hidden.

- **night-improve-28** — the honest architecture ledger,
  `docs/EBPF_ONLY_VS_DAEMON.md`: the eBPF-only bet costed against
  the deleted daemon era, with the win rows carrying their
  verifiers and the cost rows keeping their irreducible remainders
  (the 5.15 kernel floor, the one privileged attach step, the
  Ubuntu unprivileged-bpf lockout, the kernel-adjacent bug class,
  the harder field diagnosis, the lost runtime sound customization,
  the nested nightly build, the partial-pin crash artifact, the
  aya-side debit in the dependency ledger). The stale daemon-era
  prose in `docs/PHILOSOPHY.md` is dead with it: the daemon-era
  "one job" opener, the PID file and IPC socket claims, the
  "evdev through libinput" input chapter (now the eBPF-only input
  chapter, linking the ledger), the libinput/serde/toml dependency
  chapter (now the real set), and the daemon-state overview facts
  (now the real ones).

- **night-improve-29** — the masterclass CLI/UX tidy of the discovery
  and probe surfaces. `list-presets` renders ONE line per preset — the
  name in a fixed-width column, the description beside it, the
  session-active row marked at the end — and the how-to footer
  (`Active preset:` restatement, the `Switch preset:` block, the
  volume tip) is gone: a list lists, the help and the overview teach.
  An env override that names no registered preset is now named in an
  inline note instead of silently falling back to the marked default.
  `list-backends` and the overview's audio line, and the doctor's
  audio section, all render the same compact one-device shape; the
  doctor's audio probe now OPENS the device (a name without a working
  config was a false PASS on hosts whose `default` PCM cannot open)
  and reports "present but not openable" honestly. The raw libasound
  C-level stderr spew (up to eight `ALSA lib ...` lines on a cardless
  host) is silenced for the probe surfaces via a quiet-ALSA guard —
  alsa-sys joins as a target-gated dependency at cpal's own pin
  (0.3.1, zero lockfile delta), restoring the library default on drop
  so the player path keeps its full diagnosis. Stale-claim kills in
  the help and the crate doc: "kernel evdev in, low-latency PipeWire
  audio out" → "the eBPF tap in, low-latency ALSA audio out"; the
  `ZYLAXION_PRESET` env row no longer references the dead `start`
  verb. The supermassive preset-catalog probe re-pinned to the new
  one-line shape (the scanner carries the surface it scans).

- **night-security-1** — supply-chain dependency audit and tightening.
  Every feature gate in the manifest was walked against the audited
  API surface (crate-level: all 11 direct dependencies are live, zero
  unused). Two trims landed: `signal-hook` moves to
  `default-features = false` — the default `channel` and `iterator`
  features compile the signal-delivery channel and the `Signals`
  iterator module trees this crate never touches (only
  `flag::register` and the `consts` are used, both ungated); `nix`
  drops the explicit `process` key — `signal = ["process"]` in nix's
  own feature map, so the gate was a redundant key (the audited
  surface: `sys::signal::kill`, `poll`, `unistd::{getpid, geteuid,
  Pid, User::from_name}`, `errno::Errno`). Audit findings recorded
  with no change required: the GitHub Actions estate is already
  SHA-pinned byte-identical to the zelynic reference; every direct
  dependency is current within its semver requirement; the tokio /
  regex / jni / windows lockfile entries are cpal's target-gated
  backends that never compile on Linux (the Linux-resolved graph is
  52 crates); aya's upstream `assert_matches` runtime dependency is
  an upstream choice, not addressable here. README's stale lockfile
  counts (135) synced to the real 150.

- **night-total-lts-2 (the infra audit: the docs state what the
  tree does)** — the infra half of the total-lts depth audit
  (stability, hygiene, optimization, hardening, LTS posture across
  `scripts/`, `.github/`, `build.rs`, the gates, the release lane,
  and the docs law), with the full five-dimension record,
  peak-skip justifications, and the sandbox honesty written down in
  `docs/audit-night-total-lts.md`. Three stale claims fixed, text
  and one comment, no behavior change: RULES.md's disk inventory
  named `$XDG_RUNTIME_DIR/zylaxion.pid` and `zylaxion.sock` — both
  died with the daemon in night-improve-23, and the tree writes no
  files at all (the pidfile lives in the kernel's `PLAYER_PID`
  slot), so the row now says exactly that; RULES.md's trademark row
  pointed at a nonexistent `docs/trademark.md` (the file is
  `TRADEMARK.md` at the repo root); the GLOSSARY's IPC-socket entry
  spoke of the deleted socket in present tense and now marks it
  DELETED with the deletion pass named. The doctor's
  XDG_RUNTIME_DIR check gained the intent comment its absence
  invited (the audio-server session posture — zylaxion itself
  writes nothing there). The audit's dimension verdicts, verbatim
  from the report: stability PASS (the six proofs' measurand
  verified byte-identical from the certification commit through
  HEAD; zero RT-hot-path panic sites), hygiene PEAK (zero stale
  markers, zero orphaned scripts, all 21 `allow`s documented and
  spot-verified), optimization PEAK (the freeze bar plus measured
  hot paths leave nothing to answer), security PASS with the
  map-pid kill path closed in night-total-lts-1, LTS PASS (the
  freeze-pin bookkeeping reconciled, the self-enforcement chain
  verified live during both audit commits).

### Fixed

- **night-dinner-11 (the tarball carries exactly the lane it serves,
  and the boot unit stops arguing with systemd)** — two publish-lane
  repairs in one pass. The registry tarball had no include allowlist,
  so `cargo package` walked the default file set and the tarball's
  shape was an accident of that walk: Cargo.toml now declares the
  include-mode allowlist (an allowlist fails closed, an exclude list
  fails open) that carries exactly the build lane (src, build.rs +
  build/*.rs, ebpf-prebuilt/**), the declared targets (examples/** —
  autoexamples stays on — and the #[path]-wired test/**), the
  manifest pair with the toolchain pin, and the compliance documents;
  ebpf/ is deliberately absent — build/ebpf.rs selects the
  registry-prebuilt lane precisely on its absence, so a plain
  `cargo install zylaxion` keeps landing full-featured on a stable
  toolchain. Separately, assets/zylaxion-attach.service carried
  `RemainAfterExit=no` twice: once in [Service] (correct) and once in
  [Unit] (a key that section does not know — every daemon-reload on a
  host running the unit logged `Unknown key 'RemainAfterExit' in
  section [Unit]`, observed live on the owner's machine). The [Unit]
  copy is gone; the [Service] copy keeps the contract (the oneshot
  stays dead, failures stay loud). Verified with `systemd-analyze
  verify` before and after (the warning reproduces on the old file
  and disappears on the new one) and with `cargo package` (the
  tarball's exact file list matches the allowlist).

- **night-total-lts-3 (the rare-errno fold — the last door the
  "not attached" lie family had left)** — the night-dinner-3
  classifier folded every unknown errno to Absent, so a world this
  build could not classify (EIO on a dying bpffs mount, ELOOP on a
  tampered path) read as "not attached" in status and "sound is
  off — nothing to stop" in off while a player kept playing: the
  exact lie family nd3 closed for EACCES, resurrected for the
  exotic errnos. The fix is the `classify_pin_stat` law: only
  NotFound earns the absent verdict, only PermissionDenied earns
  the walk-block verdict, and every other errno defers to the
  syscall that follows — the classified open, which reports its
  own errno verbatim; status gained the matching third arm
  ("cannot be seen"), off routes the unknown world to the honest
  hard error. Found by the second night-total-lts depth pass
  (docs/audit-night-total-lts.md), pinned by
  `pin_stat_classification_law`, full local battery green
  (224 tests, fmt, clippy -D warnings — first audit pass able to
  run the whole battery in the sandbox).

- **night-dinner-6 (the Miri leg fits the push budget — the UB net
  stays on every code push, the interpreter just stops chewing the
  math)** — the owner's push-CI budget is 2-5 minutes and the
  Dragon Guard - Miri leg owned the wall clock 3-7x over: the
  interpreted workspace suite measured 8.5-10.7 minutes per code
  push (every one cancelled by the next rapid push — burned
  compute, zero verdict) and 33 minutes green when one finally
  finished, against a push estate whose other three legs all fit
  the budget (Gate-keepers 0.4m, CI 2.0m, Supermassive 2.8m). The
  33-minute run's own log gave the answer: 93% of the wall clock
  sat inside FIVE tests — the two freeze doc-assertions whose
  full-text scans of README/CHANGELOG cost ~23 minutes interpreted
  (the changelog one alone ~20) and the three sample-loop render
  tests (~6 minutes of pure float work). All five are pure safe
  code with no pointer/borrow surface the other ~210 tests do not
  already cover, so each now carries `#[cfg_attr(miri,
  ignore = "…")]` with its reason spelled out (the night-guard-1
  pattern) and still runs NATIVELY in every other lane — ci.yml's
  cargo test and the Supermassive VM battery own the math and the
  docs assertions; the interpreter keeps the pointer/alloc/FFI
  surface it exists for. The push and pull_request triggers stay
  (a fast UB net on every code push, not an absent one), the
  Sunday sweep and workflow_dispatch keep their weekly/on-demand
  roles, and the job's timeout drops 60 -> 20 minutes as a
  fail-fast cap. The scoped suite is expected to land in ~4
  minutes on the runner.

- **night-dinner-3 (the first run survives Debian 13, and the doctor
  stops lying about readiness)** — a live first-run session on
  Debian 13 exposed a three-verdict lie: bpffs mounts `mode=700`
  there, so `attach` handed the pins to the user while the user
  could not walk to them, `doctor` declared "All checks passed" on
  an unusable tool, and `on` misread the blocked walk as "the tap is
  not attached" and prescribed a re-attach that fixed nothing. Fixed
  in code from every direction: `attach` now completes the hand-over
  it promises (stats the walk as the sudo user and adds the single
  `o+x` bit to the mount root when blocked — logged with its undo,
  never `o+r`); `doctor` gained the `bpffs reach` station evaluated
  as the identity that runs the verbs; every "not attached" verdict
  (`on`/`off`/`status`/`preset`/`volume`) now stats the control-pin
  path first and separates a genuinely absent tap from a
  walk-blocked mount, each with its own message and fix — `off`
  under a blocked walk no longer claims "nothing to stop" while a
  running player keeps playing. The doctor's unprivileged-bpf
  verdict also stopped asserting a boot-wide lock it never
  witnessed: the value-2 arm now splits on the
  `bpf.unprivileged_bpf_disabled=2` boot parameter read from
  `/proc/cmdline` — a boot-param 2 reads "locked … cannot be
  re-enabled this boot", the distro-default 2 (the Debian 13 shape
  the live session flipped with one sysctl) carries the remedy
  inline. And the root-session doctor downgraded the XDG_RUNTIME_DIR
  station from a false FAIL to an honest note about the sudo user's
  actual runtime dir. Documented end to end: README's
  "First run, end to end (the fast path)", the Debian 13 entry in
  docs/KERNEL_COMPATIBILITY.md (layout / symptom / fix / status /
  provenance), the privilege accounting of the front-door relax in
  docs/ZACTRIX_SECURITY.md, and the glossary's "bpffs front door".

- **night-hunter-8.1 (the audited surfaces stop carrying the
  broken-pipe panic)** — the same status/attach audit noticed the
  output module already documents the law ("`zylaxion -V | head -1`
  must not kill the process with SIGPIPE-by-panic") and provides the
  broken-pipe-safe `print_stdout_line` for it, but the report
  surfaces still printed through raw `println!` — which panics on a
  closed pipe, so `zylaxion status | head` could die with a 101 and
  a panic spew instead of finishing quietly. The audited surfaces
  (the status report, the `--verbose` telemetry render, the
  attach/detach summaries) all ride the safe lane now. Plain-pipe
  bytes are unchanged (the safe emitter adds the same newline);
  the telemetry section header now also rides the brand-purple
  section tier like the overview's headers, and the render's
  `total presses:` line the CI telemetry probe greps is untouched.
  The rest of the report family (doctor, overview, catalog, update)
  still carries the raw `println!` shape — named here as the
  residue, a mechanical follow-up, not silently ignored.

- **night-hunter-8 (the status player line stops contradicting
  itself, and the failed state gets its name)** — the audit of the
  remaining CLI output surfaces (`status`, `attach`) under the
  night-hunter-4 tier law caught one real lie: the player line
  wrapped its tiered state word in an unconditional green
  `running` prefix, so a failed player rendered as
  `running (pid …, state: failed)` — the green affirmative
  refuted by the red word on the same line — and a running player
  said "running" twice. The state word IS the verdict now: one
  word, its own tier (`running` green, `starting`/`idle` grey,
  `failed` red, `unknown` yellow), exactly the law the surrounding
  comment already claimed. Alongside it, the player state
  vocabulary got its missing names: `STATE_FAILED` was an anonymous
  `3` in the write path (`fail()`) and a different anonymous `3` in
  the status reader, with `1` (starting) hardcoded in the reader
  while the writer used a named constant — three literals waiting
  to drift. The full word list now exists on both sides per the
  established private-alias shape (sound/mod.rs for the reader,
  player.rs for the writer; the kernel side owns only the slot
  index). Attach/detach surfaces audited clean in the same pass:
  the attach summary's every literal matches the chain's init
  values, the detach summary names every outcome shape, the
  `TapKind` labels are the exact kernel symbols, and the volume
  "(100 = the compiled default)" claim matches the attach-time
  default.

- **night-hunter-6 (the detached player owns no terminal bytes)** —
  the owner's live catch: a `preset --switch` an hour after `on`
  sprayed the player's INFO log line into the shell, and five idle
  minutes printed the 300s heartbeat notice the same way — leaks
  that made the terminal dirty. Three layers fixed. The `on` verb's
  spawn now hands the detached player no stdio at all (stderr was
  inherited so startup errors stayed visible; the parent's failure
  messages already name the honest diagnostic lane — `zylaxion _play`
  in the foreground — so nothing is lost). The player's log default
  drops to warn (it was info — every state transition became a
  terminal line; RUST_LOG=info restores the full story where someone
  is actually reading). And the core's raw `[zylaxion-core]` prints
  — the startup tuning banner, the stop line, the idle heartbeat,
  the input-disconnect line — all ride the log lane now instead of
  bypassing it, so verbosity obeys RUST_LOG everywhere. The
  switch/volume confirmations themselves stay one line each and now
  ride the green tier. Battery: fmt, clippy -D warnings, 218/218.

- **night-hunter-7 (the doctor answers the first question an owner
  asks a binary, and the help drops the stale name)** — two surface
  changes in the zelynic lineage. The doctor's Build-facts block
  gained the binary's own build-flavor verdict, the NIGHT-dinner-3
  shape: `Build: FULL-LIFE (eBPF objects: source-built)` on the
  default lane, `HALF-LIFE (eBPF objects: dormant (not compiled))`
  plus an install hint on a --no-default-features build — cfg!
  truth baked next to the objects it describes, the lane detail
  read from the ZYLAXION_EBPF_LANE stamp, green/yellow tiers per
  the house law, both lanes verified live. And the help header
  dropped the stale "Real-time Mechanical Keyboard Acoustic
  Synthesizer" banner description — the brand line is now the bare
  `━━━ zylaxion ━━━`, with the current identity (the Cargo.toml
  description, drift-pinned) carrying the one-liner below it.

- **night-hunter-5d (the LOC cap holds again — three files split,
  zero logic moved)** — the Gate-keepers Rust LOC cap had been red
  in CI since the last session's work pushed three files past the
  600-line law: `src/commands/info.rs` (661), `src/commands/sound.rs`
  (636), and `src/ebpf/loader.rs` (608). All three are now
  directories with one theme per file, in the layout law's
  dir/mod.rs shape, as pure moves — every line moved verbatim or
  gained only a wiring-level visibility nudge (pub(super) where a
  sibling now needs it, cfg-gated imports where a lane's dormant
  twin would warn): info → alsa_guard / catalog / doctor / overview
  with the shared active-preset decision in mod.rs; sound →
  lifecycle / tuning / status with the control plane (slots, map
  opener, policy gates, the dormant refusals) in mod.rs; loader →
  orchestrate / chain with the wire vocabulary (TapKind, the
  control slots, the ring record) in mod.rs. The #[path] test
  wirings climbed one level with their modules; the test trees
  resolve unchanged. Battery: fmt, clippy -D warnings, 218/218
  tests (both lanes), and Gate-keepers green on all nine sections —
  the LOC gate's first full pass since the violations landed (101
  files, 0 over cap).

- **night-hunter-5c (the README's install directions stop being
  fatal)** — the flagship user-facing find: the "Install from a
  release" block sent readers to
  `releases/latest/download/zylaxion`, an asset that has never
  existed in that shape — a bare 404, caught live by the owner's
  own wget (redirects to v11.0.0, which ships only versioned
  tarballs). The replacement block was executed end-to-end before
  landing: the tag resolves through the releases/latest HTTP
  redirect (no API, no jq), the v80-line asset name is tried first
  and the legacy un-suffixed name is the honest fallback (both
  shapes verified — the legacy v11.0.0 tarball downloaded and
  unpacked, the flat v80 shape simulated byte-for-byte from the
  current release workflow's tar invariant and its binary executed
  to `-V`), and the extraction lands the binary whether the
  archive is flat or wraps one directory. The section also gained
  the checksum-verification pointer, and the prose now says which
  line (v80 or legacy v11) a `releases/latest` hit will serve.
  Stale data swept while auditing: the workspace test tree's
  dormant-lane count was re-measured at 175 (README said 147).
  Every other README command was verified against the live tree:
  all 13 Usage verbs match `zylaxion --help` byte-for-byte (the
  Pro-mode vocabulary too), the Security section's own scancode
  grep returns zero matches, the 16 doc links resolve to files on
  disk, both assets exist, the 11-direct-dependencies and
  150-lockfile-crates counts hold, the cargo aliases named in the
  source-build lane exist in .cargo/config.toml, and the release
  channel contract matches the workflow's validator.

- **night-hunter-5b.3 (the uninstaller's disable stop lying and the
  bootstrap's lost instructions)** — two more audit finds in the
  error/lifecycle paths. uninstall.sh's pre-removal disable was
  three lines that never did what they claimed: it targeted the
  SYSTEM attach unit while calling it a "user unit", gated the
  disable on NON-root (where systemctl disable cannot succeed and
  the failure was swallowed by || true) and skipped root (the one
  posture where it could), and skipped --system mode — the mode
  whose whole job is removing that system unit. The disable now
  runs in exactly the modes that remove the unit (--system, --all),
  escalates through sudo like every other system-path step, and
  says what it is. bootstrap-ebpf.sh's no-curl-no-wget branch
  interpolated ${dest} — an unbound variable under set -u — so the
  hand-install instructions died as "dest: unbound variable"
  instead of being printed; it now names ${LOCAL_BIN} like its two
  sibling branches. Both verified live (uninstall's nothing-found
  path; bootstrap --check green on this host).

- **night-hunter-5b.2 (the pins gate's advisory promise becomes
  real)** — the audit's second exit-code find: under a GitHub API
  rate limit, every action pin is unresolvable,
  check-actions-pins.sh lands on FINAL=indeterminate and exits 2
  while printing "advisory only, never a block" — but its only
  caller (gate-keepers.sh's run_section) reads every non-zero exit
  as a section failure, so the "never blocks a push on upstream
  flakiness" design line turned into a red Gate-keepers verdict on
  exactly the flaky day it was written for. CI survived until now
  because its runner token resolves the pins. The indeterminate
  branch now exits 0 with the advisory line intact — a non-zero
  verdict stays reserved for facts, not for the network's mood
  (verified live: the rate-limited sandbox run that failed the
  section now passes it).

- **night-hunter-5b (the CPU-tuned install lane stops pretending)** —
  the night-hunter-5 script audit's flagship find: the
  `install-on-my-machine.sh` microarchitecture detector read
  /proc/cpuinfo with the line-number address
  `sed -n '1s/^flags.../p'` — which anchors to the FILE's line 1,
  and line 1 of /proc/cpuinfo is always `processor : 0`, never a
  flags line. The capture was therefore empty on every Linux
  machine, `detect_amd64_level` answered "base" unconditionally,
  and the v3/v4 build shapes (the parity-checked cargo aliases that
  make the lane worth existing) were dead code. The lane advertised
  a CPU-tuned binary and silently shipped the baseline one — a
  gimmick by the audit's definition. The address is now the
  /pattern/ guard (print the first line matching ^flags, then
  quit), the trap is documented at the site so nobody "simplifies"
  it back, and the fix was verified against the script's own bytes:
  the sandbox host (abm + full AVX-512 set present) now classifies
  v4 where it classified base.

- **night-guard-2 (the release manifest stops promising what
  signing may not ship)** — Dragon Guard - Release failed on the
  tag push with "Pattern 'dist/*.tar.gz.asc' does not match any
  files": the publish step's static glob list unconditionally
  promised GPG signature files, while the signing contract itself
  is optional by design (no GPG_PRIVATE_KEY secret = checksums-only
  release) and `fail_on_unmatched_files: true` turned the empty
  optional pattern into a hard failure. The publish step now
  uploads what dist/ actually holds — a runtime enumeration of the
  tripwire-certified inventory (tarballs, checksums, and
  signatures only when signing shipped them), with an empty-
  inventory guard. `fail_on_unmatched_files` stays and becomes
  honest: it now guards against a file vanishing between
  enumeration and upload, not against an empty optional pattern.

- **night-guard-1 (the Miri lane's honest posture for the rlimit
  pins)** — CI's Dragon Guard - Miri lane aborted at
  `commands::player::tests::coredump_force_is_idempotent` with
  "can't call foreign function `setrlimit` on OS `linux`": Miri
  interprets Rust and some whitelisted libc shims, but not the
  rlimit ABI, and it stops at the first unsupported foreign call —
  so the second pin (`coredump_limit_is_zero_after_force`) never
  got its turn and the lane never reached the rest of the suite.
  The two pins now carry `#[cfg_attr(miri, ignore = ...)]` with the
  reason spelled out, and the module doc records the posture: the
  gate key `cfg(miri)` is set only by the interpreter itself, so
  the pins stay fully live in the normal battery (re-verified: both
  execute and pass there) and are skipped only in the lane where
  the rlimit ABI has no kernel meaning. The test tree's remaining
  unsafe surface was statically swept for the same failure class:
  the attach-error lane touches only libc constants (interpreted
  fine) and the loader/embedded lanes use plain pointer operations
  (Miri-supported) — the rlimit pins are the only foreign-call FFI
  in the suite, and the CI Miri lane itself is the executor of the
  full interpreted sweep.

- **night-hunter-3 (the depth audit — three tests that proved less
  than their names promised)** — a full-tree sweep of all 218 tests
  (a mechanical scanner hunting zero-assertion bodies, tautologies,
  and self-referential constructions, then a manual deep-read of the
  wire-format, ABI, and engine pins plus a rootless supermassive run)
  landed three finds. `orchestrator_error_is_error` was a
  compile-time coercion wearing a test costume — zero runtime
  assertion; it now walks the real Error contract (source() returns
  the inner AudioError, downcast_ref types it, the message
  propagates). `orchestrator_error_display` asserted only an
  "audio" substring; it now pins the exact "audio: " prefix and the
  composed inner message. And `keymap_domain_is_the_keyboard_range`
  built its own local 1..=255 Vec and asserted its own construction —
  a tautology that proved nothing about the attach path; the loader
  now carries a named KEYMAP_KEYCODE_DOMAIN constant the attach loop
  iterates and the pin shoots, so the written domain and the
  documented domain cannot drift. The verdict on the rest of the
  tree: real — the P8 Orchestrator integration runs the actual run()
  loop against a MockSink and compares rendered energy, the eBPF pins
  shoot struct sizes, field offsets, and wire formats via addr_of!,
  the registry proves migration fidelity and pointer identity, and
  the supermassive battery probes the real binary image (32 rootless
  probes PASS, the one skip is the documented root-only lane).

- **night-hunter-4 (the lane law and the completed palette)** — the
  stdout verdict helpers (`ok_line`, `fail_line`, `section`,
  `tip_line`, `ok_marker`) gated on the STDERR capability probe while
  decorating STDOUT report lines: on an interactive shell with a piped
  stdout (`zylaxion list-presets | grep topre`) the ANSI bytes leaked
  into the pipe. One gate per stream now — the stdout helpers probe
  stdout, the stderr lane (error/warning) keeps its own probe. On top
  of the lane law the semantic tiers complete the report surfaces the
  palette contract promised: `status` and the no-subcommand overview
  color their verdicts (green supported/on/running/attached, grey
  off/not running/idle, yellow the stale pid and unknown states, red
  failed and verified-unsupported), the introspection footer and the
  not-attached hint ride the calm-grey tier, `list-presets` carries a
  brand-purple header, the overview's runnable commands ride the
  status-green tier with grey comments, and the doctor's BTF line and
  last-attach note join their tiers. Plain mode stays byte-identical
  everywhere (the pin holds every helper plain under the capture
  harness).

- **night-hunter-2 (the stale `<- active` marker)** — `list-presets`
  marked the active preset from the environment resolution alone
  (`ZYLAXION_PRESET`, then the compiled default), so a live session
  switched with `zylaxion preset --switch <name>` kept pointing at a
  row the player had left behind — the map slot IS what is sounding.
  The marker now reads the pinned control plane first: a live player's
  preset slot outranks the would-start resolution, a dead session's
  leftover slot does not (the next `on` re-resolves it, and the
  fallback answers what the next start would pick). The no-subcommand
  overview shares the same posture law — and its player line stops
  parroting a stale pid as if it were running (`stale pid N — the
  next \`on\` re-resolves`), with the preset and volume rows rendered
  from the same live-or-next-start rule. The overview also reads the
  control plane through the crate-visible slot constants now instead
  of raw numbers that could drift from the verbs' own mirror.

- **night-hunter-2 (the description drift)** — the version tagline and
  the help banner carried a hand-written second description
  ("Real-time mechanical keyboard acoustic synthesizer for Linux" /
  "Turn every keystroke into a spatially-accurate click sound …") that
  had drifted from the registry-facing Cargo.toml `description`. The
  zelynic family contract wins: `about = env!("CARGO_PKG_DESCRIPTION")`
  — one string, pulled at compile time, wrapping itself into the help
  banner at render time, so no second copy of the prose exists anywhere
  in the tree to drift. A test pin holds the flattened reference
  against the crate description verbatim.

- **night-hunter-2 (the Pro mode estate's missing flag)** — the
  `--force-this` escape was taught only inside the Run section's
  volume prose; the Pro mode section (the estate that documents every
  hidden and advanced spelling COMPLETELY) had no row for it. The
  Advanced flags group adds the spelling, the computed description
  column keeps its geometry, and a runnable example
  (`zylaxion volume -p 250 --force-this`) gives the copy path. The
  integration pins hold the new spelling, the group heading, and the
  example.

- **night-hunter-1 (the stale-reference sweep)** — the panic hook's
  comment taught the reader to look for the panic record in
  `journalctl --user -u zylaxion` (a unit that does not exist in the
  eBPF-only architecture; the record lands on the stderr the `on`
  invocation leaves behind) and spoke of "the daemon" and
  "foreground mode" — all reworded to the player's actual stderr
  story. `docs/RULES.md`'s zero-leakage rationale named the same dead
  unit as the side-channel surface; it names the honest surfaces now
  (the spawning terminal, shell scrollback, any log capture).

- **night-hunter-1 (the two half-blind scans)** — the telemetry
  render's per-key sweep covered `0..255` while the tap counts and
  the loader maps the full `0..=255` domain (the total rides slot
  256): keycode 255's presses landed in the total but could never
  reach the top-keys table. And `version-to.sh`'s member-name
  extractor (the dormant `crates/` lane of the lock verification)
  opened a sed group it never closed — the day the lane wakes, the
  extraction errors per member, the names come out empty, and every
  verification line false-warns; the group is closed and the pattern
  proven against a live manifest line.

- **night-hunter-1 (the control plane's one probe and one clamp)** —
  three consistency finds in the player/verb plumbing. The volume
  cell had two writers with two laws: the startup lane clamped
  through `with_volume` (±100 gain) while the watcher's live retune
  stored raw f32 bits — the same map value meant two loudnesses
  depending on when it was written; the watcher now rides the pool's
  own `volume_bits`. The player pid probe existed in three copies,
  two of them the zombie-blind kill(0) form: a ZOMBIE player read as
  alive, so `_play` refused "already playing" on a dead player, `on`
  claimed "sound already on" for one, and `off` stalled its full
  stop budget against one before advising a `kill -TERM` that cannot
  fix a zombie; both copies are deleted — every surface shares the
  orphan module's tested zombie-aware probe. And the `volume` verb's
  success print said "cap 200%" even when `--force-this` had just
  written 201..=10000: the note now names the lane that carried the
  write.

- **night-hunter-1 (the signed-noise range law)** — `u32_to_signed_f32`
  mapped the u32 domain to [-1.0, +3.0], not the documented symmetric
  [-1.0, +1.0]: the divisor rode 2²³ − 1 under a `* 2.0 - 1.0` tail
  (half the needed 2²⁴ − 1), so every consumer carried a +1.0 DC
  bias — the noise excitation feeding the waveshaper, the pitch and
  amplitude drift (up to 3× their designed extremes, asymmetrically),
  and the pan jitter (stereo pulled right). The divisor is the
  domain's own max now, both endpoints exact, and the range law is
  pinned by a sweep test.

- **night-badas-4 (round 5)** — the first full E2E probe run inside
  the micro-VMs exposed four truths, three environmental and one
  structural. The rootfs was assembled by a non-root tar extraction,
  which defaults to `--no-same-owner`: the whole guest tree landed
  owned by the runner's uid and the guest's sudo refused to run
  (`/etc/sudo.conf is owned by uid 1001`) — the real-user lane died at
  the sudo door before zylaxion was reached; the assembly now chowns
  the tree to root. The uinput built-in probe checked
  `/sys/module/uinput`, which a built-in module without parameters
  never populates (both reference kernels, verified empirically while
  `/dev/uinput` existed) — the probe now accepts the driver's device
  surfaces. The re-attach probe still expected the pre-night-improve-26
  refusal shape; it now pins the shipped idempotent-success contract.
  And the structural one: both reference kernels build
  `CONFIG_BPF_UNPRIV_DEFAULT_OFF=y` in, so the guest boots with
  `kernel.unprivileged_bpf_disabled=2` — locked for the whole boot,
  root cannot re-enable it, and every plain-user map op is refused.
  The product now probes that posture, the control-plane verbs refuse
  classified (naming the sysctl) instead of an EPERM masquerading as
  "not attached", the doctor carries the posture line, and the E2E's
  real-user lane tests what the kernel honestly allows: the full
  zero-to-hero chain where unprivileged bpf is permitted, the
  classified refusal where it is not.

- **night-badas-4 (round 3)** — the E2E rootfs lane hit the next
  era-drift: ubuntu:24.04 (noble) renamed the ALSA runtime package in
  the time_t transition, so `libasound2` has "no installation
  candidate" inside the micro-VM rootfs and both legs died before
  qemu. The rootfs step now detects the name the archive actually
  serves (`libasound2`, else `libasound2t64`) and says which one it
  picked — the payload's soname need is `libasound.so.2` either way.

- **night-badas-4 (round 4)** — the round-3 name probe was itself
  era-blind: noble keeps `libasound2` alive as a purely-virtual name
  (Provided by `libasound2t64`), and `apt-cache show` exits 0 on a
  purely-virtual name — the probe picked the dead name and the install
  still died with "no installation candidate". The honest probe is the
  resolver itself: an `apt-get install -s` simulation of each name,
  and the first that resolves wins.

- **night-badas-4 (round 2)** — the first runs to reach the deep lanes
  found three more facts, each verified empirically before the fix.
  (1) The eBPF validator's own diagnostic caught its second bug: plain
  `readelf -S` truncates section names to 17 columns
  (`fentry/input[...]`), so a full-name grep can never match — the
  section list now comes from `readelf -SW`, and the fresh validator's
  named-failure shape is what surfaced it on the first red run.
  (2) The supermassive E2E kernel resolver died per-leg: noble's
  7.0.0-38 carries the whole 166 MB module set in `linux-modules`
  alone and the archive refuses the `linux-modules-extra-7.0.0-38`
  name (apt exit 100), while jammy's 5.15 ships the 64 MB extra deb —
  the extra download is now best-effort by design. (3) The module
  chain's uinput requirement was written blind and both reference
  kernels disprove it: jammy's 5.15.0-198 and noble's 7.0.0-38 build
  uinput INTO vmlinuz (`modules.builtin` carries
  kernel/drivers/input/misc/uinput.ko in both; no .ko ships in any
  deb — verified by downloading and listing all five module debs).
  The workflow now requires only the sound chain (soundcore, snd,
  snd-timer, snd-pcm, snd-dummy — staged from the same kernel's debs),
  stages a uinput.ko when the archive ships one, otherwise verifies
  the built-in and says so; the guest init accepts the built-in via
  the honest probe (`/sys/module/uinput`) instead of failing the
  keystroke injector's kernel half.

- **night-improve-27** — the old era is eliminated and the master
  volume has a ceiling. The volume lane carried no upper bound at all:
  `zylaxion volume -p 1000` answered "volume set to 1000%" and wrote
  the map straight through (the help text already promised `<0-100>` —
  a promise the parser never kept). Both write entries now enforce the
  owner's 200% safety cap: the CLI parser refuses anything above 200
  with the fatal-input verdict (exit 2, before any map write), and the
  `ZYLAXION_VOLUME` env lane refuses a gain mapping above the same
  ceiling with a hard error naming it — never a clamp, so the control
  map can only ever carry a value the user asked for in writing. The
  help surface and its pins now document `<0-200>`. The same sweep
  killed the daemon-era residue that survived in the runtime wording:
  the root refusal for `on`/`_play` told a story about "the daemon"
  planting "root-owned session state (lock, socket, PID)" — state no
  process in this architecture has written since night-improve-23;
  the honest harm today is a root audio session no user desktop
  shares (the privilege audit table now lists the real surfaces:
  `on`/`_play` refused, `off`/`status` allowed, and no `start`/
  `daemon`/`stop` verbs that do not exist), the signals module's
  SIGHUP rationale named `cmd_start`/`cmd_daemon --foreground`
  (deleted verbs) and now explains the real lane (`_play` in a
  foreground terminal vs the detached spawn), and `on`'s second run
  says what actually happened: "sound already on: preset ..., volume
  ...% (player pid N kept — preset updated live)" versus the fresh
  spawn's "new player pid N". The version manager
  (scripts/dev/version-to.sh) learned the lesson of the
  v80.0.0-alpha.1 rehearsal: a sibling manifest that carries its own
  version line can also carry its own DETACHED workspace lock, and a
  bump that leaves that lock stale kills every later --locked build of
  the lane ("cannot update the lock file ... because --locked was
  passed"). The script now syncs each touched sibling's lock with
  `cargo update --workspace --offline` in its own directory, verifies
  the entry, and the staging hint (and the --commit path) name every
  file the run actually touched — never a partial `git add` again.

  The live test then surfaced the lifecycle seam, and the second
  half of the night closed it. The player could outlive the map it
  was watching: detach unpinned the control map, but the old player
  held the old inode and kept running against a flag only it could
  read. Two players, two maps, two worlds, both producing sound.
  The wire was made whole in night-improve-26; night-improve-27
  makes the lifecycle whole. `detach` now reaps the running player
  BEFORE a single pin unlinks — the enabled gate clears in the map
  the player is watching (its own 100 ms watcher exits on it), and
  the 0 → SIGTERM → SIGKILL escalation ladder drives until the pid
  is gone, every step logged. `attach` sweeps /proc for a process
  whose cmdline is EXACTLY this binary plus the `_play` argument and
  reaps it before any kernel state is touched (exact match only —
  unrelated processes are untouchable; a survivor refuses attach
  with the pid and the fix). `on` runs the same sweep before
  spawning, idempotent from any state, and its already-running check
  keeps its place ahead of the sweep so a live registered player is
  kept, never killed-and-respawned. The liveness probe reads
  /proc/<pid>/stat's state byte because signal 0 alone cannot tell a
  zombie from a live process. The volume lane completed its design
  in the same night: the gate moved from the clap parser (a generic
  range error) into the session layer, where `volume 1000%` refuses
  with the exact boundary message and the `--force-this` escape
  (201..=10000; past the force cap nothing passes), the success
  print names the cap ("volume set to N% (100 = the compiled
  default, cap 200%)"), and the `ZYLAXION_VOLUME` env lane gained
  its absolute-gain ceiling (10.0). The 300s idle line was reframed:
  it teaches the two actions ("type to hear the sound, or
  `zylaxion off` to stop") and hands the tap-liveness fork to
  `zylaxion doctor` — the player's seat cannot prove tap liveness
  (the held ring-buffer fd outlives an unpin, the same inode
  lesson), so the line does not claim it. The sweep test now pins
  the dead service command as absent from the whole living tree.

- **night-badas-4** — the Dragon Guard estate goes green: five red
  checks, four root causes, all fixed. (1) The eBPF tap build failed
  at the structural validation on every run since the job was
  introduced: the validator grepped the ELF section list for
  `tracepoint` — a tap shape this crate never shipped — while the
  night-improve-25 chain plants `fentry/input_event` and
  `kprobe/input_event` sections (the validator's own build step
  succeeded every time; the ~0.1 s "failure" was readelf finding no
  tracepoint section). The validation now demands the real contract:
  the maps and license sections plus a program section on
  `input_event`, each with a named failure message and the section
  dump. (2) The two supermassive E2E legs (the 5.15 floor and the
  latest kernel) died in the payload build before the micro-VM ever
  booted: the job installed only qemu + cpio, and cpal's alsa-sys
  needs `alsa.pc` via pkg-config — `libasound2-dev pkg-config` now
  rides the same apt step. (3) The workflow lint failed on
  actionlint's shellcheck SC2012 in the kernel resolver's module
  listing (`ls` piped into `tr`); the listing now comes from `find`,
  and the two yamllint comment-spacing warnings in crates-io.yml are
  cleaned with it. (4) The claims battery probe "doctor prints
  the kernel verdict" modeled the doctor's exit code as the KERNEL
  verdict's polarity and failed on every runner: the doctor's actual
  contract is the WHOLE report's health (rc 0 ⇔ "All checks passed",
  rc 1 ⇔ "Some checks failed") — on a runner with no audio device the
  kernel can honestly be "verified supported" while the report exits
  1. The probe now pins the real contract: the summary line matches
  the rc AND the kernel verdict line is present with its PASS/FAIL
  marker agreeing with the verdict string.

- **night-master-4** — the presets stopped being sample-rate-
  dependent. Every decay coefficient in the registry (the main
  envelope, the two-stage fast lane, the ambient rattle envelope) was
  applied raw per sample, so the same preset rang a different length
  per audio device: retention per second is coeff^sr, which made a
  96 kHz device decay voices twice as fast as a 44.1 kHz one. The
  headless render audit of all 24 presets at 44.1/48/96 kHz measured
  the damage — tail spread 54.1% on every single preset
  (technical 426 → 196 ms, ibm_model_m 1237 → 568 ms,
  glass_tactile 2113 → 971 ms, oceanic 1516 → 696 ms): a studio-rate
  user was hearing half of every preset's tail. `init_state` now
  renormalizes each coefficient to the device rate with the
  `c_S = c_R^(R/S)` law — the same law the release ramp (v10.2.0 N2)
  already followed — anchored at the crate's canonical 44.1 kHz
  reference (params::SAMPLE_RATE, the rate every decay sentence in
  the docs is written at). Re-measured after the fix: the spread is
  0.0% on all 24 presets (tails agree within float noise), and at
  44.1 kHz the factor is powf(1.0) = 1.0 — bit-identical to before,
  so the owner's tuning and the whole test tree are untouched. The
  audit also verified, with numbers, what needed no change: zero NaN
  across 24×3 renders, DC offset ≤ 5e-3 (-46 dBFS), the authored
  preset descriptions match their measured tails (whisper 75 ms
  "short", oceanic 1516 ms "long bass sustain", glass_tactile 2113 ms
  "almost musical"), and the 8 loudest presets riding the documented
  unity ceiling engage the designed hard-clamp compressor exactly as
  documented — no gain-structure change, the peak is the design. The
  decay-parameter doc contracts now state the 44.1 kHz authoring
  reference and the normalization law so future presets stay
  rate-honest.

- **night-hunt-1** — the 300-second idle warning spoke for a dead
  architecture. The heartbeat that fires after five minutes without
  key events read "input thread may be stuck — restart it
  (`systemctl --user restart zylaxion`)": every noun in that sentence
  is a fossil. The libinput input thread was deleted with the daemon
  (night-improve-23) — input now arrives from the kernel-side tap
  through the pinned ring buffer, and a wedged input lane cannot hide
  inside a running player (the bridge thread dies loudly: the channel
  disconnects and the render loop exits; its poll errors log their
  own warn). The advice named a systemd user unit the installer no
  longer ships, and the message contradicted its own 60-second debug
  sibling, which already admits idle is normal — a user reading or
  watching for five minutes got a restart order for a healthy player.
  The rewritten messages claim only what this seat can honestly know
  (no keys arrived — idle, or the kernel tap is not delivering) and
  route the real failure to the lanes that can distinguish the two:
  `zylaxion doctor` for the environment verdicts and
  `sudo zylaxion attach` to re-plant a detached tap. The same hunt
  caught the last stale restart instruction in the preset-resolution
  module doc, which described the deleted daemon and a user unit —
  and denied the live preset swap the control-map watcher has applied
  since the player landed. The stale-text sweep found no other
  copies: README, QA, docs and the archive changelog never quoted
  the old wording.

- **night-improve-26** — the parent side of the player wire speaks
  honestly and owns its door. The night's audit found the clap side
  already soldered (the explicit `name = "_play"` pin and its parse
  tests landed with night-improve-25), but two parent-side gaps
  remained. First, both startup-failure strings led with
  `zylaxion _play` — pointing a stranded user at a hidden internal
  verb as the primary diagnostic; they now lead with `zylaxion
  doctor` (the environment verdicts) and mention the internal verb
  only as a secondary, honest pointer to something that exists.
  Second, `zylaxion on` had no root door: root sailed past the
  parent into the player's refusal and met a spawn error instead of
  the session wording. `cmd_on` now refuses root BEFORE any path
  resolution, map open, or spawn, through the pure decision surface
  `on_root_refusal` — the exact mirror of the player-side guard,
  one wording, two doors. The wire is pinned against drift besides:
  the spawn literal becomes the `PLAYER_SPAWN_VERB` constant the
  spawn consumes, and test/commands/sound_tests.rs holds the three
  decision-surface pins (the underscore spelling, the root refusal
  carrying the do-not-use-sudo note, the non-root pass).

- **night-improve-26** — the attach cleanup owns the directory. The
  old cleanup unpinned files but never removed the pin directory:
  an attach that failed after `mkdir` left /sys/fs/bpf/zylaxion
  behind, and the next first-ever attach died with EEXIST at that
  path — on CachyOS (nested bpffs) it surfaced on the owner's live
  host (docs/KERNEL_COMPATIBILITY.md carries the entry). The one
  rmdir that did exist was a silent `let _ =`: every outcome —
  foreign entries and real failures included — vanished without a
  word, and the attach-side self-heal fired only when a pin (not
  the bare directory) was present, so a stale-EMPTY directory
  survived into the next attach. The cleanup is now classified end
  to end: `PinDirRemoval` splits the outcomes (Removed,
  AlreadyAbsent, LeftForeignEntries — ENOTEMPTY reads as
  handled-not-fatal because foreign entries are not ours to remove
  — and Unexpected, which surfaces), attach pre-clean removes the
  stale-empty directory before mkdir and refuses honestly on
  foreign entries, detach reports every outcome instead of
  swallowing it, and the failure marker the doctor reads survives
  the cleanup lanes — read, logged, then deliberately superseded.
  The detach half lives in the new teardown module (loader.rs hit
  the 600-line no-mercy cap and split the theme out); the
  classified core is pinned by four fixture tests in
  test/ebpf/pin_tests.rs.

- **night-improve-25** — the hidden player verb parses again: clap
  derives `play` from the bare `Commands::Play` variant, but every
  call site spells the verb with the underscore (sound.rs spawns
  `.arg("_play")`, both startup-error strings teach `zylaxion _play`,
  player.rs's module doc names it, README's architecture diagram shows
  it — eight references to `_play`, zero to `play`). Before the
  explicit `name = "_play"` pin the spawn argument was a verb clap
  rejects, so `zylaxion on` could never start the player — masked
  until now because the broken attach path (the tracepoint fiction,
  fixed earlier this night) sat upstream of the spawn and the
  failure never got reached. The parse pin in test/cli/ux_tests.rs
  holds both directions: the spawned spelling parses and dispatches,
  and the derived bare spelling stays an unknown subcommand.

- **night-improve-25** — the input tap returns to the plan the
  night-private research doc already approved: a passive kernel-side
  probe on the exported `input_event()` function. The
  night-improve-23 attach path targeted a tracepoint that does not
  exist in mainline Linux; the research doc's fallback claim was
  never verified against kernel source. The primary plan (fentry /
  kprobe on the exported input_event function) was correct and is
  what this revision restores. The evidence chain, for the record:
  there is no `include/trace/events/input.h` at any tag from v6.1
  through master, `TRACE_SYSTEM(input)` matches nothing in the
  tree, `drivers/input/input.c` and `evdev.c` carry zero trace
  calls, and the one patch that ever proposed the tracepoint (the
  WangYuli `input-event` series) never merged. The discovery vector
  was the night-badas-1 polarity fix: once `sudo zylaxion attach`
  could actually reach its lane, every attach on every kernel died
  at the tracepoint-id read — the loader's own error text naming a
  hook the code had invented. The four teaching surfaces that carried the
  fiction (README feature bullet + privacy claim + architecture
  diagram, SECURITY.md, the boot oneshot comment, the doctor's tap
  line) are swept with it; `grep -rn 'input_event tracepoint'`
  now returns zero production hits, and the one place the string
  may appear is the negative help pin that fails the suite if it
  ever teaches the removed wrong path again. One honest correction
  to the record: the research doc's "(5.2+) fallback" claim was
  never verified against mainline kernel source and is corrected
  here — the primary plan was always right.
- **night-badas-1** — the estate green on push and schedule, and the
  one privileged surface actually usable:
  - the `Workflow lint + codespell` lane: the release GPG step's
    `mkdir -p -m 700` split into `mkdir -p` + `chmod 700` (SC2174 —
    with `-p`, `-m` only applies to the deepest directory;
    byte-identical outcome, shellcheck-clean).
  - the `Miri` lane: `tee target/miri-log.txt` opened its output
    before cargo materialized `target/` on a cold cache, so the job
    went red with zero failing tests (143/143 interpreted clean) and
    the failure artifact never existed. A `mkdir -p target` ahead of
    the pipeline returns the exit code to cargo and makes the
    artifact contract honest. The bug was masked until
    night-improve-24 landed the eBPF bootstrap the same job needed.
  - `sudo zylaxion attach` refused root: the privilege gate was
    wired with the negated euid fact — root got "attach must run as
    root" while non-root sailed through into the loader's failure.
    The polarity is corrected to match the sibling gates, the doc
    that described the negated call as the contract is fixed, and
    `attach_requirement` gains its missing test pins (the non-root
    refusal wording, and the root-opens-the-gate polarity).
  - the Supermassive and Dependency Maintenance lanes: both were fed
    the eBPF source-build prerequisites (the canonical bootstrap
    behind the shared `ebpf/target` cache), and the daemon-era
    `libinput-dev` / `libudev-dev` packages leave with them.
  - the Release lane latent gap: the build job never had the eBPF
    prerequisites either — the first tag push after night-improve-23
    would have died in the build script's preflight (the last green
    release, v11.0.0, predates the turn by 70 commits). The same
    bootstrap pair rides the matrix now.
  - `scripts/dev/bootstrap-ebpf.sh` header comment: it still claimed
    the default stable build never needs the prerequisites; since
    night-improve-23 every git-checkout build hard-requires them, and
    the comment now says so.
- **night-improve-24** — the Dragon Guard estate is green again. All
  four red lanes diagnosed on real ground and repaired:
  - the `check` and `Miri` lanes died inside the build script's eBPF
    preflight: the ebpf feature went default in night-improve-23, so
    every git-checkout build source-builds the kernel object and
    hard-requires the dated nightly pin + bpf-linker — neither lane
    had them. Both now run `scripts/dev/bootstrap-ebpf.sh` (the
    canonical installer) behind a shared `ebpf/target` cache keyed on
    the toolchain pin, and drop the daemon-era `libinput-dev` /
    `libudev-dev` packages (only the cpal ALSA headers remain a build
    prerequisite).
  - the `Workflow lint + codespell` lane: eight codespell dictionary
    hits repaired or allow-listed (`retuned` is a false positive on
    the deliberate past tense of retune), yamllint comment-spacing
    compliance across all five workflows, and three release.yml
    shell lines back under the 120-character cap with byte-identical
    behavior.
  - the `Supply-chain CVE scan` lane: RUSTSEC-2026-0293 (ringbuf
    0.4.8 double free / use-after-free in `Consumer::skip`/`clear` on
    a panicking `Drop`). The audio bridge never calls either
    function, so the exposure was the advisory, not an exploitable
    path; ringbuf is bumped to 0.5.3 (>= the 0.5.2 fix), an
    API-compatible move for every call site.
  - `scripts/dev/bootstrap-ebpf.sh`: the python zstandard fallback
    installed the raw tar as the linker binary (the release asset is
    a zstd stream wrapping a POSIX tar; only the `tar --zstd` branch
    unpacked both layers). Reproduced on a zstd-less host; the
    fallback now untars and refuses to stage anything without ELF
    magic.
  - the miri-interpreted suite, once it finally ran, found five real
    test bugs plus one interpreter-physics mismatch, all fixed with
    the evidence in the commit: a tracepoint-id test that read /sys
    (split into the pure path-order + parser contract and the root-run
    IO shell), a pin test statx-ing live bpffs paths (fenced from the
    interpreter lane), an alignment fixture that assumed stack
    alignment by luck (bare `[u8; N]` locals carry alignment 1 — now
    `#[repr(align(8))]`, the exact law the file pins), a wall-clock
    probe (fenced), and a batch-vs-per-sample tolerance that ignored
    the interpreter's non-deterministic libm transcendentals
    (1e-10 -> 1e-4, four orders of magnitude below any real
    divergence, with the tan-on-identical-bits experiment recorded).
- **night-improve-24** — the changes job's detector now matches the
  `.github/` tree too: workflow edits are build surface (the check
  lane carries the eBPF prerequisites) and used to ship unvalidated.

### Changed

- **night-badas-6** — ci.yml's trigger is the native `paths:` filter
  and the detector job is dead. The former `changes` job spent a full
  `fetch-depth: 0` clone on every single push re-implementing — with a
  git-diff regex — what GitHub's native path filter already knows
  (the zelynic NIGHT-improve-13 deletion, landed here). The push and
  PR triggers now carry the estate-wide boost-10 spelling directly:
  `**/*.rs`, `**/*.toml`, `**/Cargo.lock`, `.cargo/**`, `ebpf/**`,
  `scripts/**`, plus the workflow's own file (the hunt-34 law); the
  check and eBPF jobs run ungated (the filter decides), the header
  carries the coverage facts, and the workflow lost the two seats that
  moved to their proper homes the same push (the lint quad to
  gate-keepers.yml — under the path-filtered shape a
  workflow-file-only change matched no glob and skipped the very
  gates that could catch it — and the CVE scan to audit.yml, whose
  weekly schedule claim is now true). A docs-only push now buys zero
  build minutes across the whole estate, with the wholesale gates the
  only lane that runs.

- **night-badas-3** — the README is a total refactor to the zelynic
  masterclass shape, and the stale claims inside it are gone with it.
  The old intro still sold the dead architecture ("transforms every
  keystroke ... using Linux's `evdev` interface" — the evdev capture
  died with the daemon in night-improve-23) and its preset demo block
  taught `zylaxion start`, a verb the CLI has never had; both now
  state the eBPF tap truth and spell `on`. The new structure follows
  the zelynic reference section for section: the "Why zylaxion?" hook
  with a claims table where every edge maps to the mechanism that
  verifies it (the claims battery's probes, the doctor's verdicts,
  the render audit's numbers), the dependency-policy and vs-
  traditional-tools tables (the class rows honestly labeled as the
  published shape of those tools, not benchmarks), the reordered
  install lanes (release first, then crates.io with the ebpf-prebuilt
  story, the one-command machine installer, then manual source), an
  honest Limitations section (root-once-per-boot, the dormant musl
  lane, one engine for every keyboard, CI has no ears — plus the
  nightly-toolchain quarantine story), the IS / will-NEVER-be
  philosophy lists, the branches table, Contributing (CLA + DCO),
  the private security-reporting pointer, the documentation shelf
  under the master index, the Test Results harness table with the
  claims battery spelled out, and the ZYLAXION-DISCLAIMER
  documentation-disclaimer block. The trademark section was rewritten
  to say what TRADEMARK.md actually says — every fork must rename and
  rebrand (the zelynic two-category fork policy does not exist here;
  the draft that claimed it was corrected against the real §4 before
  landing). Verified: all 20 linked files exist, codespell clean,
  gate-keepers fully green (the name-case rule included).

- **night-badas-2** — the supermassive deep battery joined the push
  estate and its weekly clock is retired (the owner's call, the
  zelynic NIGHT-reject-1 lineage). The workflow that deliberately sat
  off-push ("the push estate is ci.yml's job") now triggers on every
  push to main that touches the surfaces the battery can prove or
  break, spelled the zelynic boost-10 way: the shared surface globs
  (`**/*.rs`, `**/*.toml`, `**/Cargo.lock`, `.cargo/**`, `ebpf/**`,
  `scripts/**`) plus the workflow's own file — a workflow that can
  change its own contract owes itself a run. `ebpf/**` rides the
  shared spelling because the tap source is this repo's core kernel
  surface and every battery leg source-builds the object; a
  docs-only commit matches nothing, so the expensive KVM legs never
  buy a typo in the README. `workflow_dispatch` stays for the
  on-demand deep run. The concurrency group moves to the zelynic
  spelling (`${{ github.workflow }}-${{ github.ref }}`), so the
  group name rides the Dragon Guard family name instead of a private
  prefix. Estate-wide name audit against the zelynic reference: all
  six zylaxion workflow titles were already byte-identical to their
  zelynic counterparts (`Dragon Guard - CI / Supermassive / Miri /
  Release / Dependency Maintenance / crates.io publish`) — the one
  stale doc was docs/RULES.md, which still mandated the pre-lineage
  `"Maintenance deps weekly"` title and a prose CI filter; both now
  state the Dragon Guard family law and the shared glob spelling.

- **night-improve-25** — the attach chain is fentry -> kprobe ->
  kprobe-alt, three steps, no tracepoint lane at all. The tap runs
  as two programs over one body in the object (`fentry/input_event`,
  `kprobe/input_event`; the alternate symbol is an attach-time
  parameter on the same kprobe program), the argument extraction
  lives in one shim both crates compile (`src/ebpf/args.rs`, the
  userspace crate owns the file, the ebpf crate includes it via
  `#[path]` — one source of truth, tested where tests can run).
  The loader walks the chain and records the winning step in the
  control map's new TAP_KIND slot; `status` and the doctor report
  it ("tap: attached via fentry:input_event"), and a failed attach
  is a classified error that cleans every pin before returning —
  never a half-attached state. Attach on a complete pin set is now
  the success shape "already attached — nothing to do" (the
  double-attach idempotency contract). The capability probe
  pre-verifies the same chain from /sys facts (BTF token search,
  kprobe blacklist) and renders one of four canonical verdict
  strings the doctor prints verbatim; the doctor's kernel section
  also lost its [2/5]-among-[x/4] numbering bug.
- **night-improve-24** — the CLI surface revision, three owner
  verdicts on the flag grammar:
  - `--live` dies totally. The 2-second alternate-screen refresh
    loop was the wrong shape for a status surface — a signal
    handler, a cursor hider, and a terminal restore protocol
    attached to what should be a static read. Six surfaces carried
    the flag (the Cli field, the dispatch branch, the 52-line live
    loop, the top-level rescue table, the help reference, the
    README usage line); all six are cleaned, and `zylaxion --live`
    now answers with the honest unknown-argument error, exit 2.
  - `stats` and `status` are one verb: `zylaxion status
    [--verbose]`. The verbose flag appends the kernel-side typing
    telemetry (the merged stats surface, the zelynic `-v`
    vocabulary) to the one-screen truth — a static print-once deep
    read, never a live refresh. The telemetry renderer keeps its own
    module per the 600-LOC cap, and a section of a delivered report
    warns where the standalone verb hard-exited (the map was the
    verb's whole purpose then; as a section it is a gap to name).
    The stale-teaching pin is new law: the reference must not teach
    a dead verb or a dead flag, and the typo-rescue test token
    moved from the merged `startt` (a stats typo, now singular-tip)
    to `presets` (rescues both `preset` and `list-presets`, keeping
    the plural-engine contract).
  - `preset --name <NAME>` becomes `preset --switch <NAME>` (short
    `-n` becomes `-s`): the verb switches, the flag names the
    action, not the value's type. The rename hunt also found the
    curated help teaching a dead example — `tpt` was never in the
    registry (the author had reached for the TPT waveshaping
    module's name); every teaching surface now says `--switch
    topre`, which smoke-runs through the registry into the honest
    tap-not-attached verdict instead of a not-found error.

### Added

- **night-badas-5** — the Dragon Guard estate gains the two zelynic
  reference lanes it was missing, and the E2E legs take the reference
  naming. `Dragon Guard - Gate-keepers` (gate-keepers.yml) runs the
  wholesale non-code gate on EVERY push and PR, unfiltered: the nine
  gate-keepers.sh sections (permissions, SPDX headers, the Rust and
  scripts LOC caps, language discipline, the emoji sweep, the actions
  pins health, release parity, the name-case rule) plus the workflow
  lint quad (actionlint 1.7.7, yamllint 1.38.0, codespell 2.4.3,
  pinned). The doctrine is the zelynic NIGHT-improve-13 law: a
  docs-only change matches nothing in the path-filtered build estate,
  and a docs-only change is exactly the class of commit that can break
  the gates that police docs — so the wholesale lane never sleeps, at
  zero build minutes (bash, git, python3 and four pinned lint tools;
  no Rust toolchain, no compile). `Dragon Guard - Security Audit`
  (audit.yml) takes the cargo-audit scan out of ci.yml into its own
  scanner workflow under the zelynic NIGHT-improve-11 scanner rule —
  a scanner carries the surface it scans (`**/*.toml`,
  `**/Cargo.lock`, its own file) plus the weekly Monday 07:00 UTC
  advisory-DB clock; the scan is now actually weekly, which the old
  ci.yml job only claimed to be (its workflow had no schedule
  trigger). The supermassive E2E legs ride the zelynic low/best specs
  naming: `supermassive test - low specs (the 5.15 documented floor)`
  and `supermassive test - best specs (the archive's head)` — no musl
  twins, the musl lane being the documented dormant lane.

- **night-master-1** — the claims battery: the
  extraordinary claims get their own independent, statically-verifiable
  proof lane (`scripts/supermassive/sm_static.py`), wired into both
  supermassive lanes and given its own rootless CI job. The battery
  proves, with numbers and bytes rather than adjectives:
  - **pure math** — beyond the existing RIFF/WAVE scan, the binary's
    ELF64 DT_NEEDED table is parsed by a hand-rolled stdlib parser (no
    readelf/ldd dependency — the micro-VM guest has neither) and must
    link zero audio decoders: without sndfile/avcodec/mpg123/vorbis/
    FLAC/opus and their kin in the process image, a sample physically
    cannot be played — synthesis is the only path the binary owns. The
    positive control cross-checks `list-presets` against the compiled
    registry source: the binary declares exactly the 24 authored
    presets, byte-for-byte, no drift.
  - **eBPF, embedded** — the binary is scanned for ELF magic with
    e_machine 247: a real BPF object ships inside the image, and the
    `input_event` target string rides with it (the fentry/kprobe chain
    the tap attaches through); `ebpf-prebuilt/`'s staged object is
    verified to be the same species and to carry zero audio magic.
    Against a dormant binary the probe reports an honest SKIP; the
    full lane (which always holds the release shape) makes absence
    fatal.
  - **no daemon, no bloat config** — the binary carries zero
    daemon-era strings: no config.toml, no pidfile, no socket, no
    libinput, and — the night-hunt-1 regression guard — no stale
    `systemctl --user restart` advice; Cargo.lock is swept
    transitively for the whole deleted stack (toml, notify, daemonize,
    dbus/zbus, libinput, the xdg/directories config families): 135
    locked crates, zero hits. The pin surface
    (`/sys/fs/bpf/zylaxion`) remains the only state the architecture
    owns.
  The engine's `--self-test` lane and its docstring now name the
  claims battery, and `.github/workflows/supermassive.yml` grows the
  `claims` job: the exact release shape built with the same cache +
  bootstrap pair as the release-shape job, the rootless battery run
  against it, the MASS-RESULT ledger relayed into the step summary.
  The battery is pure stdlib on purpose — the same code runs rootless
  on a runner, inside the KVM guest, and on the owner's bench.

- **night-master-3** — the supermassive E2E: the whole zero-to-hero
  chain on the KVM micro-VM floor, the zelynic lineage's crown job
  ported to zylaxion's claims. The engine
  (`scripts/supermassive/supermassive-test.py` plus the sm_* module
  family and the bash wrapper) drives two lanes: `--self-test`, the
  rootless lane (the CLI/UX battery — identity, discovery, the fatal
  input matrix with exit-code pins, the tap-less doors, the root-door
  polarity — plus the pure-math proof: zero RIFF/WAVE bytes in the
  binary, zero audio assets in the tree; and the zero-config proof:
  a pristine HOME/XDG run writes nothing anywhere), and `--full`, the
  root lane the guest init calls: environment probes, the tap
  lifecycle (attach with the pin handover to a real user, the
  complete pin layout, the live re-attach refusal, the
  foreign-entry-keeping detach, the idempotent re-detach, five rapid
  attach/detach cycles, the zero-residue proof), and the crown — the
  real-usage chain: a user with no input group and no /dev/input
  access turns the sound on, a uinput virtual keyboard types through
  the kernel's own input path, `status --verbose` counts the presses
  the tap accumulated kernel-side, the PCM state under /proc/asound
  witnesses the synthesizer rendering real frames, live preset and
  volume switches ride the pinned maps as the unprivileged user, `off`
  self-exits the player to a zero-process state, and the detached
  `on` closes the loop at the tap-less door. Every probe lands on one
  ledger that prints a human row and the MASS-RESULT sentinel, one
  final MASS-VERDICT line is the CI relay. `scripts/ci/supermassive-init.sh`
  is the guest's PID 1 (the zelynic kernel-floor contract: the mounts,
  the staged module chain from the guest kernel's own debs —
  snd-dummy is the PCM witness's card, uinput the injector's kernel
  half — the install step landing the payload at /usr/bin the way
  install-on-my-machine.sh does, the engine, the isa-debug-exit).
  `.github/workflows/supermassive.yml` grows the e2e-vm job: the
  release-shape payload built on the runner, the guest kernel
  resolved per leg (the documented 5.15 floor from jammy's pockets,
  the newest kernel the runner's own distro serves), an
  ubuntu:24.04 initramfs rootfs, and a dynamic envelope (every core,
  three quarters of the RAM) — two legs, one battery, the verdict
  grepped off the serial console. The self-test lane ran green in
  the build sandbox (26 probes, 1 honest skip); the VM legs ride CI.

- **night-revert-1** — the crates.io publish lane, mature CI and all.
  The owner's verdict on night-simple-1 landed plainly: removing the
  registry lane was a mistake — crates.io is a fully supported
  distribution channel, and the zelynic family already runs the
  mature reference CI for it. The reversal restores everything the
  removal touched (the `documentation`, `keywords` and `categories`
  manifest fields, the `registry-prebuilt` lane naming in
  build/ebpf.rs with its `cargo install zylaxion` panic remedy, the
  registry-tarball narrative in build.rs, loader.rs and
  bootstrap-ebpf.sh) and then grows what the tree never had: a
  `v*`-tag-triggered `Dragon Guard - crates.io publish` workflow —
  the commit+tag collision gate (scripts/release/wait-for-ci.sh,
  ported from the zelynic reference: it serializes the publish behind
  the ci.yml push-run on the exact tagged SHA, with the infra-failure
  carve-out that buys automatic re-runs for GitHub-side faults and
  never mistakes them for a code verdict), the tag/version match
  check, the CRATES_IO_TOKEN presence check, the already-published
  idempotency probe (a re-pushed tag skips instead of failing), and
  the `--locked` upload whose verification build exercises exactly
  the registry-prebuilt lane a `cargo install zylaxion` consumer
  rides (the packaged tree carries no ebpf/ workspace, so build.rs
  stages the maintainer-built objects from ebpf-prebuilt/ — no
  nightly anywhere near the user).

- **night-improve-26** — the kernel compatibility record:
  docs/KERNEL_COMPATIBILITY.md. The kernel floor the tap requires
  (5.15, with the honest doctor verdict either way) plus one entry
  per distro layout the tap actually meets, each carrying its
  evidence — opened with the CachyOS nested-bpffs case: the layout
  (`findmnt -t bpf` shows bpf-on-bpf), the symptom (the first-ever
  attach's EEXIST at /sys/fs/bpf/zylaxion), the classified-cleanup
  fix, and the provenance chain from the live 6.18.50 host (the
  EEXIST, the detach clearing the leftover, the clean attach,
  `bpftool prog show` reporting `prog_type tracing` on the BTF id
  of `input_event`). A resolved entry is RESOLVED — not worked
  around: the fix lives in the code, so nobody re-litigates it as
  a zylaxion bug later. Indexed from docs/README.md.

- **night-master-2** — the one-command machine installer,
  `install-on-my-machine.sh` at the repo root. Linux only, no flags:
  it reads the CPU's x86-64 microarchitecture level from /proc/cpuinfo
  (x86-64-v4 when the full AVX-512 set is present, x86-64-v3 for the
  AVX2/FMA/BMI class, baseline otherwise), builds the matching shape
  through the parity-checked cargo aliases (`pro-linux-amd64-v4-gnu`,
  `pro-linux-amd64-v3-gnu`, plain `--release` fallback for baseline or
  non-amd64 hosts), then installs the binary to `/usr/bin/zylaxion`
  and the boot oneshot to `/etc/systemd/system/zylaxion-attach.service`.
  The same commit collapses `scripts/package/install.sh` to the
  system-only posture — before: `--user` (default, `~/.local/bin`, no
  unit) versus `--system` (`/usr/bin` plus the unit); after: one
  posture, `/usr/bin` plus the unit, no flags. Both installers clean a
  stale `~/.local/bin/zylaxion` first so nothing shadows the system
  binary. `scripts/package/uninstall.sh` keeps its user-path sweep as
  legacy cleanup for installs made before this change, and README plus
  docs/RULES.md describe the new posture (the release-binary download
  example now lands `/usr/bin` too).

- **night-improve-25** — the Pro mode section on the one help
  reference (the zelynic NIGHT-improve-45 lineage): every hidden and
  advanced spelling documented COMPLETELY, grouped by the lane that
  owns it — the three short aliases (`-s, --switch <NAME>`,
  `-p, --percent <0-100>`, `-v, --verbose`) with their runnable
  examples (the short spellings are new to the surface; the Run
  section keeps the long ones, the no-duplicate law), the four
  environment spellings of the no-config law (`ZYLAXION_PRESET`,
  `ZYLAXION_VOLUME` with its linear-scale warning — 5.5 laptop
  speakers, 1.5 headphones, a different unit than the percent lane —
  `NO_COLOR=1`, `RUST_LOG` with the log lane's split defaults), and
  the one hidden verb (`zylaxion _play`, the internal stateless
  player, with the foreground-debug teaching its own error strings
  already hand users). One computed description column across every
  group and its continuations (the hunt-35 geometry law, adapted:
  the column derives from the estate's longest spelling and cannot
  drift per row); tier law holds — flags and the verb synopsis grey,
  environment rows default prose (an environment variable is not a
  flag, the hunt-39 boundary), examples green. The drift pin in
  test/commands/help_tests.rs fails the suite if any spelling silently
  thins back to hidden, and its negative arm fails it if the bare
  `play` spelling is ever taught as a verb. README's usage section
  gains the pointer paragraph; the help demo screenshot refresh
  follows at the next owner-host capture session.
- **night-improve-25** — the classified attach failure surface:
  the `AttachError` taxonomy (nine locked variants —
  FentryUnavailable, KprobeBlacklisted, SymbolMissing,
  VerifierRejected, PermissionDenied, BpffsUnavailable, PinFailed,
  LockdownActive, Unknown), pure errno classifiers pinned by the
  test matrix; the failure marker, a one-entry array map planted
  on bpffs by a failed attach carrying the variant's stable code,
  which the doctor reads back to name the last failure after the
  process is gone; the negative help pin against the tracepoint
  fiction's teaching string (the drift gate the Fixed entry
  names); and the probe's four
  canonical input-tap verdict strings. The prebuilt-object
  manifest's tree-hash recipe is documented and automated
  (`scripts/dev/regenerate-ebpf-prebuilt.sh`) — the value
  committed by night-improve-23 was generated by an unrecorded
  command and could not be reproduced from history.
- **night-improve-24** — the kernel-side CI lane: `eBPF tap build`
  proves the detached ebpf/ workspace standalone on its own dated
  nightly — `cargo fmt --check` inside ebpf/, the locked
  `bpfel-unknown-none` release build with `-Z build-std=core` through
  bpf-linker, and ELF structural validation of the object (real ELF
  magic; the tracepoint, maps and license sections aya's loader
  demands). No system packages: aya-ebpf is pure Rust. The check lane
  remains the embedding half's proof; this lane is the kernel half's.

### Removed

- **night-improve-23** — the daemon dies. The entire POSIX daemonization
  stack is deleted: fork/setsid with the init-sync pipe, the PID file
  (with its /proc/exe identity forensics), the Unix-domain-socket IPC
  layer (the JSON protocol, the poll-thread hardening, the umask dance),
  the flock instance lock, and the libinput seat capture (the
  `input` crate with it, plus the `input` group requirement). The two
  libinput-era examples (listen_keys, zylaxion_live) retire with their
  subject. serde and serde_json leave the dependency table — there is
  no protocol left to serialize. Eight of the eleven v10.2.0 audit
  findings (B4, B6, B7, B9, B10, B17, S1, S2, P7) were daemon-induced;
  those bug classes are structurally impossible now.

### Added

- **night-improve-23** — the daemonless eBPF control plane, the world
  first: a keyboard-sound tool whose input tap lives in the kernel, whose
  state store is pinned BPF maps, and whose player is a stateless,
  own-nothing process.
  - `ebpf/` — the pure-Rust BPF crate (aya-ebpf 0.2.1, detached
    workspace, dated nightly pin, repo-local bpfel target spec with
    atomic-cas): one tracepoint program (`zylaxion-tap`) on
    `input:input_event` that gates against pinned maps and publishes
    press/release records to a ring buffer. Autorepeat and mouse
    buttons filter in the kernel (documented deltas).
  - `src/ebpf/` — the userspace loader: `attach` (load, raw-syscall
    link pin, control-plane init, pin everything, chown to the sudo
    user), `detach` (unpin everything — afterwards NOTHING of zylaxion
    exists in the kernel), and the aligned embedding (the zelynic
    NIGHT-hunt-30 AlignedElf lesson).
  - build.rs — three object lanes: source-built (nested nightly
    cross-compile with the prerequisite preflight, RUSTFLAGS poison
    strip, v3 force, structural ELF validation, self-heal),
    registry-prebuilt (ebpf-prebuilt/ + provenance manifest), and
    dormant (`--no-default-features` builds a binary whose eBPF
    surfaces answer with the honest refusal).
  - `src/commands/sound.rs` — the CLI verbs: `on` (write the control
    plane, spawn the player), `off` (clear the gate — the player
    self-exits within 100 ms, zero processes remain), `preset` /
    `volume` (live map writes), `stats` (kernel-side per-key telemetry
    accumulated as BPF_ATOMIC fetch-adds at zero userspace cost),
    `status` (kernel verdict + tap residency + player state).
  - `src/commands/player.rs` — the hidden `_play` internal verb: the
    stateless player that reads every byte of state from the pinned
    maps, registers its pid in the control map (the pidfile lives in
    the kernel now), drains the ring buffer through an epoll bridge,
    and applies preset/volume changes live (the ArcSwap model swap and
    the new atomic volume cell in the voice pool).
  - `src/session/kernel.rs` — the kernel capability probe: release
    parsing, bpffs mount check, BTF presence, tracepoint visibility,
    lockdown mode, and the canonical verdicts against the 5.15 owner
    minimum ("verified supported" / "verified unsupported") wired into
    the doctor and the attach gate.
  - assets/zylaxion-attach.service — the boot ONESHOT (Type=oneshot,
    not a daemon) that plants the tap once per boot; bpffs pins do not
    survive a reboot, the oneshot replants them.
  - scripts/dev/bootstrap-ebpf.sh — the host bootstrap for developing
    the tap (dated nightly + the pinned bpf-linker prebuilt).
  - packaging — install.sh/uninstall.sh teach the oneshot posture and
    sweep the kernel side (best-effort `detach`) on removal.

### Changed

- **night-improve-23** — the CLI surface speaks the daemonless world:
  `start`/`daemon`/`stop` are gone; `on`/`off`/`preset`/`volume`/
  `stats`/`status` are one-map-write verbs that live under 5 ms. The
  doctor reports the kernel/eBPF verdict instead of the input group
  (the group died with the seat capture — the passive tap needs no
  device permissions). The volume retune rides a new atomic cell in
  the voice pool (`set_master_volume` takes `&self` now, wired through
  the orchestrator's `volume_factor` handle). nix trims to
  signal/process/user/poll; libc survives solely for the raw
  BPF/perf syscall lane in src/ebpf/bpf_syscall.rs (aya's typed
  TracePointLink wraps a pub(crate) inner, so its link cannot be
  pinned through the public API — the zelynic bpf_syscall precedent).

### Removed


- **night-improve-22** — the no-config law. `config.toml` (1672 lines)
  and its entire support stack are deleted: the session search-path
  module (src/session/config/), the TOML parse/validate surface, the
  mtime config-watcher thread (a 1-second filesystem poller), the
  `testconf` subcommand, the per-key `[[keys]]` override machinery
  (KeyOverride, the Override* field-patch structs, ProfileWithOverrides,
  MechanicalClick::with_overrides), the MasterParams [master]-table
  carrier, and the `toml` dependency (the lock graph sheds the
  toml/toml_edit/toml_write/serde_spanned branch; serde survives solely
  for the daemon IPC protocol). Owner's verdict: hard to maintenance,
  low gains investment, absurd for keyboard sound.

### Added

- **night-improve-22** — the masterclass replacement, the compiled
  preset registry. All 24 acoustic presets are now compile-time Rust
  data in src/profiles/registry.rs, transcribed byte-for-byte from the
  retired config.toml and pinned in-range by a new test tree (each
  value must survive validate_and_clamp with zero drift — the old
  testconf guarantee, enforced at test time on typed data). Preset
  selection is the Unix configuration surface: `--preset <name>` on
  the CLI > `ZYLAXION_PRESET` in the environment > the compiled
  default (`technical`, unchanged as the known-good fallback). The
  master output volume follows the same law via `ZYLAXION_VOLUME`
  (default 5.5; invalid values are hard errors — the no-silent-
  fallback contract survives). A preset is chosen once at process
  start; switching is a daemon restart — the honest lifecycle for a
  sound switcher. `list-presets` renders the catalog with one-line
  descriptions; unknown names keep the GNU-shaped error with the
  did-you-mean tip; the systemd unit gains a commented
  `Environment=` preset pin. install.sh ships two artifacts instead
  of three; uninstall.sh cleans legacy config-era directories.
  Net tree delta: about 900 lines deleted, 6 dependencies shed.
  Suite: 154 tests green (five consecutive runs), clippy
  --all-targets -D warnings clean, version untouched at 11.0.0.

### Changed

- **night-improve-21** (39586b4): the cosmic dragon unification — the
  six-crate workspace (zactrix-engine, zactrix-profiles, zylaxion-core,
  zylaxion-input, zylaxion-output, zylaxion) becomes ONE package at the
  repo root, the cosmic dragon engine and architecture. The former
  crate boundaries survive as module boundaries: src/engine/ (the
  voice pool), src/profiles/ (the acoustic model), src/core/ (the
  Orchestrator spine, the error contract split into src/core/error/
  under the no-mercy 600-LOC cap), src/input/ (libinput capture),
  src/audio/ (the cpal sink and the SPSC ring bridge), and the shell
  modules (cli, commands, daemon, info, output, session) unchanged.
  The Pattern-C test tree consolidated under the root test/ with every
  #[path] wiring remapped; the five vetted examples/ targets moved
  with module includes and keep their autoexamples-ON status. The
  dependency table is the exact union of the six former manifests,
  every version untouched (11.0.0 lineage, owner-decided bumps);
  cross-crate imports rewired to crate:: paths (the bare `input`
  extern carries a leading :: so the input module and the libinput
  binding never collide). check-loc.sh retires the per-crate loop
  with the workspace; the single-file policy now has one subject. Dead
  re-export bridges retired; unwired API-complete items carry scoped
  allow/expect markers with night-improve-21 reasons. Live docs
  refreshed tree-wide (README, RULES, GLOSSARY, BRANDING,
  CONTRIBUTING, QA, SECURITY, NOTICE, config.toml, release.yml); the
  frozen historical records stay untouched.

- **night-improve-20** (bb23bfb): the lowercase law enforced — the
  zelynic NIGHT-dinner-22 lineage, ported whole. New
  `scripts/gates/check-name-case.py` (gate-keepers section 9) scans
  EVERY tracked file and every tracked path (git ls-files, the .cargo/
  and .github/ hidden trees included, nothing excluded) and fails on
  any casing outside the two legal families: lowercase, and the
  identifier family (ZYLAXION_* env vars and build stamps, plus the
  all-caps banner titles heading the scripts/ gate files). The tree
  re-cased: 44 wrong-case occurrences across 23 files — README, RULES,
  BRANDING, the v6.0.0-era frozen records included (the law excludes
  nothing), the three crate descriptions, the systemd unit
  description, and the instance-lock error string (sentence-start
  lowercase is the law). docs/BRANDING.md grew the full Name Usage
  codification (correct form table, identifier-family rule, incorrect
  forms, the machine-enforcement pointer). 92 files, 671 name tokens,
  0 violations.

- **night-improve-19** (83ea734): the UX bridge — every fatal parse
  error now renders through one authority: brand-styled clap render
  through the shared capability gate (one color law), the
  case-insensitive typo rescue behind clap's own engine, exactly one
  canonical "For more information, try '--help'." footer (clap cannot
  append it — zylaxion's --help is a parsed field per the single-tier
  law), exit 2. The rescue ladder: clap's tip stands; then the
  top-level authority table (help/V/check-update/live typed at
  subcommand position tip the exact top-level spelling); then the
  case-insensitive Jaro fallback over the FAILING command's flag pool
  — argv walks to the subcommand the user is actually in, so
  `zylaxion start --PRESET` rescues `--preset` where the reference's
  root-only pool would stay silent. New `cli/ux.rs` + `cli/suggestion.rs`
  (Levenshtein value matcher, both sides case-folded for the mixed-case
  preset vocabulary — `cherymx` tips `cherryMX` — and the Jaro flag
  matcher); the two duplicated preset-not-found sites deduplicated into
  one constructor carrying the did-you-mean tip. Live-proven on all
  five surfaces; 6 bridge pins, 7 engine pins, 2 config pins.

- **night-improve-18** (4deabb2): the no-mercy era — the zelynic
  structure discipline completed. The LOC gate law rewritten: 600
  lines for every tracked .rs anywhere in the tree, NO marker (the
  `// LOC_EXEMPT:` debt lane retired), over the cap means SPLIT the
  same hour; beside the cap the gate enforces the layout law (every
  crate's src/ root holds exactly its entry file, main.rs / lib.rs,
  everything else in dir/mod.rs subsystem dirs). The Pattern C test
  tree: every *.rs test file lives under its crate's test/ directory
  (19 files, #[path]-wired, one theme per file) — module positions
  unchanged so super::* still resolves, 150 tests, the exact
  pre-move count. The six-marker debt ledger is PAID (max file 587):
  zactrix-profiles/src/lib.rs (1641) into params/, model/, profile/,
  overrides/ + a wiring-only lib.rs with crate-root re-exports;
  mechanical.rs (1337) into mechanical/{mod,render}.rs; config.rs
  (980) into config/{mod,paths}.rs; zylaxion-core/lib.rs (981) to 587;
  zactrix-engine pool.rs (918) to 297 + voice/ dir; daemon.rs (679)
  into daemon/{mod,watcher}.rs. Docs refreshed (RULES.md's stale
  800-LOC/2000-LOC claims replaced with the live law, QA.md Q4, the
  glossary marker entry retired, MAINTENANCE ledger 1 paid).

- **night-improve-17** (58331f1): the masterclass README — the zelynic
  consistency pass. Stability section: the Stable API contract (from
  v11.0.0, the CLI surface frozen — commands, flags, output format)
  plus the release-channels law (dev/nightly/alpha/beta/rc, CI rejects
  any other suffix). Support section: Ko-fi plus the crypto-donations
  lane with the three owner-verified receive addresses and the
  network-mismatch warning. Commercial Licensing section: the ladder
  at the owner's prices — Business $2,199/year (individual businesses
  and small teams), Company $9,199/year (companies and enterprise, or
  redistribution rights); Personal free, Individual holds at
  $99/year — with the rationale (a body of work whose value increases
  year by year; the price tracks the value; grandfathering protects
  earlier buyers) and the unauthorized-use warning in the owner's own
  wording: stealing, illegal forking, or building closed-source
  commercial products without first contacting the owner
  (rezky_nightky / oxyzenQ) and paying the license is the mark of the
  worst kind of human — a rotten one; the honest paths are exactly
  two. COMMERCIAL_LICENSE.md re-priced with the three owner-verified
  QR codes (assets/qr/, the same verified set) beside their payment
  addresses.

- **night-improve-16** (9c61e03): the privilege guard and the root-usage
  audit — the zelynic NIGHT-hunt-11 contract lands verbatim:
  `--check-update` under euid 0 refuses with the "do not use sudo" verdict
  and a re-run-without-sudo tip BEFORE any network I/O (exit 1). The total
  audit (the verdict table lives in the new module's docs): `start` /
  `daemon` refuse too, before the instance lock and before the fork —
  acquiring the lock as root IS the pollution event (root-owned
  lock/socket/PID files inside the user's runtime dir break the next
  user-mode run), and a root daemon grabs input system-wide in a session
  no user desktop shares. `doctor` stays reachable but warns its verdicts
  describe root's session. `stop` / `status` deliberately unguarded (the
  rescue path). The new `session::privilege` module (after the
  night-improve-14 folders) carries pure, unit-pinned refusal wordings
  (4 drift-pin tests) and `euid_is_root()` via nix.

- **night-improve-15** (8c87d18): the single help reference and the
  verbose verdict — the owner's suspicion audited and confirmed:
  `-v/--verbose` was a gimmick (clap field parsed and never consumed, the
  real work an argv peek setting RUST_LOG=debug through an unsafe
  set_var, and only 3 debug!/trace! sites in the whole engine), so it is
  removed, not imitated; `cmd_start` logs at info directly and RUST_LOG
  stays the power-user door. The help surface takes the zelynic
  single-tier law: clap's auto help and `help` subcommand disabled, one
  curated end-to-end reference (purple group headings, grey synopses and
  flag spellings, green annotated example pairs) dispatched from a real
  `-h/--help` field; subcommand-level `--help` is now an
  unknown-argument error (exit 2) and `start --check-update` no longer
  hijacks into an update check. Three drift-pin tests hold the reference
  to the command surface.

- **night-improve-14** (5f6e40a): the zelynic foundation shape — src/
  root holds exactly one file (`main.rs`, bootstrap + dispatch; the
  audit found ten loose files there). Every concern moved to its folder:
  `cli/` (Cli + Commands + version report + clap styles), `output/`
  (the color/lane system, the former error_format.rs), `info/` (build
  facts + the Hinnant clock), `session/` (config, instance lock,
  pathguard, privilege, signals — the session contract); `commands/` and
  `daemon/` unchanged. About 94 module-path references rewritten, the
  `include_str!` manifest depth re-pinned, and the docs (QA.md,
  BRANDING.md) re-pointed at the new homes.

- **night-improve-12** (the mature-infra depth audit, five landing
  commits): the zelynic estate ported and adapted —
  - **12a (06b0ea6)**: the dual-license estate — COMMERCIAL_LICENSE.md
    (the four-tier ladder at the owner's current prices, the
    owner-verified crypto addresses), NOTICE, SECURITY.md (the
    input-data discipline: no key content persists, no network in the
    audio path, a 0o600 IPC socket speaking only documented verbs),
    CLA.md, CONTRIBUTING.md, and the QA record seeded with
    session-verified facts.
  - **12b (c10e9c1)**: the gate-keepers — six gates under scripts/gates/
    (check-loc 600-line law with the honest LOC_EXEMPT debt ledger,
    check-scripts-loc 1000-line cap, check-permissions the exact
    644/755 contract with shebang parity, check-headers, the
    check-language English-only sweep with the NON_LATIN_FIXTURE
    marker, the inline emoji sweep) plus gate-keepers.sh, every section
    a hard gate. The cleanups the gates demanded: 16 files gained the
    license header, the doctor switched to word verdicts (PASS:/FAIL:),
    the ohm unit ASCII-ized, the OS line added to the pre-existing
    scripts. The permission gate proved itself on run one: the umask-002
    worktree drift across 70+ files caught and --fix restored.
  - **12c (fd585ef)**: the arch-baseline release lane — Dragon Guard -
    Release with the channel/version contracts, the x86-64-v3/v4 gnu
    matrix, embedded-label verification (v3 executed, v4 byte-grepped),
    the flat tarball invariant, three checksum families (SHA-512,
    BLAKE2b-512, SHAKE256 quantum-resistant), the GPG detached-
    signature lane with passphrase confinement, the dist/ inventory
    tripwire; the pro-linux-amd64-v3-gnu / v4-gnu aliases + profiles
    with live-proofed local builds, and the release-parity gate
    (section 8). The musl legs are a documented dormant lane with the
    session's empirical evidence: static musl alsa-lib proven buildable
    end to end, the real blocker libudev-sys/libinput, unlock paths
    recorded for the owner's call.
  - **12d (ee851c8)**: the miri UB lane (Dragon Guard - Miri — the
    workspace suite under the nightly interpreter, weekly Sunday plus
    path filters) and the family rename — every workflow now carries
    the Dragon Guard name.
  - **12e (1fd74f5)**: the docs structure — the map (docs/README.md),
    the glossary (docs/GLOSSARY.md), the maintainer handbook
    (docs/MAINTENANCE.md).

- **night-improve-13** (0fd7cc4): the Hinnant clock and the zelynic
  version-report contract — env_logger stripped to `auto-color` (its
  `humantime` feature has mapped to dep:jiff since 0.11.8, and the
  default regex filter chain went with it): eight crates left the lock
  outright (jiff ×3, defmt ×3, thiserror ×2) plus the regex tree, and
  zylaxion now carries no time crate and no regex crate anywhere. The
  wall-clock needs answer through Howard Hinnant's civil_from_days
  instead: the new clock.rs renders the daemon log stamps (same
  millisecond UTC shape, journal greps keep their contract), build.rs
  stamps `ZYLAXION_BUILD_TIME` plus the rustc/profile/opt-level facts,
  and the new build_info lane feeds the version report and the doctor.
  `-V`/`--version` now speaks the zelynic report shape — brand header
  (purple on a TTY via the new stdout lanes), `Build:` /
  `Build-time:` / `Copyright:` / `License:` / `Source:` — with one
  body shared between the first-arg intercept and clap's own path; the
  doctor leads with the `[1/4] Build facts` block (Version, Commit,
  Variant, Built, Rustc, Profile with the manifest drift-guard test).

- **night-improve-11**: cargo aliases land in the zelynic usage shape —
  `.cargo/config.toml` (now tracked; the local-only ignore rule retired)
  carries `cargo pro-native-gnu` (host-CPU native build via its own profile)
  and `cargo pro-linux-amd64-gnu` (the exact release workflow contract).
  Honest deltas documented in place: no musl blocks (the ALSA constraint)
  and no build-level rustflags (release already pins codegen-units).

- **night-improve-10**: masterclass package data — the workspace author row
  adopts the zelynic obfuscated-contact format, and all six crates carry
  explicit auto-discovery controls (a stray tests/, benches/ or examples/
  directory can never silently become an unvetted target; the four crates
  with real examples/ keep that discovery ON deliberately).

- **night-improve-9**: `version-to.sh` inherits the zelynic abilities — a
  changelog release ledger (a bare version line under `## [Released]`,
  newest first, probed honestly), a sibling-manifest bump lane for any
  future own-version crate, and a six-member Cargo.lock sync (cargo
  update --workspace --offline, verified per member, third-party deps
  frozen). Pre-release versions validate now.

- **night-improve-8**: the actions-pin health gate — all eight workflow
  pins moved from floating tags to release-commit SHA pins with version
  tokens (the same commits the zelynic estate runs), and
  `scripts/gates/check-actions-pins.sh` keeps them current: modes
  off|warn|strict|auto, content-hash cache with TTL, honest skips, MAJOR
  moves never auto-healed, guarded apply.

- **night-improve-7**: the Supermassive deep battery — weekly plus on
  demand, two legs on the pinned toolchain: the full test battery (all
  targets, all features) with the docs build warnings-denied, and the
  release shape proof (the night-improve-11 alias plus the binary's
  hardware-free surfaces). The header states the physics honestly: no
  audio or input device in CI, no claims about real ALSA timing or
  libinput event flow.

- **night-improve-6**: the labeled color lanes — the depth audit of every
  error/failed/unknown/typo path. `error_format` becomes the tier module
  (bold red error lane, bold yellow warning lane, calm grey passive
  suggestions, status green runnable tips, brand purple headers) behind
  one capability gate (TTY + NO_COLOR + CLICOLOR), broken-pipe-safe, with
  the mono prefix byte-identical to the grep-able historical shape. The
  stray hand-rolled error prints in daemon/mod.rs, update.rs and
  instance_lock.rs now ride the labeled lane, and BRANDING.md documents
  the palette.

- **night-improve-3**: the README grows a Demo section in the zelynic
  shape — the brand-styled `zylaxion -h` output rendered as
  `assets/zylaxion-help-demo.png` inside the round-border wrapper
  (border-radius 24px + soft shadow, purple-family branding). The
  asset is an honest capture: the image is typeset from the actual
  binary's stdout (color escape stream parsed verbatim), not a mock —
  and the help surface touches no audio or input hardware, so a
  capture host renders it byte-identical to a desktop. A demo video
  (typing sounds) requires real audio hardware the sandbox lacks; the
  README records that it follows at the next owner-host capture
  session, the same standing-disclaimer class the zelynic demo
  section uses.

- **night-improve-1**: the scripts tree now follows the zelynic
  organization — `scripts/package/install.sh`,
  `scripts/package/uninstall.sh`, and `scripts/dev/version-to.sh`
  join `scripts/build.sh` at the root, matching the zelynic layout
  (`dev/` for development tooling, `package/` for install flow). All
  internal and documentation references updated (README, RULES.md,
  and the scripts' own usage strings) and `install.sh`'s repo-root
  resolution adjusted for its new depth. `build.sh` gains the zelynic
  gate interface: the bare `check-all` spelling plus `-q`/`--quiet`
  (essentials-only output — verdicts always emit, banners do not), so
  `./scripts/build.sh check-all -q` works verbatim. File permissions
  normalized to the owner's 644/755 contract (the zelynic
  check-permissions policy): the 21 non-executable files tracked as
  100755 (sources, manifests, lock, license, gitignore) demoted to
  644, the four shebang scripts stay 755, directories 755.

- **night-improve-2**: the helper output (`-h`/`--help`, usage lines,
  and clap-printed errors) now carries the brand palette via a new
  `cli_styles` module — the zelynic clap-styling pattern. Section
  headings (`Usage:`, `Commands:`, `Options:`) render bold brand
  purple #A855F7; every flag spelling (`-v`, `--verbose`,
  `--preset <PRESET>`) and every command synopsis rides the calm grey
  grammar tier #8B8B8B (flags are typeable grammar, not content — the
  owner's eye-strain call); error labels render bold error red
  #FF5A5A, typed mistakes invalid yellow #FFEB3C, and did-you-mean
  candidates the same calm grey. Help prose tidied alongside: the
  `--live` doc comment split into short and long help (the summary
  view shows one line per flag again), the `testconf -f` doc gained
  an explicit paragraph break, and the `start` about dropped its
  trailing period for synopsis consistency. Gatekeeper green: fmt +
  clippy + 111 tests.

- **night-improve-4**: the workspace rides Rust edition 2024 with the
  MSRV pinned to 1.98.1 — `rust-version = "1.98.1"` now sits next to
  `edition = "2024"` in the shared `[workspace.package]` table and is
  inherited by all six crates, and `rust-toolchain.toml` pins the same
  1.98.1 channel in dormant mode (a future stable cannot silently
  break the build). Migration verified clean: the only 2024 hard error
  was `std::env::set_var`/`remove_var` becoming unsafe — the call
  sites gained `unsafe` blocks with SAFETY comments plus a crate-wide
  `ENV_LOCK` so env-mutating tests serialize; four nested guards
  collapsed into 2024 let-chains; `cargo fmt` re-applied the 2024
  style edition (import version-sort, closure indentation). The main
  crate manifest carries the zelynic-grade package data: extended
  description, docs.rs documentation link, readme, keywords, and
  registry categories. Gatekeeper green: fmt + clippy
  (`--all-targets --all-features -D warnings`) + 111 tests pass on
  the pinned 1.98.1 toolchain.

- **night-improve-0**: the design philosophy is now codified in
  `docs/PHILOSOPHY.md` under the owner's "the boring and stealth"
  banner — one sound done perfectly, the keystroke never leaves the
  process, Linux-first evdev-only input, pure procedural synthesis
  with zero assets, lean dependencies, honesty over impression. The
  README Security & Privacy section links to it. Docs-only change;
  no code touched.

- **night-improve-5**: restructured the changelog — the v10-era
  record moved to `docs/archive/CHANGELOG-V10.0.0-ERA.md` (frozen
  history, wrapped with an archive note), the v6.0.0 release notes
  joined it in `docs/archive/`, and this file restarted as the fresh
  record for the upcoming version. No code change; no version change
  (bumps stay the owner's call).

<!-- Entries land here as they merge; the owner promotes
     [Unreleased] to a dated version heading at release time. -->

## [Frozen running notes — the pre-v80.0.2 era, carried verbatim]

### Added

- **night-frontier-Z5: the certified bounded-domain transcendental
  lane (entry 47)** — every libm transcendental on the audio path
  (the init anchors' tan, exp, powf, cos, and sin, the render
  path's per-sample f32 tan, and the housing fade's per-sample
  f32 exp) resolves through pure IEEE-754 f64 arithmetic in
  `src/engine/detmath/`: Taylor polynomials on closed,
  architecture-locked domains, evaluated by Horner in plain
  mul/add that Rust never contracts into FMA, so the returned bits
  are identical on x86-64-v3, x86-64-v4, arm64, and every glibc
  version. The exact-Fraction certificates and the golden bit
  vectors come from `scripts/engine/generate-detmath.py` and are
  pinned bit for bit by `test/engine/detmath_tests.rs` and
  `detmath_vectors.rs`. One golden corpus serves every
  architecture: the byte gate is strict on every lane, and the
  measurands are unchanged per row on the documented-cause
  re-baseline.

- **night-frontier-Z5: the tap-behavior golden corpus — the kernel
  side IS the bytes (PROOF 9, entry 48)** — the production tap
  object loads unattached through the loader's own head, a scripted
  event sequence drives it via BPF_PROG_TEST_RUN, and the record
  order, the stats deltas, and the ring-saturation posture (the
  capacity measured in-run, 2047 against the 2048-record ceiling)
  compare against a compiled golden contract in
  `scripts/audit/harness/src/tapgolden.rs` (the host wrapper
  `scripts/audit/zactrix-tap-golden.sh`, the guest wiring in
  `scripts/ci/supermassive-init.sh`). A tap change that moves one
  tuple or one delta fails with the delta named.

- **night-frontier-Z6: the proven control plane (entry 49)** —
  sixteen new Kani harnesses (`src/engine/kani_proofs.rs` and
  `src/engine/kani_laws.rs`) prove the marker wire format over the
  whole u32 space, the three errno classifiers over the whole i32
  domain, the errno text table's totality, the verifier-log tail
  bound, the orphan ladder's totality and collapse law, the
  reaper's exact-match identity gate, the privilege table over its
  whole fact space, the no-config preset resolution over the whole
  u32 index domain, the pool's mix net end to end, and the envelope
  decay chain's monotonicity and absorbing voice-off band —
  quantified over the whole input space, not sampled.

- **night-frontier-Z6: the C-state residency witness (entry 50)** —
  the parked loop's silent window carries two idle witnesses: the
  `/proc/stat` idle-time gate at 90 percent of the window in
  `scripts/supermassive/sm_idle.py`, and the cpuidle residency rows
  recorded per state where the sysfs exists (the guest's absent
  deep C-states land as provenance notes, never as skips). The
  owner-machine benchmark `examples/idle_cpu_sanity.rs` gained the
  same witness in its phase-1 park. The claim the battery carries:
  zylaxion's presence in a silent session is invisible to the
  power profile.

### Documentation

- **night-frontier-Z7: the realism-lane deepeners filed as LEARN
  verdicts (entries 51-52)** — the release-impact physics law (one
  stage machine, two impacts) and the 1/f human-motor fluctuation
  law (red noise at the envelope level, where every shipping tool
  randomizes white) carry their formulations, honest world-states,
  and execution paths in `docs/INNOVATIONS.md`. No instrument
  ships by their own verdict: the frozen Zactrix engine, the
  documented-cause re-baseline law, and the owner's ears stay the
  gate, and the proof obligation arrives only if the realism lane
  opens.

