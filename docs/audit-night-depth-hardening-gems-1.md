<!--
  SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
  SPDX-License-Identifier: AGPL-3.0-only OR Commercial
-->
# The night-depth-hardening-gems-1 audit (2026-12-01)

Depth hardening of the existing gems: the task asked one question —
are the hardening innovations complete works or gimmicks? — and
demanded the answer be proven by execution, not by reading prose. The
method: two independent read-only sweeps (one over the hardening
source, one over the infra estate) produced a candidate list; every
candidate was verified against the actual code and the actual test
tree before it was believed; the four that survived became fixes, and
each fix ships with a pinning test. Head commit at audit time:
`16bac9c` (v80.5.12).

## What was verified as real (proven, not trusted)

The verification battery ran on this host — a container with no audio
device, no `/sys/fs/bpf` write access, and no desktop user, which is
exactly the hostile-minimum environment the pure surfaces were built
to be provable in:

- `cargo test` (dev profile, the full unit + doc tree, alsa-lib 1.2.14
  built from source into a private prefix to satisfy `alsa-sys`):
  green before the edits, green after them.
- `cargo fmt --check` clean; `cargo clippy --all-targets` accepts the
  edited files without new warnings.
- The eBPF prerequisites bootstrapped through the repo's own
  `scripts/dev/bootstrap-ebpf.sh` (the dated nightly pin, the
  checksum-pinned bpf-linker 0.11.1 static-musl binary, b3sum 1.8.7),
  so the git-checkout source-build lane is exercised exactly as CI
  exercises it.
- The Kani-verified pure surfaces (`cmdline_matches_player`,
  `ladder_next`, `pid_is_our_player`) kept their shapes: the tamper
  law's harness (`src/engine/kani_proofs.rs`) pins match/refusal
  verdicts that the sweep confirmed still hold.

Not a gimmick, with receipts: the two-lane eBPF staging (gem 32)
panics on a stale lane naming both hashes — confirmed by reading the
panic arms in `build/ebpf.rs` and by the manifest's committed pins;
the commit-sha chain (gem 33) resolved `GIT_HASH=16bac9c-dirty` in the
live build script output on this host; the zero-TLS update check
(gem 37) has zero argument-injection surface (every curl argument is
a compile-time constant) and refuses root before network I/O — both
confirmed by the sweep's read of `src/commands/update.rs`.

## The four defects found and fixed (each now pinned)

1. **The reaper TOCTOU** (`src/session/orphan.rs`). The identity gate
   (night-total-lts-1) proved the map pid carries the player cmdline
   exactly once, then the escalation ladder ran for up to ~1.5 s
   (observe, SIGTERM, SIGKILL) sending root-mediated signals at the
   raw pid number. A pid that dies and is recycled inside that window
   (small `pid_max` under fork churn) would have received a
   root-mediated SIGKILL aimed by map data — the exact threat the
   night-total-lts-1 gate exists to close, surviving one gate-eval
   later. Fix: the identity is re-proved from the live `/proc` surface
   (`player_identity_holds` — one cmdline read plus one
   `current_exe` resolution) before EVERY signal flies; a closed gate
   ends the escalation as a new `ReapOutcome::Refused` (signals
   withheld, no manual-kill advice — the pid is not ours to name).
   Pinned by `a_foreign_pid_reaches_the_ladder_and_is_refused_not_signaled`
   (a real `sleep` process reaches the SendTerm deadline and survives
   the refused escalation).
2. **The negative-pid process-group shape** (`src/session/orphan.rs`
   `pid_alive`, `src/commands/sound/mod.rs` `wake_player`,
   `src/ebpf/teardown.rs`). The map slot is `u32`, the kill layer is
   `i32`; a planted value above `i32::MAX` wraps negative, and
   `kill(2)` reads a negative argument as a PROCESS GROUP target —
   the wake path carried only a `pid == 0` guard, and `pid_alive`
   probed whatever number it got. Fix: `pid_alive` refuses every
   non-positive pid before any syscall (pinned by
   `a_non_positive_pid_is_never_alive`), `wake_player` and the reaper
   refuse registrations above the pid range outright (the planted-data
   guard), with the heartbeat as the always-correct floor.
3. **The failure marker the unprivileged doctor could not read**
   (`src/ebpf/loader/orchestrate.rs`, `src/ebpf/loader/chain.rs`).
   A failed attach plants the classified-error marker for the doctor
   — but `hand_pins_to_desktop_user` runs only on success, so the
   marker map stayed root-owned behind a root-owned pin directory, and
   the module's own promise ("the doctor can name the failure after
   the process is gone") held only for root, exactly on the path the
   marker exists for. Fix: the recipient resolution extracted into
   `desktop_recipient()` (the two-lane night-dinner-19 contract, one
   implementation) and a failure-lane hand-over
   (`hand_error_marker_to_desktop_user`) chowns the marker and the pin
   directory to the same recipient the success lane trusts, with the
   same honest every-arm note shape. No regression surface: the
   success lane's summary strings are byte-identical (the tests pin
   them).
4. **Honesty drift in user-facing and code text.** The
   `KprobeBlacklisted` error and its doc named
   `/sys/kernel/debug/kprobes/blacklist`; the paths `doctor_kernel`
   actually probes are `/sys/kernel/tracing/kprobes/blacklist` and its
   `/sys/kernel/debug/tracing` mirror (fixed in
   `src/ebpf/attach_error.rs`). The pan law's comment claimed a
   "slight bias toward center" the strictly linear mapping does not
   have, and its row comment mislabeled scancode 42 (KEY_LEFTSHIFT,
   which sits in the ZXCV arm — fixed in `src/core/pan.rs`). The
   fade-out drain sleep divided by the sink's sample rate unchecked;
   a zero rate would saturate the integer conversion into an
   effectively endless stop (fixed with a one-`max()` floor in
   `src/core/fade.rs`, a stop path that must be unhangable by
   construction).

## The finding that was NOT accepted (recorded honestly)

`cmdline_matches_player` skips empty tokens, so a cmdline of
`exe\0\0_play` matches. The sweep flagged it as a doc/code
contradiction; the test tree settled it: the matcher's contract is
"two NON-EMPTY tokens", pinned at
`the_matcher_walks_untampered_nul_shapes_like_split` (the skip is the
tested behavior, not an accident). The module doc's first sentence
said "precisely two tokens", which was the drift — the doc was
aligned with the pinned contract, the code was left alone. Changing
the matcher to reject the shape would have been the gimmick here: a
process can only craft empty argv tokens for itself, and the player
spawn never produces them.

## Honest boundaries and carried residuals

- The per-signal re-verification narrows the recycle window from
  ~1.5 s to the microseconds between the re-read and the `kill`. The
  full close is a pidfd (`pidfd_open`/`pidfd_send_signal`, kernel
  5.3+, inside the 5.15 floor), which pins identity to the process
  instead of the number — a deliberate FFI addition to the
  process-management surface, named here as the next pass's
  candidate rather than smuggled into this one.
- The audio-capable proof rows (the six Zactrix proof wrappers) stay
  the owner-machine ritual; this host has no sound device, and no
  pretend evidence was manufactured for them.
- `ReapOutcome::Refused` in the attach-side sweep is logged and not
  escalated to a survivor — the pid stopped being ours mid-flight,
  and telling the operator to kill it manually would be aiming them
  at a process the code just refused to touch.
- No benchmark lane ran for this change: the touched runtime code
  executes on `attach`/`detach`/`on` control paths (identity checks,
  one cmdline read per signal decision, one chown pair on a failure
  path), and the repo's metric battery (zactrix-verify, rates parity)
  measures the synthesis engine, which this task did not touch.

## The verdict

The hardening gems survive a hostile-minimum audit: the sweep's three
highest-value findings were real, fixed, and pinned; the hygiene
drift was fixed in the same commit; the one flagged "bug" that was
actually pinned contract became a doc fix. The tree's own gates
(gate-keepers, the wholesale battery) own the final green.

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
