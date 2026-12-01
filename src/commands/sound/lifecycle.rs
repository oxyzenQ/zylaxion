// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

//! The player lifecycle verbs: `on` spawns the stateless player and
//! enables the gate, `off` clears the gate and lets the player exit.

use std::process;
use std::time::Instant;

use crate::ebpf::pin;
use crate::session::orphan::pid_alive;

use super::{
    ControlPinStat, ENABLED_SLOT, PLAYER_PID_SLOT, PLAYER_SETTLE_BUDGET, PLAYER_SPAWN_VERB,
    PRESET_ID_SLOT, SETTLE_STEP, STATE_IDLE, STATE_RUNNING, STATE_SLOT, VOLUME_PCT_SLOT,
    context_volume_percent, control_pin_stat, init_logger, kernel_policy_gate, on_root_refusal,
    open_control, preset_index_or_error, stored_volume_or_fallback,
};

/// Handle `zylaxion on [--preset <NAME>]` — enable the sound.
/// The settle wait's three exits (night-ux-orion-2): the loop inside
/// the loading bracket cannot print or exit — the verdict lands after
/// the machine finishes, so a drawn line is erased before the first
/// error byte. The three arms carry exactly the verdicts the inline
/// exits carried; nothing about the report changes, only the order
/// (finish, then verdict).
enum SettleVerdict {
    Running,
    ExitedDuringStartup,
    BudgetExceeded,
}

pub fn cmd_on(cli_preset: Option<String>) {
    // The privilege verdict (night-improve-26): the parent owns the
    // door — a root `on` refuses before it resolves paths, opens maps,
    // or spawns anything. Same wording the player-side guard prints;
    // a root player would open audio in root's session, which no user
    // desktop shares.
    if let Some(refusal) = on_root_refusal(crate::session::privilege::euid_is_root()) {
        crate::output::error(refusal);
        process::exit(1);
    }

    init_logger();

    // Input errors come first (the volume verb's gate precedent): a
    // typo'd --preset is deterministic user input, reportable without
    // consulting the machine — the kernel verdict below describes the
    // environment, and surfacing it first sent `on --preset <typo>` on
    // a tap-less or unsupported-kernel host to the kernel error while
    // the sibling verbs (`preset`, `volume`) answered their input
    // first. The resolver below re-validates the RESOLVED name (the
    // stored-slot lane may swap it after this); this front-loads only
    // the CLI flag's own verdict.
    if let Some(name) = cli_preset.as_deref()
        && let Err(e) = preset_index_or_error(name)
    {
        crate::output::error(e);
        process::exit(1);
    }

    // The kernel gate: one probe, the same verdicts the doctor prints.
    let kernel = crate::session::kernel::probe();
    if !kernel.supported() {
        crate::output::error(format!(
            "kernel eBPF verdict: {} — zylaxion is eBPF-only, upgrade the kernel \
             (see `zylaxion doctor` for the full verdict)",
            kernel.verdict()
        ));
        process::exit(1);
    }
    // The kernel-policy gate (night-badas-4 round 5): the classified
    // refusal beats the misleading not-attached shape an EPERM takes.
    kernel_policy_gate();

    let mut control = match open_control() {
        Ok(c) => c,
        Err(e) => {
            crate::output::error(e);
            process::exit(1);
        }
    };

    // Resolve the session posture (night-dinner-18): CLI flag >
    // ZYLAXION_PRESET > the control map's stored selection > the
    // compiled default; the volume follows the same law
    // (ZYLAXION_VOLUME > the stored percent > the compiled 100). The
    // stored lanes are the promise `preset --switch` and `volume`
    // print while the sound is off — "takes effect on `zylaxion on`"
    // — so a posture written into the map outranks the defaults
    // instead of being clobbered by them. The resolver and the
    // context volume keep the CLI/env lanes and their canonical hard
    // errors verbatim; the stored lanes are consulted only when both
    // higher lanes are silent. A fresh attach does NOT leave the slots
    // at zero — the plant seeds the compiled defaults (the default
    // preset's registry position, volume 100), so every successful
    // read is user-meaningful: preset slot 0 IS the compiled default's
    // registry position (seeded or zero-initialized, the same verdict),
    // and a stored volume 0 is a deliberate mute (`zylaxion volume --percent 0`)
    // the promise honors verbatim (night-last-total-lts-5); only an
    // unreadable map defers to the resolved default, and the posture
    // writes below fail loudly if the map stays dead.
    let preset_env_set = std::env::var(crate::session::preset::PRESET_ENV_VAR)
        .map(|v| !v.trim().is_empty())
        .unwrap_or(false);
    let (_profile_unused_here, mut preset_name, _gain) =
        match crate::session::preset::resolve(cli_preset.as_deref()) {
            Ok(r) => r,
            Err(e) => {
                crate::output::error(e);
                process::exit(1);
            }
        };
    if cli_preset.is_none() && !preset_env_set {
        let stored_index = control.get(&PRESET_ID_SLOT, 0).unwrap_or(0);
        if let Some(stored) = crate::profiles::registry_all()
            .get(stored_index as usize)
            .map(|e| e.name)
        {
            if stored != preset_name {
                log::info!("preset '{stored}' restored from the control map's stored selection");
            }
            preset_name = stored;
        }
    }
    let preset_index = match preset_index_or_error(preset_name) {
        Ok(i) => i,
        Err(e) => {
            crate::output::error(e);
            process::exit(1);
        }
    };
    let volume_env_set = std::env::var(crate::session::preset::VOLUME_ENV_VAR)
        .map(|v| !v.trim().is_empty())
        .unwrap_or(false);
    let volume_percent = match context_volume_percent() {
        Ok(v) => v,
        Err(e) => {
            crate::output::error(e);
            process::exit(1);
        }
    };
    let volume_percent = if volume_env_set {
        volume_percent
    } else {
        stored_volume_or_fallback(control.get(&VOLUME_PCT_SLOT, 0).ok(), volume_percent)
    };
    // Write the control plane BEFORE spawning: the player reads its
    // initial posture from the map at startup.
    if let Err(e) = control.set(PRESET_ID_SLOT, &preset_index, 0) {
        crate::output::error(format!("cannot write the preset slot: {e}"));
        process::exit(1);
    }
    if let Err(e) = control.set(VOLUME_PCT_SLOT, &volume_percent, 0) {
        crate::output::error(format!("cannot write the volume slot: {e}"));
        process::exit(1);
    }

    // Already playing? A live player needs no spawn — the map writes
    // above already applied (and enabled comes below).
    // night-dragon-lts: an unreadable slot is UNKNOWN state, not "no
    // player" — folding a read error into 0 sent a transient failure
    // down the spawn lane, whose orphan sweep kills by exact cmdline
    // match and would have murdered a healthy running player. The
    // honest verdict refuses and asks for a re-run; guessing is the
    // one thing this decision may not do.
    let existing_pid = match control.get(&PLAYER_PID_SLOT, 0) {
        Ok(pid) => pid,
        Err(e) => {
            crate::output::error(format!(
                "cannot read the player registration: {e} — refusing to spawn a second \
                 player blind; re-run zylaxion on"
            ));
            process::exit(1);
        }
    };
    // The binary path, resolved once: the spawn below needs it, and the
    // identity gate above it needs the same value — one read, one error
    // lane for both.
    let exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(e) => {
            crate::output::error(format!("cannot resolve this binary's path: {e}"));
            process::exit(1);
        }
    };
    // The identity gate (night-total-lts-1's law, now on the spawn side
    // too): a live pid is only "the player" if its /proc cmdline is
    // exactly this binary plus the player verb. The control map is
    // untrusted input — after a SIGKILL the kernel can recycle the
    // registered pid to an innocent process, and without this gate that
    // collision would answer `already_running` true and print "sound
    // already on" for a player that no longer exists. A live-but-foreign
    // pid is a stale registration: the takeover path below (orphan sweep
    // + fresh spawn) is the honest continuation, and the sweep's exact
    // cmdline match guarantees it never signals the impostor.
    let pid_is_player = existing_pid != 0 && pid_alive(existing_pid as i32) && {
        let cmdline = std::fs::read(format!("/proc/{existing_pid}/cmdline")).ok();
        crate::session::orphan::pid_is_our_player(cmdline.as_deref(), Some(exe.as_os_str()))
    };
    let already_running = pid_is_player
        && match control.get(&STATE_SLOT, 0) {
            Ok(state) => state == STATE_RUNNING,
            Err(e) => {
                crate::output::error(format!(
                    "cannot read the player state: {e} — player pid {existing_pid} may be \
                     live; refusing to spawn a second player blind; re-run zylaxion on"
                ));
                process::exit(1);
            }
        };
    if already_running {
        // night-dragon-lts: the verdict below is only true if the gate
        // write actually landed — the sibling slot writes above exit on
        // error, so this one does too. A swallowed failure used to
        // print "sound already on" while the kernel gate stayed 0.
        if let Err(e) = control.set(ENABLED_SLOT, &1, 0) {
            crate::output::error(format!("cannot write the enabled slot: {e}"));
            process::exit(1);
        }
        // night-hardening-2 → night-frontier-Z2 B1: the player is
        // RUNNING (the gate above verified it), so the wakeup is safe
        // and the live preset swap lands now — the notice rides the
        // pinned ring (the kernel produces the record), the signal
        // wire stays the fallback.
        super::notify_player(&mut control, crate::ebpf::notice::KIND_ENABLED, 1);
        // night-improve-27 wording: the map writes above already applied,
        // so this surface is an UPDATE, not a spawn — say so, and keep
        // the contrast with the fresh-spawn line below ("new player").
        // night-dragon-maintenance-4: the confirmation rides the
        // status-green tier, the same lane the `preset set to` and
        // `volume set to` confirmations already carry — every verb's
        // affirmative verdict speaks the same color now.
        println!(
            "{}",
            crate::output::ok_line(&format!(
                "sound already on: preset {preset_name}, volume {volume_percent}% \
                 (player pid {existing_pid} kept — preset updated live)"
            ))
        );
        return;
    }

    // The orphan sweep (night-improve-27): belt under attach's
    // suspenders — the spawn must be single from ANY state, so a
    // player that outlived its map dies here before a new one is
    // born. Exact-match scan; a survivor refuses with the pid.
    if let Err(e) = crate::session::orphan::reap_orphans() {
        crate::output::error(e);
        process::exit(1);
    }

    // Clear any stale registration, then spawn the stateless player:
    // same binary, hidden verb, detached into its own process group,
    // no stdio at all (night-hunter-6: the detached player owns no
    // terminal bytes — its log lane dies here, so a preset switch an
    // hour later can never dirty the shell that ran `on`). Startup
    // failure diagnosis stays honest: the parent's error messages
    // name `zylaxion _play` in the foreground, where the player's
    // log lane is visible again.
    let _ = control.set(STATE_SLOT, &STATE_IDLE, 0);
    let _ = control.set(PLAYER_PID_SLOT, &0, 0);
    use std::os::unix::process::CommandExt as _;
    let spawn = std::process::Command::new(exe)
        .arg(PLAYER_SPAWN_VERB)
        .stdin(process::Stdio::null())
        .stdout(process::Stdio::null())
        .stderr(process::Stdio::null())
        .process_group(0)
        .spawn();
    let mut child = match spawn {
        Ok(c) => c,
        Err(e) => {
            crate::output::error(format!("failed to spawn the player: {e}"));
            process::exit(1);
        }
    };

    // Enable the gate BEFORE waiting: the tap only rings when enabled=1,
    // and the player's readiness race loses nothing either way.
    if let Err(e) = control.set(ENABLED_SLOT, &1, 0) {
        crate::output::error(format!("cannot enable the sound: {e}"));
        let _ = child.kill();
        process::exit(1);
    }

    // Wait for the player to report running (or die trying).
    //
    // The loading lane (night-ux-orion-2): the settle wait is the
    // verb's large-data load — the detached player boots its engine,
    // opens the audio server and voices the preset while this loop
    // polls the control map, and on a slow device or a busy audio
    // server the wait crosses the lazy threshold with the terminal
    // sitting silent, a frozen-looking shell inviting the Ctrl+C that
    // kills a healthy spawn. The helix narrates the wait; the
    // arm/finish bracket wraps exactly the settle loop, and a fast
    // boot never draws — the fast path's stderr stays byte for byte
    // silent. The loop's exits land as a [`SettleVerdict`] instead of
    // printing or exiting inside the bracket, so the machine finishes
    // (and erases its drawn line) before any verdict byte prints —
    // the orion-1 law the update fetch already rides.
    let indicator = crate::output::spinner::Spinner::arm(
        "starting the sound engine",
        crate::output::spinner::Style::Helix,
    );
    let started = Instant::now();
    let settled = 'settle: loop {
        if child.try_wait().map(|s| s.is_some()).unwrap_or(true) {
            break 'settle SettleVerdict::ExitedDuringStartup;
        }
        if control.get(&STATE_SLOT, 0).unwrap_or(0) == STATE_RUNNING {
            break 'settle SettleVerdict::Running;
        }
        if started.elapsed() >= PLAYER_SETTLE_BUDGET {
            break 'settle SettleVerdict::BudgetExceeded;
        }
        std::thread::sleep(SETTLE_STEP);
    };
    indicator.finish();
    let child_pid = match settled {
        SettleVerdict::Running => child.id(),
        SettleVerdict::ExitedDuringStartup => {
            crate::output::error(
                "the player exited during startup\nrun `zylaxion doctor` for the \
                 environment verdicts, or run `zylaxion _play` in a terminal to \
                 see the player's own output",
            );
            let _ = control.set(ENABLED_SLOT, &0, 0);
            process::exit(1);
        }
        SettleVerdict::BudgetExceeded => {
            crate::output::error(
                "the player did not reach the running state in time\nrun \
                 `zylaxion doctor` for the environment verdicts, or run \
                 `zylaxion _play` in a terminal to see the player's own output",
            );
            let _ = child.kill();
            let _ = control.set(ENABLED_SLOT, &0, 0);
            process::exit(1);
        }
    };
    drop(child);

    // night-dragon-maintenance-4: the spawn confirmation rides the
    // status-green tier (the affirmative verdict law — the same lane
    // the `preset set to` confirmation carries), not bare white.
    println!(
        "{}",
        crate::output::ok_line(&format!(
            "sound on: preset {preset_name}, volume {volume_percent}% (new player pid {child_pid}, \
             detached; `zylaxion off` to stop)"
        ))
    );
}

/// Handle `zylaxion off` — silence. The player self-exits as soon as
/// its evented watcher wakes on the cleared gate; the tap and the pins
/// STAY attached (the next `on` is instant and needs no sudo).
/// `zylaxion detach` removes the kernel side entirely.
pub fn cmd_off() {
    init_logger();

    // The kernel-policy gate, only when a tap actually lives in the
    // kernel (night-badas-4 round 5): the pin check is filesystem-
    // level, so the idempotent shape below stays posture-independent.
    if pin::any_pin_present() {
        kernel_policy_gate();
    }

    let mut control = match open_control() {
        Ok(c) => c,
        Err(e) => match control_pin_stat() {
            // The classified open (night-dinner-3): a genuine "not
            // attached" is the idempotent success shape it always
            // was — and the walk-blocked world stays idempotent too
            // (the rescue path never turns noisy), with the player
            // caveat carried as a warning. Only a present-but-refused
            // map is a hard error: that is not "nothing to stop".
            ControlPinStat::WalkBlocked => {
                // The rescue path stays idempotent even when the walk
                // is blocked (night-dinner-3b, the battery's own
                // lesson): rc 0 and the "sound is off" shape — the
                // one caveat that matters rides as a warning, because
                // the unreachable gate is untouched and a running
                // player would keep playing.
                // night-dragon-maintenance-4: an unreachable control
                // plane is a finding, not a quiet fact — the warning
                // yellow tier names it (the same lane the doctor's
                // cautions ride).
                println!(
                    "{}",
                    crate::output::warn_line(
                        "sound is off (the control plane is unreachable — nothing this user can stop)"
                    )
                );
                crate::output::warning(
                    "a mode-0700 bpffs mount (the Debian 13 default) blocks the walk to the \
                     pins: the enabled gate is UNTOUCHED, and if a player is running it keeps \
                     playing\n  \
                     tip: sudo chmod o+x /sys/fs/bpf, then re-run zylaxion off to be sure",
                );
                return;
            }
            // The map exists but refused the open: not "nothing to
            // stop" — surface the classified open error verbatim.
            ControlPinStat::Reachable => {
                crate::output::error(format!("cannot reach the control plane: {e}"));
                process::exit(1);
            }
            ControlPinStat::Absent => {
                // Not attached: off is idempotent — nothing to stop is
                // a success shape, not an error.
                // night-dragon-maintenance-4: the passive not-attached
                // shape rides the calm-grey tier, the same lane the
                // status surface paints its "off" word with.
                println!(
                    "{}",
                    crate::output::tip_line(
                        "sound is off (the tap is not attached — nothing to stop)"
                    )
                );
                return;
            }
        },
    };

    // night-dragon-lts: the same unknown-state law as `on` — an
    // unreadable registration is NOT "no player". A clearance written
    // blind here would stop a live player (the gate clear is the stop
    // signal) while reporting "no player was running"; the honest
    // verdict refuses and names the read error.
    let pid = match control.get(&PLAYER_PID_SLOT, 0) {
        Ok(pid) => pid,
        Err(e) => {
            crate::output::error(format!(
                "cannot read the player registration: {e} — refusing to report the sound \
                 off blind; re-run zylaxion off"
            ));
            process::exit(1);
        }
    };
    // The same identity gate the spawn side rides (night-total-lts-1's
    // law): a live pid that does not carry this binary's player cmdline
    // is a recycled pid wearing a stale registration — treating it as a
    // live player would report "stop pending" against an innocent
    // process, and the wedged-stop advice below would hand the user a
    // `kill -TERM` aimed at that innocent pid. A foreign pid is a dead
    // registration by any honest measure: clear it.
    let pid_is_player = pid != 0 && pid_alive(pid as i32) && {
        let cmdline = std::fs::read(format!("/proc/{pid}/cmdline")).ok();
        let exe = std::env::current_exe().ok();
        crate::session::orphan::pid_is_our_player(
            cmdline.as_deref(),
            exe.as_deref().map(std::path::Path::as_os_str),
        )
    };
    if pid == 0 || !pid_is_player {
        // No live player: clear the gate and any stale registration.
        // night-dragon-lts: the ENABLED clear is load-bearing — a gate
        // left on with no player makes every later "is the sound on"
        // read lie — so it is checked. The registration clears are
        // hygiene for an already-dead pid and stay best-effort: the
        // next `on` re-clears them on its spawn path.
        if let Err(e) = control.set(ENABLED_SLOT, &0, 0) {
            crate::output::error(format!("cannot clear the enabled flag: {e}"));
            process::exit(1);
        }
        let _ = control.set(PLAYER_PID_SLOT, &0, 0);
        let _ = control.set(STATE_SLOT, &STATE_IDLE, 0);
        // night-dragon-maintenance-4: the no-player shape is passive
        // — the calm-grey tier, matching the not-attached arm above.
        println!(
            "{}",
            crate::output::tip_line("sound is off (no player was running)")
        );
        return;
    }

    // The stop protocol: clear the gate, the player's evented watcher
    // sees it as its poll wakes, fades out, and unregisters itself.
    if let Err(e) = control.set(ENABLED_SLOT, &0, 0) {
        crate::output::error(format!("cannot clear the enabled flag: {e}"));
        process::exit(1);
    }
    // night-hardening-2 → night-frontier-Z2 B1: wake the player's
    // watcher so the stop lands now — the notice rides the pinned
    // ring (the helper's RUNNING gate rides on top of the identity
    // gate above; a skipped wake costs nothing — the watcher's parked
    // poll and the 60 s backstop still stop the player).
    super::notify_player(&mut control, crate::ebpf::notice::KIND_ENABLED, 0);
    // The identity check is re-read every poll step: if the player dies
    // mid-wait and the kernel recycles the pid, the loop must follow the
    // REGISTRATION (now stale), not the recycled process.
    //
    // The loading lane (night-ux-orion-2): the stop wait is the same
    // silent shape the spawn wait was — the gate is cleared, the
    // player's watcher sees it within its cadence, fades out and
    // unregisters, and until it does the terminal sits quiet while
    // the fade runs its course. The helix narrates the wait; the
    // arm/finish bracket wraps exactly the poll loop, and a fast stop
    // never draws — the fast path's stderr stays byte for byte
    // silent. The budget verdict breaks out as a flag instead of
    // returning inside the bracket, so the machine finishes and
    // erases its drawn line before either verdict prints.
    let indicator = crate::output::spinner::Spinner::arm(
        "stopping the sound engine",
        crate::output::spinner::Style::Helix,
    );
    let started = Instant::now();
    let mut wedged = false;
    while pid_alive(pid as i32) && {
        let cmdline = std::fs::read(format!("/proc/{pid}/cmdline")).ok();
        let exe = std::env::current_exe().ok();
        crate::session::orphan::pid_is_our_player(
            cmdline.as_deref(),
            exe.as_deref().map(std::path::Path::as_os_str),
        )
    } {
        if started.elapsed() >= PLAYER_SETTLE_BUDGET {
            wedged = true;
            break;
        }
        std::thread::sleep(SETTLE_STEP);
    }
    indicator.finish();
    if wedged {
        // The player ignored the gate (wedged audio thread?): the
        // honest report, with the manual escape hatch.
        crate::output::warning(format!(
            "the player (pid {pid}) is still alive after the stop budget — \
             kill -TERM {pid} if it stays wedged"
        ));
        // night-dragon-maintenance-4: a wedged stop is a caution
        // the reader must not miss — the warning yellow tier.
        println!("{}", crate::output::warn_line("sound off (stop pending)"));
        return;
    }
    // night-dragon-maintenance-4: the clean-stop completion is the
    // verb's affirmative verdict — the status-green tier.
    println!(
        "{}",
        crate::output::ok_line("sound off (no processes remain; the tap stays attached)")
    );
}
