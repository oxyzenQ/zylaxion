// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

//! The orphaned-player lifecycle (night-improve-27): the class-of-bug
//! fix for the daemonless architecture's one lifecycle seam.
//!
//! The player could outlive the map it was watching: a `detach` unpinned
//! the control map, but the old player held the old inode and kept
//! running against a flag only it could read — and a fresh `attach`
//! then created a new control map at the same path, so two players ran
//! against two maps, both producing sound. The wire was made whole in
//! night-improve-26; this module makes the LIFECYCLE whole:
//!
//! - [`reap_player`] — the escalation driver: poll the pid through the
//!   0 → SIGTERM → SIGKILL ladder until it is gone. The detach side
//!   clears the enabled gate in the map the player watches FIRST (the
//!   player's own evented watcher exits as soon as its poll wakes on
//!   the cleared gate); the signals are the
//!   belt under the suspenders, and the map pid rides the
//!   [`pid_is_our_player`] identity gate before any signal flies
//!   (night-total-lts-1 — the map is untrusted input to a privileged
//!   kill), and night-depth-hardening-gems-1 re-proves that identity
//!   before EVERY signal: an escalation runs up to ~1.5 s, a pid that
//!   dies and is recycled inside it must never eat a root signal.
//! - [`reap_orphans`] — the attach/`on`-side sweep: scan `/proc` for a
//!   process whose cmdline is EXACTLY this binary followed by the
//!   [`PLAYER_ARG`] argument, and reap it with the same escalation.
//!   The scan is exact-match: a different binary path, a different
//!   argument, or extra arguments never match, so unrelated processes
//!   are untouchable. This is the only place the tree ENUMERATES
//!   `/proc` — every other surface reads state from the pinned maps.
//!
//! The escalation is a pure decision table ([`ladder_next`]) driven by
//! a liveness probe (signal 0), so the test tree pins the real logic
//! the runtime walks.

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt as _;
use std::path::Path;
use std::time::{Duration, Instant};

use nix::sys::signal::{Signal, kill};

/// The hidden player verb — the exact second cmdline token the scan
/// matches. The spawn side (`crate::commands::sound::PLAYER_SPAWN_VERB`)
/// aliases this constant, so the wire and the sweep cannot drift.
pub const PLAYER_ARG: &str = "_play";

/// One liveness-probe step: 100 ms — the escalation's own pacing, a
/// bounded budget that lets the cleared gate's evented wake land (the
/// watcher exits on its poll, near-instant) before any signal flies.
pub const SETTLE_STEP: Duration = Duration::from_millis(100);

/// Polls per escalation stage: 5 × 100 ms = 500 ms per stage, a
/// bounded window for the gate's effect before a signal flies.
pub const SETTLE_BUDGET_STEPS: u32 = 5;

/// The pure cmdline matcher: the raw `/proc/<pid>/cmdline` bytes
/// (NUL-separated) match exactly when they decode to precisely two
/// NON-EMPTY tokens — this binary's path, then the player verb.
/// Near misses are rejected by construction: a different binary
/// path, a different argument, extra arguments, a shell wrapper
/// (`sh -c ...` carries three-plus tokens), or an empty cmdline (a
/// zombie) never match. Empty tokens are skipped, never matched
/// against (the test tree pins the skip: `exe\0\0_play` still
/// matches — a two-shaped cmdline with an empty middle token is
/// still the player shape, and the matcher's contract is
/// two-non-empty-token, not position-counting).
///
/// The token walk is a manual NUL scan, not `split(closure).filter()`
/// adaptor machinery: the split iterator is a measured memory bomb
/// under the Kani verifier (the tamper law's harness needs the
/// matcher over a buffer with one symbolic byte, and the iterator
/// machinery ran CBMC out of memory at the 300-second mark on an
/// EIGHT-byte probe — the search state multiplies through the
/// pointer model at any byte count; the flat scan verifies in
/// seconds). Behavior is the identical two-non-empty-token contract:
/// the first token is the path, the second the verb, a third
/// non-empty token is a refusal, and a missing trailing NUL still
/// ends the last token — the unit tree pins every refusal shape.
pub fn cmdline_matches_player(raw: &[u8], exe: &OsStr) -> bool {
    let exe_bytes = exe.as_bytes();
    let verb = PLAYER_ARG.as_bytes();
    let mut path: Option<&[u8]> = None;
    let mut arg: Option<&[u8]> = None;
    let mut start = 0;
    let mut index = 0;
    while index < raw.len() {
        if raw[index] == 0 {
            let token = &raw[start..index];
            if !token.is_empty() {
                match (path, arg) {
                    (None, _) => path = Some(token),
                    (Some(_), None) => arg = Some(token),
                    // A third non-empty token: extra arguments or a
                    // shell wrapper — never the player shape.
                    (Some(_), Some(_)) => return false,
                }
            }
            start = index + 1;
        }
        index += 1;
    }
    // The trailing token when the cmdline is not NUL-terminated.
    if start < raw.len() {
        let token = &raw[start..];
        match (path, arg) {
            (None, _) => path = Some(token),
            (Some(_), None) => arg = Some(token),
            (Some(_), Some(_)) => return false,
        }
    }
    match (path, arg) {
        (Some(p), Some(a)) => p == exe_bytes && a == verb,
        _ => false,
    }
}

/// The detach-side identity gate (night-total-lts-1): may the root
/// reaper send signals to the pid registered in the control map?
///
/// The control map is writable by the pin-owning user, so the pid it
/// carries is untrusted input to a privileged action: without this
/// gate, a planted pid turns `sudo zylaxion detach` into a
/// root-mediated SIGKILL aimed by map data at an arbitrary process.
/// The gate reads the candidate's `/proc/<pid>/cmdline` (the caller
/// passes the bytes — the pure form is testable) and requires the
/// exact player shape via [`cmdline_matches_player`] — the same
/// matcher the attach-side sweep trusts. `None` (an unreadable
/// cmdline: the process died between the liveness probe and the read,
/// a zombie, or a kernel-thread shape) and a failed `current_exe` are
/// refusals by construction: the cleared gate above stays the real
/// player's stop signal, so the escalation is only ever lost for a
/// wedged process that is not provably ours.
pub fn pid_is_our_player(cmdline: Option<&[u8]>, exe: Option<&OsStr>) -> bool {
    let (Some(raw), Some(exe)) = (cmdline, exe) else {
        return false;
    };
    cmdline_matches_player(raw, exe)
}

/// Scan `/proc` for orphaned players: every live pid whose cmdline is
/// exactly `exe` + the player verb. `skip_pid` (the caller's own pid)
/// is never a candidate. This is the tree's only `/proc` enumeration.
pub fn scan_orphans(exe: &OsStr, skip_pid: i32) -> Vec<i32> {
    let mut found = Vec::new();
    let Ok(entries) = std::fs::read_dir(Path::new("/proc")) else {
        return found;
    };
    for entry in entries.flatten() {
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        let Ok(pid) = name.parse::<i32>() else {
            continue; // not a pid directory
        };
        if pid == skip_pid {
            continue;
        }
        let Ok(raw) = std::fs::read(Path::new("/proc").join(&name).join("cmdline")) else {
            continue; // raced exit, or a pid we cannot read (permission)
        };
        if cmdline_matches_player(&raw, exe) {
            found.push(pid);
        }
    }
    found
}

/// The escalation ladder as a pure decision table: given the stage
/// (0 = observing after the gate, 1 = SIGTERM sent, 2 = SIGKILL sent),
/// the probed liveness, and whether the stage's 500 ms budget elapsed,
/// the next step is a function — the runtime walk and the test tree
/// share this one table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LadderStep {
    /// Keep polling; the player may exit on its own (the cleared gate).
    Observe,
    /// The first deadline passed with the pid alive: send SIGTERM.
    SendTerm,
    /// SIGTERM ignored past its deadline: send SIGKILL.
    SendKill,
    /// The pid is gone (with or without the signals).
    ConcludeGone,
    /// SIGKILL ignored past its deadline: nothing more can be done.
    ConcludeSurvived,
}

/// The decision table (see [`LadderStep`]).
pub fn ladder_next(stage: u8, alive: bool, budget_elapsed: bool) -> LadderStep {
    if !alive {
        return LadderStep::ConcludeGone;
    }
    match stage {
        0 if budget_elapsed => LadderStep::SendTerm,
        0 => LadderStep::Observe,
        1 if budget_elapsed => LadderStep::SendKill,
        1 => LadderStep::Observe,
        _ if budget_elapsed => LadderStep::ConcludeSurvived,
        _ => LadderStep::Observe,
    }
}

/// The reaping outcome, logged and (for the attach/`on` sweep)
/// escalated to a classified refusal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReapOutcome {
    /// The pid exited — on the cleared gate, or on a signal.
    Gone { term_used: bool },
    /// The pid survived SIGKILL past its deadline (D-state, or a pid
    /// we cannot signal).
    Survived,
    /// The identity gate closed before a signal could fly
    /// (night-depth-hardening-gems-1): between the original gate and
    /// the escalation the pid stopped proving the player shape — the
    /// process exited and its number was recycled by a foreign
    /// process, or its cmdline changed shape. The signals are
    /// withheld: a root-mediated kill is never aimed at a process
    /// that is not provably ours, however briefly the window was.
    /// The caller logs the refusal; no manual-kill advice rides it
    /// (the pid is not ours to name as a target).
    Refused,
}

/// Drive the escalation ladder against one pid: poll liveness in
/// [`SETTLE_STEP`] steps for [`SETTLE_BUDGET_STEPS`] per stage, send
/// SIGTERM at the first deadline, SIGKILL at the second. Returns the
/// outcome and the human-readable step log (every step names the pid
/// and what happened — the caller logs at info).
///
/// night-depth-hardening-gems-1: before EVERY signal flies, the
/// player identity is re-proved from the live `/proc` surface
/// ([`player_identity_holds`]) — the original gate's verdict is
/// stale the moment it is taken. The map pid and the scan result
/// are untrusted input to a privileged kill across an escalation
/// that runs for up to ~1.5 s: a pid that dies and is recycled
/// inside that window must never receive a root-mediated signal.
/// The liveness probe alone cannot tell a recycled pid from a
/// wedged player — the cmdline shape can.
pub fn reap_player(pid: i32) -> (ReapOutcome, Vec<String>) {
    let mut log = Vec::new();
    let mut stage: u8 = 0;
    let mut term_used = false;
    let mut steps_in_stage: u32 = 0;
    let mut stage_started = Instant::now();
    loop {
        let alive = pid_alive(pid);
        let budget_elapsed = steps_in_stage >= SETTLE_BUDGET_STEPS
            || stage_started.elapsed() >= SETTLE_STEP * SETTLE_BUDGET_STEPS;
        match ladder_next(stage, alive, budget_elapsed) {
            LadderStep::ConcludeGone => {
                log.push(format!(
                    "player pid {pid} exited{}",
                    if term_used {
                        " on SIGTERM"
                    } else {
                        " on the cleared gate"
                    }
                ));
                break (ReapOutcome::Gone { term_used }, log);
            }
            LadderStep::ConcludeSurvived => {
                log.push(format!(
                    "player pid {pid} SURVIVED SIGKILL past the deadline — kill it manually"
                ));
                break (ReapOutcome::Survived, log);
            }
            LadderStep::Observe => {
                steps_in_stage += 1;
                std::thread::sleep(SETTLE_STEP);
            }
            LadderStep::SendTerm | LadderStep::SendKill => {
                // The identity re-verification (night-depth-hardening-gems-1):
                // the gate verdict taken before the escalation started is
                // stale by the time a signal flies. A closed gate withholds
                // the signal and ends the escalation — the pid may now be
                // someone else's process.
                if !player_identity_holds(pid) {
                    log.push(format!(
                        "player pid {pid} no longer carries the player cmdline — signals \
                         withheld (identity re-verified per signal, \
                         night-depth-hardening-gems-1)"
                    ));
                    break (ReapOutcome::Refused, log);
                }
                let term = stage == 0;
                let signal = if term {
                    Signal::SIGTERM
                } else {
                    Signal::SIGKILL
                };
                if term {
                    term_used = true;
                }
                let sent = signal_pid(pid, signal);
                log.push(format!("player pid {pid} sent {signal} ({sent})"));
                stage = if term { 1 } else { 2 };
                steps_in_stage = 0;
                stage_started = Instant::now();
            }
        }
    }
}

/// The per-signal identity re-verification
/// (night-depth-hardening-gems-1): does THIS pid still carry the
/// exact player shape right now — this binary's path, then the
/// player verb? Reads the candidate's `/proc/<pid>/cmdline` fresh
/// (an unreadable cmdline — raced exit, zombie, kernel-thread
/// shape — is a refusal) and runs the same
/// [`cmdline_matches_player`] matcher the original gate trusts.
/// Cheap: one file read plus one `current_exe` resolution, paid
/// only when a signal is about to fly.
fn player_identity_holds(pid: i32) -> bool {
    let cmdline = std::fs::read(format!("/proc/{pid}/cmdline")).ok();
    let exe = std::env::current_exe().ok();
    pid_is_our_player(
        cmdline.as_deref(),
        exe.as_deref().map(std::path::Path::as_os_str),
    )
}

/// Send a signal, rendering the outcome for the log (the error text on
/// failure, "ok" on success).
fn signal_pid(pid: i32, signal: Signal) -> String {
    match kill(nix::unistd::Pid::from_raw(pid), signal) {
        Ok(()) => "ok".to_string(),
        Err(e) => e.to_string(),
    }
}

/// Liveness probe: signal 0 checks existence, but a ZOMBIE (a dead
/// child its parent has not waited yet) still answers the kill probe —
/// the state byte in the pid's `/proc` stat entry tells them apart. A
/// zombie is a dead player by any honest measure, so the probe reads it.
///
/// night-depth-hardening-gems-1: a non-positive pid answers `false`
/// before anything is probed. The pid reaching this probe is map data
/// in two of the three callers (writable by the pin-owning user), and
/// `kill` reads a negative argument as a PROCESS GROUP target — a
/// planted `u32` that wraps through `i32` would turn a liveness probe
/// into a group probe. Non-positive pids are not player pids by
/// definition, so the safe direction costs nothing.
pub fn pid_alive(pid: i32) -> bool {
    if pid <= 0 {
        return false;
    }
    if kill(nix::unistd::Pid::from_raw(pid), None).is_err() {
        return false;
    }
    if let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat"))
        && let Some(idx) = stat.rfind(')')
        && let Some(state) = stat[idx + 1..].trim_start().chars().next()
    {
        return state != 'Z';
    }
    true
}

/// The attach/`on` sweep: scan for orphaned players of THIS binary and
/// reap each with the full escalation. Returns `Err` naming the pid(s)
/// that survived — the classified refusal the caller owes the user.
/// Every step logs at info with the pid and the outcome.
pub fn reap_orphans() -> Result<(), String> {
    let exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(e) => {
            // The sweep is best-effort at its source: without a binary
            // path there is nothing exact to match, and the spawn side
            // has its own current_exe gate.
            log::warn!("orphan scan skipped: cannot resolve this binary's path: {e}");
            return Ok(());
        }
    };
    let orphans = scan_orphans(exe.as_os_str(), nix::unistd::getpid().as_raw());
    if orphans.is_empty() {
        return Ok(());
    }
    log::info!(
        "orphan scan found {} orphaned player process(es): {orphans:?}",
        orphans.len()
    );
    let mut survivors = Vec::new();
    for pid in orphans {
        let (outcome, steps) = reap_player(pid);
        for step in steps {
            log::info!("{step}");
        }
        match outcome {
            ReapOutcome::Survived => survivors.push(pid),
            // night-depth-hardening-gems-1: the pid stopped proving the
            // player shape mid-escalation — the signals were withheld by
            // design. It is not ours and not a survivor to kill manually;
            // the step log above carries the refusal verbatim.
            ReapOutcome::Refused => {}
            ReapOutcome::Gone { .. } => {}
        }
    }
    match survivors.is_empty() {
        true => Ok(()),
        false => Err(format!(
            "orphaned player(s) {survivors:?} could not be terminated; \
             kill them manually (kill <pid>), then retry"
        )),
    }
}

#[cfg(test)]
#[path = "../../test/session/orphan_tests.rs"]
mod tests;
