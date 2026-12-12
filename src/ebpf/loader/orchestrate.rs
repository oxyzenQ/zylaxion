// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

//! The attach orchestration: the one privileged one-shot that loads
//! the embedded tap, hands the work to the chain, and owns the
//! failure protocol (clean everything, plant the classified marker).

use aya::Ebpf;

use crate::ebpf::attach_error::AttachError;
use crate::ebpf::pin;

use super::chain::{hand_error_marker_to_desktop_user, hand_pins_to_desktop_user, plant};
use super::{TAP_ELF, last_attach_error};

/// The supply-chain anchor gate (night-netrunner-Z1), as its own
/// function so the wiring is pinnable in the test tree: a pristine
/// build must PASS it (the real stamp against the real embedded
/// bytes — the test proves the gate reads exactly what the load path
/// reads), and the refusal arms live in the pure core
/// (`ebpf::attest::object_anchor_verdict`, pinned there with flipped
/// bytes). The gate consumes the family's three-state verdict
/// fail-closed (night-independent-9): only `Pass` loads — a `refused`
/// drift AND an `unavailable` stamp (an out-of-tree compile that
/// bypassed build.rs) both refuse — while the sig report's D4 row
/// renders the same verdict's honest word (an unavailable row names
/// the age signal, it never fakes a pass). `Err` carries the
/// classified [`AttachError::ObjectUnsealed`] the failure protocol
/// plants.
pub(super) fn anchor_gate() -> Result<(), AttachError> {
    match crate::ebpf::attest::object_anchor_verdict(option_env!("ZYLAXION_TAP_OBJECT_B3"), TAP_ELF)
    {
        (crate::ebpf::attest::DepthStatus::Pass, _) => Ok(()),
        (_, verdict) => Err(AttachError::ObjectUnsealed { detail: verdict }),
    }
}

/// Attach the tap: the privileged one-shot.
///
/// Returns a human-readable summary the CLI prints verbatim; every
/// failure is a classified [`AttachError`] and never leaves a partial
/// pin set (only the failure marker, for the doctor).
pub fn attach() -> Result<String, AttachError> {
    // 1. Idempotence outranks the gate (night-dragon-lts): a complete
    //    pin set IS a working tap. A transient probe hiccup (an
    //    unreadable osrelease, a bpffs stat that times out) must never
    //    route through fail() and tear down what already works —
    //    fail() unpins, and unpinning a healthy tap is the one
    //    outcome attach can never walk back. The kernel gate below
    //    still refuses every fresh attach on an unsupported kernel;
    //    this early return only answers "attach again" on a machine
    //    where the answer is already yes.
    //
    //    The second attach is a success shape, nothing to do. A
    //    partial set (crashed attach) is cleaned and replanted below.
    //    night-dinner-19: the early return still runs the hand-over
    //    (root only — a plain-user no-op has nothing to hand). The
    //    boot oneshot runs before anyone logs in, so the pins it
    //    plants are root-owned, and this lane is the one-command
    //    heal: `sudo zylaxion attach` after login hands them over
    //    without the detach cycle.
    if pin::all_pins_present() {
        let ownership = if crate::session::privilege::euid_is_root() {
            hand_pins_to_desktop_user()
        } else {
            String::new()
        };
        return Ok(format!(
            "tap is already attached — nothing to do (all pins present; `zylaxion detach` \
             removes it){ownership}"
        ));
    }

    // 1b. THE SUPPLY-CHAIN ANCHOR GATE (night-netrunner-Z1): the
    //     loader refuses an unsealed object BEFORE anything else it
    //     does — the artifact's own integrity is a precondition for
    //     every probe and syscall that follows (a tampered binary
    //     must not be trusted to report about the host either). The
    //     gate re-hashes the bytes it is about to hand the kernel
    //     against the build-time stamp (ZYLAXION_TAP_OBJECT_B3) — the
    //     SAME verification core the sig report's D4 row renders
    //     (ebpf/attest/, one implementation, zero drift). Until
    //     this gate existed, a binary whose embedded object was
    //     patched after the build failed `sig` but ATTACHED anyway:
    //     the ring-0 payload ran on the strength of bytes the build
    //     never staged. Fail-closed on every arm: drift (both digests
    //     named), a missing stamp (an out-of-tree compile that
    //     bypassed build.rs — an unsealed camera is an unloaded
    //     camera). The already-attached early return above stays
    //     first: that path loads nothing into the kernel, and there
    //     is nothing to seal.
    if let Err(e) = anchor_gate() {
        return fail(e);
    }

    // 2. The kernel gate (night-improve-23, the eBPF-only floor): one
    //    probe feeds both the doctor and this refusal, so the verdicts
    //    can never drift.
    let kernel = crate::session::kernel::probe();
    if !kernel.supported() {
        return fail(AttachError::Unknown {
            detail: format!(
                "kernel {} is below the 5.15 minimum — zylaxion is eBPF-only, upgrade the \
                 kernel (the doctor's verdict: {})",
                if kernel.release.is_empty() {
                    "unknown release"
                } else {
                    &kernel.release
                },
                kernel.verdict()
            ),
        });
    }
    if kernel.lockdown_blocks_bpf {
        return fail(AttachError::LockdownActive);
    }
    if !kernel.bpffs {
        return fail(AttachError::BpffsUnavailable);
    }

    // 3. Self-heal for the partial set: a crashed attach left pins
    //    behind — clean them before replanting.
    // The pre-clean keeps the attach-failure marker planted (night-improve-26:
    // the evidence the doctor reads back is not swept with the rest).
    if pin::any_pin_present() {
        let (removed, _dir) = pin::clear_pins_keeping_marker();
        log::info!("cleaned partial pin set before re-attach: {removed:?}");
    }

    // The inherited evidence (night-improve-26): if a previous attempt
    // failed, its marker is still planted — name it in the log before
    // this attempt supersedes it. A successful plant re-pins a fresh
    // marker; a failure re-plants via the failure protocol. Then the
    // marker file alone goes: it lives in the pin directory, and a
    // non-empty directory is exactly what turned a stale state into
    // the EEXIST the live test surfaced on first-ever attach.
    if pin::error_marker_present() {
        match last_attach_error() {
            Some(prev) => {
                log::info!("inherited attach-failure marker from the previous attempt: {prev}");
            }
            None => {
                log::info!("a stale attach-failure marker is planted but unreadable");
            }
        }
        let _ = std::fs::remove_file(pin::PIN_MAP_ERROR);
    }

    // night-improve-26: a stale pin directory — a prior attempt mkdir'd
    // it and failed before planting anything — is removed here, the
    // same classified path detach uses. Attach is idempotent from any
    // prior state: fresh (absent), stale-empty (removed here),
    // half-attached (the pre-clean above), fully-attached (the early
    // return above). Foreign entries are NOT ours to remove — the
    // honest refusal names them instead of deleting unknown state.
    match pin::remove_pin_dir() {
        pin::PinDirRemoval::Removed => {
            log::info!("removed a stale pin directory left by a prior failed attach");
        }
        pin::PinDirRemoval::AlreadyAbsent => {}
        pin::PinDirRemoval::LeftForeignEntries => {
            return fail(AttachError::PinFailed {
                path: format!(
                    "{} holds entries zylaxion did not create — remove them by hand \
                     and re-run attach",
                    pin::PIN_DIR
                ),
            });
        }
        pin::PinDirRemoval::Unexpected(e) => {
            return fail(AttachError::PinFailed {
                path: format!(
                    "{} (a stale directory could not be removed): {e}",
                    pin::PIN_DIR
                ),
            });
        }
    }

    // 4. The pin directory must exist before anything pins into it.
    if let Err(e) = std::fs::create_dir(pin::PIN_DIR) {
        return fail(AttachError::PinFailed {
            path: format!("{} (is bpffs mounted?): {e}", pin::PIN_DIR),
        });
    }

    // 5. The alignment preflight (the AlignedElf contract): structurally
    //    impossible now, kept so a regression diagnoses in one line.
    if let Some(violation) = crate::ebpf::embedded::alignment_violation(TAP_ELF, "zylaxion-tap") {
        return fail(AttachError::Unknown { detail: violation });
    }

    // 6. Load the object (map relocations happen here; programs load
    //    per-chain-step below).
    let mut bpf = match Ebpf::load(TAP_ELF) {
        Ok(b) => b,
        Err(e) => {
            return fail(AttachError::Unknown {
                detail: format!("failed to load the tap object: {e}"),
            });
        }
    };

    // 7. THE CHAIN (fentry -> kprobe -> kprobe-alt), then the control
    //    plane init and the map pins — all inside plant(), so any
    //    failure cleans every pin before returning.
    let planted = plant(&mut bpf);
    match planted {
        Ok(kind) => {
            // 8. Hand the pins to the desktop user (the invoking sudo
            //    user, or — the boot lane — the first /run/user desktop
            //    session, night-dinner-19) so the unprivileged player
            //    and CLI can open them afterwards.
            let ownership = hand_pins_to_desktop_user();
            // 9. THE TRANSPARENCY RECORD (night-netrunner-Z1): what
            //    loaded, when, from which commit, under whose
            //    signature, on which chain step — appended to the
            //    local hash-chained attestation log
            //    (/var/lib/zylaxion/attestation.log). Fail-OPEN by
            //    design: the log is evidence, not a gate — an
            //    unwritable state directory (a read-only host, a
            //    stripped container) warns and the attach stands; the
            //    kernel state remains the tap's truth. Only a SUCCESS
            //    writes: the log records what actually loaded, never
            //    an attempt (failures carry the marker map lane).
            let record = crate::ebpf::attest::log::AttestRecord {
                timestamp: crate::info::clock::iso_utc_millis(),
                commit: crate::info::build::build_hash().to_string(),
                tap_b3: crate::ebpf::attest::tap_object_digest_hex(),
                sig_state: crate::info::build::vcs_commit_sig().to_string(),
                chain_step: kind.label().to_string(),
            };
            let log_path = std::path::Path::new(crate::ebpf::attest::log::ATTEST_LOG_PATH);
            if let Err(e) = crate::ebpf::attest::log::append(log_path, &record) {
                log::warn!(
                    "could not append the attestation record to {}: {e} — the attach stands, \
                     the log does not carry it",
                    crate::ebpf::attest::log::ATTEST_LOG_PATH
                );
            }
            Ok(format!(
                "attach: {}\ntap attached: program {} ({} bytes), link pinned, control plane \
                 live (preset: {}, volume: 100%, sound: off){ownership}",
                kind.label(),
                pin::PIN_PROG,
                TAP_ELF.len(),
                crate::profiles::DEFAULT_PRESET,
            ))
        }
        Err(e) => fail(e),
    }
}

/// The failure protocol: clean every pin this attempt planted (never
/// half-attached), plant ONLY the classified-error marker for the
/// doctor, and return the error. A marker that cannot be planted is
/// logged — the error it accompanies matters more.
fn fail(e: AttachError) -> Result<String, AttachError> {
    // The cleanup keeps the old marker planted (the evidence the doctor
    // reads back is not swept with the rest); the old marker file goes
    // right before the re-plant — a deliberate supersede, so the doctor
    // never reads a verdict older than this failure.
    let (removed, _) = pin::clear_pins_keeping_marker();
    let _ = std::fs::remove_file(pin::PIN_MAP_ERROR);
    log::info!(
        "attach failed ({e}); cleaned {} pin(s) — nothing of zylaxion remains half-attached",
        removed.len()
    );
    // night-dragon-lts: a clean sweep rmdirs an EMPTY pin directory —
    // and a first-ever failure (no old marker to keep the directory
    // non-empty) leaves no directory for the plant below, so the
    // marker ENOENTs and the doctor reads nothing. Recreate it
    // best-effort: an existing directory fails with EEXIST and the
    // error is ignored; a recreate that genuinely fails surfaces
    // through the plant error and its warn. The doctor reads a
    // verdict whenever the kernel allows one.
    let _ = std::fs::create_dir(pin::PIN_DIR);
    if let Err(marker_err) =
        crate::ebpf::bpf_syscall::plant_error_marker(e.code(), pin::PIN_MAP_ERROR)
    {
        log::warn!(
            "could not plant the attach-failure marker for the doctor ({}): {marker_err}",
            pin::PIN_MAP_ERROR
        );
    } else {
        // night-depth-hardening-gems-1: the marker exists for the
        // doctor, and the doctor is unprivileged — hand the marker and
        // the pin directory (the reach half) to the same recipient the
        // success lane trusts, so the promise "the doctor can name the
        // failure after the process is gone" holds for the desktop
        // user too, not only for root.
        let note = hand_error_marker_to_desktop_user();
        log::info!("attach-failure marker hand-over:{note}");
    }
    Err(e)
}
