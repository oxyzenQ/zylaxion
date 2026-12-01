// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

//! The `attach` and `detach` subcommands (night-improve-23;
//! night-improve-25: the classified error surface).
//!
//! `attach` is the ONE privileged surface in the whole architecture: it
//! walks the fentry → kprobe attach chain, loads the tap, and pins the
//! control plane to bpffs — then exits. Everything else zylaxion does
//! afterwards (player, preset switches, status, telemetry) reads and
//! writes the pinned maps as the unprivileged user the pins were
//! handed to. Failures arrive classified ([`crate::ebpf::attach_error::AttachError`]
//! on the ebpf lane) and print their complete sentences; a failed
//! attach leaves nothing half-attached — only the failure marker the
//! doctor reads.
//!
//! `detach` unpins everything — after it, NOTHING of zylaxion exists in
//! the kernel. It stays reachable unprivileged: unlink permission on the
//! pin DIRECTORY decides, which is exactly the ownership the attach
//! hands out (night-total-lts-2: the hand-over chowns the directory too
//! — owning pins you cannot unlink was a half hand-over). A detach that
//! cannot complete refuses in the pre-flight gate before anything is
//! touched: the running player survives it. After the gate passes, a
//! running player never survives the teardown (night-improve-27): the
//! reaping happens before the first pin unlink.

use std::process;

/// Handle `zylaxion attach` (run under sudo).
pub fn cmd_attach() {
    // The privilege verdict (night-improve-16's audit table, the
    // night-improve-23 REQUIRE row): attach is the one surface that
    // must run as root.
    //
    // THE POSITIVE-POLARITY RULE (the night-badas-1 lesson, pinned):
    // requirement gates take the POSITIVE euid fact — the same shape
    // the sibling gates in player.rs and update.rs use. This call site
    // once passed the NEGATED fact, and the double negation inverted
    // the whole gate: root was refused ("attach must run as root"
    // under sudo) while non-root sailed through. The fact flows in as
    // it is read; the requirement function owns every negation. The
    // test tree pins the polarity both ways.
    if let Some(refusal) =
        crate::session::privilege::attach_requirement(crate::session::privilege::euid_is_root())
    {
        crate::output::error(refusal);
        process::exit(1);
    }

    init_logger();

    // The orphan sweep (night-improve-27): a player from a prior
    // session could outlive the map it was watching — a fresh attach
    // must never create a second control map while one of those is
    // alive, or the machine carries two players, two maps, two worlds.
    // Root is the one key that can sweep every user's stale player;
    // the scan is exact-match (this binary + the `_play` argument), so
    // unrelated processes are untouchable. A survivor refuses attach
    // with the pid and the fix, before any kernel state is touched.
    if let Err(e) = crate::session::orphan::reap_orphans() {
        crate::output::error(e);
        process::exit(1);
    }

    match crate::ebpf::attach() {
        Ok(summary) => {
            // The broken-pipe-safe stdout lane (night-hunter-8): the
            // summary is the command's product on stdout, and a
            // `attach | head` reader must not kill the process with
            // SIGPIPE-by-panic.
            crate::output::print_stdout_line(&summary);
        }
        Err(e) => {
            crate::output::error(e.to_string());
            process::exit(1);
        }
    }
}

/// Handle `zylaxion detach`.
pub fn cmd_detach() {
    init_logger();

    // The pre-flight gate (night-total-lts-2, the mutation-before-
    // validation lesson; night-total-lts-4 extends it to the rmdir
    // half): a detach that cannot complete refuses BEFORE anything is
    // touched — the enabled gate stays set, the running player stays
    // alive, the pins stay planted, the telemetry keeps accumulating.
    // Both removal halves flow in as read: unlink permission on the
    // pin directory and rmdir permission on its parent (the root-owned
    // bpffs mount root) — a non-root teardown that could unlink but
    // not rmdir would kill the player and strand an empty stub, so it
    // refuses like the other. Same gate shape as `attach`'s
    // requirement above: the facts flow in as read, the requirement
    // function owns every negation. Pins absent = the idempotent
    // no-op success below, whatever the euid.
    if crate::ebpf::pin::any_pin_present()
        && let Some(refusal) = crate::session::privilege::detach_requirement(
            crate::session::privilege::euid_is_root(),
            crate::ebpf::pin::pins_removable_by_current_user(),
            crate::ebpf::pin::pin_dir_removable_by_current_user(),
        )
    {
        crate::output::error(refusal);
        process::exit(1);
    }

    match crate::ebpf::detach() {
        Ok(summary) => {
            // The broken-pipe-safe stdout lane (night-hunter-8) — the
            // summary is the command's product on stdout.
            crate::output::print_stdout_line(&summary);
        }
        Err(e) => {
            crate::output::error(e.to_string());
            process::exit(1);
        }
    }
}

/// Shared logger wiring (the night-improve-13 lane): one builder, the
/// hand-rolled UTC stamp, no time crate. The loader logs the attach
/// chain's per-step verdicts at info (the fentry refusal, the kprobe
/// fallbacks); the summary is the user-facing half of the same story.
/// night-dragon-maintenance-xenric-1: the builder moved to
/// `crate::output::journal` — the one door for every verb's journal
/// wiring (the full note lives on `commands::player::init_logger`);
/// this surface keeps only its loudness decision.
fn init_logger() {
    crate::output::journal::init("info");
}
