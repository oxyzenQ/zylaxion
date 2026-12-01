// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

//! The sound verbs: `on`, `off`, `preset`, `volume`, `status`
//! (night-improve-23, the daemonless control plane; night-improve-24
//! merged the `stats` verb into `status --verbose` — one master
//! status report, the deep read a flag away).
//!
//! Every verb here is a short-lived CLI invocation: it opens the pinned
//! control map, reads or writes a few slots, prints, and exits. The
//! kernel owns the state, so there is nothing to keep alive and nothing
//! to synchronize — the Unix configuration surface IS a map write now.
//!
//! The lifecycle in one read:
//!
//! ```text
//! sudo zylaxion attach     ONCE per boot: tap + pins live in the kernel
//! zylaxion on [--preset <NAME>]  spawn the stateless player, enable the gate
//! zylaxion preset --switch topre   one map write — the playing preset swaps live
//! zylaxion volume --percent 60    one map write — the gain retunes live
//! zylaxion off             clear the gate: player self-exits, ZERO processes
//! zylaxion detach          (sudo) unpin everything: nothing in the kernel
//! ```
//!
//! Layout (the LOC law's dir/mod.rs shape, night-hunter-5): one theme
//! per file — the player lifecycle (on/off), the live map-write tuning
//! verbs (preset/volume), the status report — with the shared control
//! plane (slots, the map opener, the policy gates) here.

use std::os::fd::{AsRawFd as _, FromRawFd as _};
use std::process;
use std::time::Duration;

use aya::maps::{Array, MapData};
use nix::sys::signal::{Signal, kill};
use nix::unistd::Pid;

use crate::ebpf::pin;

mod lifecycle;
mod status;
mod tuning;

pub use lifecycle::{cmd_off, cmd_on};
pub use status::cmd_status;
pub use tuning::{cmd_preset, cmd_volume};

// ── Control slot constants ──────────────────────────────────────────────
// The userspace mirror of control_slots in ebpf/src/main.rs (and the
// loader's and player's aliases) — the loader's test tree pins the
// cross-side contract. Crate-visible (night-hunter-2): the overview and
// the preset listing read the same plane through these named constants
// instead of raw slot numbers that can drift.

pub(crate) const ENABLED_SLOT: u32 = 0;
pub(crate) const PRESET_ID_SLOT: u32 = 1;
pub(crate) const VOLUME_PCT_SLOT: u32 = 2;
pub(crate) const PLAYER_PID_SLOT: u32 = 3;
pub(crate) const STATE_SLOT: u32 = 4;
/// The attach-chain step that owns the live tap (night-improve-25):
/// the mirror of `control::TAP_KIND` in the loader (and, behind it,
/// control_slots::TAP_KIND on the ebpf side). Crate-visible
/// (night-hunter-2): the overview reads the same slot through the
/// named constant.
pub(crate) const TAP_KIND_SLOT: u32 = 5;
/// The player state vocabulary (night-hunter-8): the full word list
/// the player writes and `status` reads — the writer side (player.rs)
/// carries its own private mirror of these per the established
/// private-alias shape, but every name now exists on both sides; the
/// failed state used to be an anonymous `3` in two files.
const STATE_IDLE: u32 = 0;
const STATE_STARTING: u32 = 1;
const STATE_RUNNING: u32 = 2;
const STATE_FAILED: u32 = 3;

/// The player-wait budget after spawning (and after `off`): the player
/// reaches the running state (or dies) well inside a second; 2 s is the
/// patient ceiling that still feels instant.
const PLAYER_SETTLE_BUDGET: Duration = Duration::from_secs(2);

/// The per-poll step while waiting on the player.
const SETTLE_STEP: Duration = Duration::from_millis(20);

/// The one not-attached prescription both posture reports share
/// (night-dragon-perch-1): the overview and the status line named
/// the same rescue with two phrasings — one verdict, one spelling,
/// single-sourced here so no second copy can drift (the drift pin
/// in the test tree reads both files and pins the bytes).
pub(crate) const NOT_ATTACHED_TIP: &str = "not attached (sudo zylaxion attach to plant it)";

/// The stat-side fact under every "not attached" shape
/// (night-dinner-3): `Path::exists` folds EACCES into `false`, so a
/// mode-0700 bpffs mount (the Debian 13 default) makes an ATTACHED
/// tap read as absent — status called it "not attached", `off`
/// claimed "nothing to stop" while the player kept playing, and `on`
/// prescribed a re-attach that fixes nothing. stat() along the same
/// path separates the worlds: stat needs only the directories' x
/// bits, never a permission on the pin itself, so its errno names
/// the block before any bpf policy is consulted.
pub(crate) enum ControlPinStat {
    /// The pin is stat-able — the walk works and something lives
    /// there (whether the open then succeeds is the map's own
    /// business: the unpriv gate, the pin's owner) — or the stat
    /// failed with an errno this law does not classify, in which
    /// case the open that follows names the truth verbatim
    /// (night-total-lts-3: an unseen errno must never fold into the
    /// idempotent "not attached" shapes below it).
    Reachable,
    /// A parent directory denies the walk — attached or not, this
    /// user cannot reach the control plane, and NOTHING about the
    /// tap's presence can be known from here.
    WalkBlocked,
    /// Nothing at the path — the honest "not attached".
    Absent,
}

/// The one stat every "not attached" verdict must consult first.
pub(crate) fn control_pin_stat() -> ControlPinStat {
    classify_pin_stat(
        std::fs::metadata(pin::PIN_MAP_CONTROL)
            .map(|_| ())
            .err()
            .map(|e| e.kind()),
    )
}

/// The errno law behind every "not attached" verdict
/// (night-total-lts-3): only NotFound earns the absent verdict and
/// only PermissionDenied earns the walk-block verdict — every other
/// errno names a world this function cannot see into, so it defers
/// to the syscall that follows (the classified open, which reports
/// its own errno verbatim) instead of folding into the idempotent
/// shapes. The night-dinner-3 fold sent every exotic errno (EIO on
/// a dying bpffs mount, ELOOP on a tampered path) to Absent — the
/// same lie family that audit closed for EACCES, resurrected for
/// the rare case; this law keeps the common errnos pinned AND the
/// rare ones honest.
pub(crate) fn classify_pin_stat(kind: Option<std::io::ErrorKind>) -> ControlPinStat {
    match kind {
        None => ControlPinStat::Reachable,
        Some(std::io::ErrorKind::NotFound) => ControlPinStat::Absent,
        Some(std::io::ErrorKind::PermissionDenied) => ControlPinStat::WalkBlocked,
        Some(_) => ControlPinStat::Reachable,
    }
}

/// The stored-volume law behind `on`'s restore lane
/// (night-last-total-lts-5): the plant seeds the volume slot at attach
/// (the compiled default, 100 — loader/chain.rs's control init), so a
/// successful read is always user-meaningful and `Some(0)` is a
/// deliberate mute (`zylaxion volume --percent 0`), never an unset shape — the
/// restore honors it verbatim. Only a read that FAILED (the map is
/// unreadable) defers to the already-resolved default, and the posture
/// writes that follow fail loudly if the map stays dead, so the
/// fallback can never silently lie. The night-dinner-18 draft folded
/// `Ok(0)` into the default lane on the false "never a user mute"
/// premise — a stored mute came back as the compiled 100.
pub(crate) fn stored_volume_or_fallback(read: Option<u32>, fallback: u32) -> u32 {
    match read {
        Some(stored) => stored,
        None => fallback,
    }
}

/// The zero-payload control wakeup (night-hardening-2): after a verb
/// writes the control map, wake the player's watcher immediately —
/// the evented wake lands in microseconds, and the only timer
/// fallback is the watcher's 60 s empty-set backstop. The signal carries NO
/// data — the pinned map remains the only authority, re-read the
/// instant the watcher wakes — so there is no protocol to parse,
/// version, or defend; the signal is a wake hint, the same role the
/// events ring buffer's epoll wake plays for keystrokes.
///
/// The gates before the kill, in order:
/// - a zero or unreadable registration sends nothing (the evented
///   re-reads cover every leg this skips);
/// - a registration above the pid range sends nothing
///   (night-depth-hardening-gems-1): the slot is u32, the signal
///   layer is i32, and a value that wraps into the negative range
///   makes `kill` read its argument as a PROCESS GROUP target —
///   the evented re-reads cover every leg this skips;
/// - the RUNNING state gate is load-bearing: the player installs its
///   SIGUSR1 handler before registering its pid, and the signal's
///   default action is terminate — signaling a STARTING player could
///   kill it mid-startup;
/// - the orphan module's zombie-aware liveness probe answers before
///   any signal flies (the night-total-lts-1 discipline: the map pid
///   is untrusted input to a kill).
///
/// Errors are ignored on purpose: a lost wake degrades to the
/// watcher's parked poll and its 60 s backstop, never to a failed
/// verb.
pub(crate) fn wake_player(control: &Array<MapData, u32>) {
    let Ok(pid) = control.get(&PLAYER_PID_SLOT, 0) else {
        return;
    };
    if pid == 0
        || pid > i32::MAX as u32
        || control.get(&STATE_SLOT, 0).unwrap_or(0) != STATE_RUNNING
        || !crate::session::orphan::pid_alive(pid as i32)
    {
        return;
    }
    let _ = kill(Pid::from_raw(pid as i32), Signal::SIGUSR1);
}

/// The per-boot publish counter — correlates a CLI invocation with
/// the wake row the player logs (the audit reads both ends back).
static NOTICE_SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

// The notice relay's argument slots (night-frontier-Z2 B1) — the
// userspace mirror of control_slots::REQUEST_KIND/REQUEST_VALUE in
// ebpf/src/main.rs. The relay's argument channel, never state: the
// truth remains the slots the verbs own.
const REQUEST_KIND_SLOT: u32 = 6;
const REQUEST_VALUE_SLOT: u32 = 7;

/// The evented control notice (night-frontier-Z2 B1): after a verb
/// writes the control map, drive the pinned notice relay once — the
/// kernel stamps bpf_ktime_get_ns and produces the record into the
/// pinned notices ring, and the player's watcher wakes in
/// microseconds. The kernel-produces rule is not a style choice: a
/// ringbuf's producer pages are read-only to userspace on every
/// kernel, so the relay drive is the ONLY publish, and it is also
/// the one that crosses the privilege boundary (no signal permission,
/// no pid targeting) and leaves an auditable trail.
///
/// Degradation, in order: a failed publish logs a warning and falls
/// to [`wake_player`] (the signal wire — instant when the writer and
/// the player share the identity boundary), and the watcher's 60 s
/// empty-set backstop remains the floor either way. A lost notice
/// degrades the latency, never the correctness: the control map is
/// the only authority.
pub(crate) fn notify_player(control: &mut Array<MapData, u32>, kind: u32, value: u32) {
    let _seq = NOTICE_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let wrote = control
        .set(REQUEST_KIND_SLOT, &kind, 0)
        .and_then(|_| control.set(REQUEST_VALUE_SLOT, &value, 0))
        .map_err(|e| e.to_string());
    if let Err(e) = wrote.and_then(|_| publish_via_relay()) {
        log::warn!(
            "the control notice did not publish (the signal wire and the heartbeat remain): {e}"
        );
    }
    wake_player(control);
}

/// One relay drive (night-frontier-Z2 B1): open the pinned relay
/// program, run it once with an empty data payload — the relay reads
/// the request slots, not the packet — and close the fd. The slot
/// transport is the honest shape: the packet-reading shape was
/// refused by the floor-leg verifier with its reason beyond the
/// captured log tail, while the slot shape rides only the base
/// helper set (map lookup, ktime, ringbuf) the tap itself proves.
fn publish_via_relay() -> Result<(), String> {
    let prog_fd = crate::ebpf::bpf_syscall::open_pinned_object(crate::ebpf::pin::PIN_PROG_RELAY)
        .map_err(|e| format!("the pinned relay did not open: {e}"))?;
    // SAFETY: prog_fd is a freshly created fd from a successful
    // BPF_OBJ_GET (open_pinned_object errors before this line on any
    // failure), so this constructor takes sole ownership exactly once.
    let owned = unsafe { std::os::fd::OwnedFd::from_raw_fd(prog_fd) };
    crate::ebpf::relay_drive::test_run_skb(owned.as_raw_fd(), &[])
        .map(|_| ())
        .map_err(|e| format!("the relay's test run refused: {e}"))
}

/// Open the pinned control map for read-write. Every verb here needs
/// exactly this; the error names the world it found (night-dinner-3:
/// the old single message read a walk-blocked bpffs mount as "not
/// attached" and sent the user re-attaching a tap that was never the
/// problem).
pub(crate) fn open_control() -> Result<Array<MapData, u32>, String> {
    let data = MapData::from_pin(pin::PIN_MAP_CONTROL).map_err(|e| match control_pin_stat() {
        ControlPinStat::WalkBlocked => format!(
            "your user cannot walk to {} — /sys/fs/bpf is mounted without the \
             traversal bit (mode 0700, the Debian 13 default); whether the tap is \
             attached cannot be seen from here\n  \
             tip: sudo chmod o+x /sys/fs/bpf — one command, then re-run this verb\n  \
             tip: `zylaxion doctor` verifies the whole walk",
            pin::PIN_MAP_CONTROL
        ),
        ControlPinStat::Reachable => format!(
            "the pinned control map exists but refused to open: {e}\n  \
             tip: `zylaxion doctor` classifies the block (unprivileged bpf gate, pin \
             ownership)"
        ),
        ControlPinStat::Absent => format!(
            "the tap is not attached (cannot open {}): {e}\n  \
             tip: sudo zylaxion attach — once per boot, then all verbs are unprivileged",
            pin::PIN_MAP_CONTROL
        ),
    })?;
    let owned = aya::maps::Map::Array(data);
    Array::try_from(owned).map_err(|e| format!("the pinned control map is not an array: {e}"))
}

/// One kernel-policy gate for the verbs that must talk to the pinned
/// control plane (night-badas-4 round 5, the era split
/// night-ebpf-era-1): the classified refusal beats the misleading
/// "not attached" shape an EPERM takes on a dispatch-era kernel
/// (5.15-5.18) that refuses every plain-user bpf() call. Root is
/// never gated (capability-keyed), and 5.19+ leave the pinned-fd ops
/// to the pins' own file permissions.
fn kernel_policy_gate() {
    let kernel = crate::session::kernel::probe();
    if let Some(refusal) = kernel.unpriv_map_ops_refusal(crate::session::privilege::euid_is_root())
    {
        crate::output::error(refusal);
        process::exit(1);
    }
}

/// Registry index for a preset name, or the canonical did-you-mean
/// error (the night-improve-19 lineage — same shape the resolver uses).
fn preset_index_or_error(name: &str) -> Result<u32, String> {
    let all = crate::profiles::registry_all();
    all.iter()
        .position(|e| e.name == name)
        .map(|i| i as u32)
        .ok_or_else(|| {
            let names = crate::profiles::registry_names();
            let mut msg = format!("Preset '{name}' not found. Available: {}", names.join(", "));
            if let Some(best) = crate::cli::suggestion::closest_value_match(name, &names) {
                msg.push_str(&format!("\ntip: did you mean '{best}'?"));
            }
            msg
        })
}

// The volume percent lane moved to the session layer (night-improve-27:
// the volume policy belongs beside MAX_VOLUME_PERCENT and the env-lane
// gain law in crate::session::preset). The re-export keeps the test
// tree's `use super::volume_percent_from_gain` resolving.
pub(crate) use crate::session::preset::context_volume_percent;
#[cfg(test)]
pub(crate) use crate::session::preset::volume_percent_from_gain;

// ── The player wire (night-improve-26) ───────────────────────────────
// The exact string passed to Command::new when `on` execs the stateless
// player: an alias of the orphan sweep's match constant (night-improve-27)
// so the spawn wire and the /proc sweep cannot drift. The underscore
// prefix is the internal-verb convention, not a typo.
pub(crate) const PLAYER_SPAWN_VERB: &str = crate::session::orphan::PLAYER_ARG;

/// The root refusal for the `on` surface (night-improve-26): the
/// parent owns the door, the child owns the audio. The verdict is the
/// same `session_refusal` wording the player-side guard prints — one
/// wording, two doors — so a root `on` fails here, BEFORE it spawns,
/// instead of failing inside the player after it does.
pub(crate) fn on_root_refusal(euid_is_root: bool) -> Option<&'static str> {
    crate::session::privilege::session_refusal(euid_is_root)
}

/// Shared logger wiring (the night-improve-13 lane): the sound verbs
/// run the journal at `warn` (night-hunter-6 — the detached player's
/// stderr dies at spawn, so the info transitions are noise without a
/// reader; `RUST_LOG=info` restores the full story on a foreground
/// `zylaxion _play` run).
/// night-dragon-maintenance-xenric-1: the builder moved to
/// `crate::output::journal` — the one door for every verb's journal
/// wiring (the full note lives on `commands::player::init_logger`);
/// this surface keeps only its loudness decision.
fn init_logger() {
    crate::output::journal::init("warn");
}

#[cfg(test)]
#[path = "../../../test/commands/sound_tests.rs"]
mod tests;
