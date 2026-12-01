// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

//! The attach chain and the map planting: walk fentry → kprobe →
//! kprobe-alt, then initialize and pin the control plane, the keymap,
//! and the streaming maps.

use aya::maps::{Array, HashMap};
use aya::programs::{FEntry, KProbe, SocketFilter};
use aya::{Btf, Ebpf};

use crate::ebpf::attach_error::AttachError;
use crate::ebpf::bpf_syscall;
use crate::ebpf::pin;

use super::{FENTRY_PROGRAM, KEYMAP_KEYCODE_DOMAIN, KPROBE_PROGRAM, TapKind, control};

/// Plant everything: walk the chain, then initialize and pin the
/// control plane. Any failure returns a classified [`AttachError`] —
/// the caller's [`super::attach`]'s fail protocol then cleans every
/// pin and plants the marker (this function pins, the caller decides
/// what survives).
pub(super) fn plant(bpf: &mut Ebpf) -> Result<TapKind, AttachError> {
    // ── The chain ────────────────────────────────────────────────────
    let mut chosen: Option<TapKind> = None;
    // The last step's failure — the verdict the operator reads when
    // the chain is exhausted (the per-step INFO log carries every
    // reason along the way).
    let mut last_step_error: Option<AttachError> = None;

    // Step 1: fentry:input_event (BTF trampoline, zero overhead).
    match try_fentry(bpf) {
        Ok(()) => chosen = Some(TapKind::Fentry),
        Err(e) => {
            log::info!("attach chain: fentry:input_event unavailable: {e}");
            last_step_error = Some(e);
        }
    }

    // Steps 2+3: kprobe on input_event, then the alternate symbol.
    // The program loads once; the symbol is an attach-time parameter.
    if chosen.is_none() {
        match load_kprobe_program(bpf) {
            Ok(prog_fd) => {
                for (kind, symbol) in [
                    (TapKind::Kprobe, "input_event"),
                    (TapKind::KprobeAlt, "input_handle_event"),
                ] {
                    match bpf_syscall::create_and_pin_kprobe_link(prog_fd, symbol, pin::PIN_LINK) {
                        Ok(()) => {
                            pin_kprobe_program(bpf)?;
                            chosen = Some(kind);
                            break;
                        }
                        Err(e) => {
                            log::info!("attach chain: kprobe:{symbol} unavailable: {e}");
                            last_step_error = Some(e);
                        }
                    }
                }
            }
            Err(e) => {
                log::info!("attach chain: the kprobe program did not load: {e}");
                last_step_error = Some(e);
            }
        }
    }

    let kind = chosen.ok_or_else(|| last_step_error.unwrap_or(AttachError::SymbolMissing))?;

    // ── The relay (night-frontier-Z2 B1, the load discipline completed) ──
    //
    // EVERY program load completes HERE, before any map leaves the
    // object. `Bpf::load` relocates every program against every map's
    // real fd at parse time (aya's own `relocate_maps` runs inside the
    // load, not inside `Program::load`), so each program's
    // instructions already carry the fd of every map it touches — and
    // a map taken out of the object and dropped CLOSES that fd (aya's
    // own take_map contract: "the returned map will be closed on
    // Drop"). A program loaded afterwards presents the kernel a dead
    // fd at its first map reference and the verifier answers EBADF
    // before executing a single instruction ("fd 4 is not pointing to
    // valid bpf_map", 0 insns processed — the Z2 CI guest named the
    // law on both the 5.15 floor and the archive head). The tap chain
    // above obeys the discipline already; the relay rides it too,
    // `control` included — the redesigned relay reads its argument
    // channel there (slots 6/7, night-frontier-Z2 B1), so the relay's
    // load needs that fd alive as much as the tap chain needs its own.
    {
        let prog: &mut SocketFilter = bpf
            .program_mut(crate::ebpf::loader::RELAY_PROGRAM)
            .ok_or_else(|| AttachError::Unknown {
                detail: format!(
                    "the tap object carries no '{}' program",
                    crate::ebpf::loader::RELAY_PROGRAM
                ),
            })?
            .try_into()
            .map_err(|e| AttachError::Unknown {
                detail: format!(
                    "'{}' is not a socket-filter program: {e}",
                    crate::ebpf::loader::RELAY_PROGRAM
                ),
            })?;
        prog.load().map_err(AttachError::from_program_load)?;
        prog.pin(pin::PIN_PROG_RELAY)
            .map_err(|e| AttachError::PinFailed {
                path: format!("{} ({e})", pin::PIN_PROG_RELAY),
            })?;
    }

    // ── The control plane (unchanged discipline, one new slot) ─────
    //
    // Initialize and pin. The control defaults put the tap in a
    // defined idle posture: sound off, compiled default preset
    // selected, volume 100 percent, no player registered, and the
    // TAP_KIND slot naming the chain step that owns this attachment.
    {
        let map = bpf
            .take_map("control")
            .ok_or_else(|| AttachError::Unknown {
                detail: "the tap object carries no 'control' map".to_string(),
            })?;
        let mut control_map: Array<_, u32> =
            Array::try_from(map).map_err(|e| AttachError::Unknown {
                detail: format!("'control' is not an array map: {e}"),
            })?;
        let default_preset_id = u32::try_from(
            crate::profiles::registry_all()
                .iter()
                .position(|e| e.name == crate::profiles::DEFAULT_PRESET)
                .unwrap_or(0),
        )
        .unwrap_or(0);
        let defaults = [
            (control::ENABLED, 0),
            (control::PRESET_ID, default_preset_id),
            (control::VOLUME_PCT, 100),
            (control::PLAYER_PID, 0),
            (control::STATE, 0),
            (control::TAP_KIND, kind.slot()),
        ];
        for (slot, value) in defaults {
            control_map
                .set(slot, &value, 0)
                .map_err(|e| AttachError::Unknown {
                    detail: format!("control init failed at slot {slot}: {e}"),
                })?;
        }
        control_map
            .pin(pin::PIN_MAP_CONTROL)
            .map_err(|e| AttachError::PinFailed {
                path: format!("{} ({e})", pin::PIN_MAP_CONTROL),
            })?;
    }

    // The keymap: the sound intent. Keyboard keys 1..=255 map to the
    // default sound class; everything else (mouse buttons, vendor
    // keys) stays unmapped and dies in the kernel. The keymap is
    // written ONCE here — preset switches ride the control map's
    // preset slot, not this map.
    {
        let map = bpf.take_map("keymap").ok_or_else(|| AttachError::Unknown {
            detail: "the tap object carries no 'keymap' map".to_string(),
        })?;
        let mut keymap: HashMap<_, u32, u32> =
            HashMap::try_from(map).map_err(|e| AttachError::Unknown {
                detail: format!("'keymap' is not a hash map: {e}"),
            })?;
        for code in KEYMAP_KEYCODE_DOMAIN {
            keymap
                .insert(&code, &0, 0)
                .map_err(|e| AttachError::Unknown {
                    detail: format!("keymap init failed at keycode {code}: {e}"),
                })?;
        }
        keymap
            .pin(pin::PIN_MAP_KEYMAP)
            .map_err(|e| AttachError::PinFailed {
                path: format!("{} ({e})", pin::PIN_MAP_KEYMAP),
            })?;
    }

    // The event stream and the stats table pin as-is (fresh maps are
    // zeroed by the kernel; no initialization needed).
    bpf.take_map("events")
        .ok_or_else(|| AttachError::Unknown {
            detail: "the tap object carries no 'events' map".to_string(),
        })?
        .pin(pin::PIN_MAP_EVENTS)
        .map_err(|e| AttachError::PinFailed {
            path: format!("{} ({e})", pin::PIN_MAP_EVENTS),
        })?;
    bpf.take_map("stats")
        .ok_or_else(|| AttachError::Unknown {
            detail: "the tap object carries no 'stats' map".to_string(),
        })?
        .pin(pin::PIN_MAP_STATS)
        .map_err(|e| AttachError::PinFailed {
            path: format!("{} ({e})", pin::PIN_MAP_STATS),
        })?;

    // ── The notice plane (night-frontier-Z2 B1) ────────────────────
    //
    // The relay LOADED above (every program before any map — the load
    // discipline this file's order enforces); the notices ringbuf pins
    // here beside the streaming maps. The pin holds the map in the
    // kernel, so the object fd may close with the block that drops it.
    bpf.take_map("notices")
        .ok_or_else(|| AttachError::Unknown {
            detail: "the tap object carries no 'notices' map".to_string(),
        })?
        .pin(pin::PIN_MAP_NOTICES)
        .map_err(|e| AttachError::PinFailed {
            path: format!("{} ({e})", pin::PIN_MAP_NOTICES),
        })?;

    Ok(kind)
}

/// Chain step 1: fentry on the exported input_event() function.
///
/// Aya resolves the target's BTF id at LOAD time (Btf::from_sys_fs +
/// the section name), so every BTF fact — no BTF, unreadable BTF, or
/// the symbol absent from it — classifies as
/// [`AttachError::FentryUnavailable`] before the kernel ever sees the
/// program. Map relocations need the map fds still registered in the
/// object, so the program loads BEFORE the maps are taken out.
fn try_fentry(bpf: &mut Ebpf) -> Result<(), AttachError> {
    let btf = Btf::from_sys_fs().map_err(|e| AttachError::FentryUnavailable {
        reason: format!("no usable vmlinux BTF: {e}"),
    })?;
    let prog: &mut FEntry = bpf
        .program_mut(FENTRY_PROGRAM)
        .ok_or_else(|| AttachError::Unknown {
            detail: format!("the tap object carries no '{FENTRY_PROGRAM}' program"),
        })?
        .try_into()
        .map_err(|e| AttachError::Unknown {
            detail: format!("'{FENTRY_PROGRAM}' is not an fentry program: {e}"),
        })?;
    prog.load("input_event", &btf)
        .map_err(AttachError::from_program_load)?;
    use std::os::fd::{AsFd as _, AsRawFd as _};
    let prog_fd = prog
        .fd()
        .map_err(|e| AttachError::Unknown {
            detail: format!("failed to get the loaded program fd: {e}"),
        })?
        .as_fd()
        .as_raw_fd();
    bpf_syscall::create_and_pin_fentry_link(prog_fd, pin::PIN_LINK)?;
    prog.pin(pin::PIN_PROG)
        .map_err(|e| AttachError::PinFailed {
            path: format!("{} ({e})", pin::PIN_PROG),
        })?;
    Ok(())
}

/// Chain steps 2+3 (load half): load the kprobe program once and hand
/// back its raw fd. The symbol is a link-time parameter, not baked
/// into the program — the same binary probes `input_event` and
/// `input_handle_event`.
fn load_kprobe_program(bpf: &mut Ebpf) -> Result<i32, AttachError> {
    let prog: &mut KProbe = bpf
        .program_mut(KPROBE_PROGRAM)
        .ok_or_else(|| AttachError::Unknown {
            detail: format!("the tap object carries no '{KPROBE_PROGRAM}' program"),
        })?
        .try_into()
        .map_err(|e| AttachError::Unknown {
            detail: format!("'{KPROBE_PROGRAM}' is not a kprobe program: {e}"),
        })?;
    prog.load().map_err(AttachError::from_program_load)?;
    use std::os::fd::{AsFd as _, AsRawFd as _};
    let prog_fd = prog
        .fd()
        .map_err(|e| AttachError::Unknown {
            detail: format!("failed to get the loaded program fd: {e}"),
        })?
        .as_fd()
        .as_raw_fd();
    Ok(prog_fd)
}

/// Chain steps 2+3 (pin half): the winning kprobe link is pinned, so
/// the program itself follows it to bpffs.
fn pin_kprobe_program(bpf: &mut Ebpf) -> Result<(), AttachError> {
    let prog: &mut KProbe = bpf
        .program_mut(KPROBE_PROGRAM)
        .ok_or_else(|| AttachError::Unknown {
            detail: format!("the tap object carries no '{KPROBE_PROGRAM}' program"),
        })?
        .try_into()
        .map_err(|e| AttachError::Unknown {
            detail: format!("'{KPROBE_PROGRAM}' is not a kprobe program: {e}"),
        })?;
    prog.pin(pin::PIN_PROG)
        .map_err(|e| AttachError::PinFailed {
            path: format!("{} ({e})", pin::PIN_PROG),
        })?;
    Ok(())
}

/// Chown the pinned files and the pin directory to the desktop user so
/// the unprivileged player and CLI can open them (and DETACH them —
/// the directory carries the unlink permission, night-total-lts-2),
/// then verify the owner can actually
/// WALK to them (night-dinner-3): owning a pin is not reaching a pin —
/// a bpffs mount in mode 0700 (the Debian 13 default; systemd mounts
/// the API filesystem shut) blocks every stat() through
/// `/sys/fs/bpf`, so the hand-over opens the front door by the ONE
/// missing bit — other-execute, never other-read (a user who knows a
/// path may walk it; nobody gains listing, and the pins themselves
/// stay 0600).
///
/// The recipient resolves through [`desktop_recipient`] (the two-lane
/// night-dinner-19 contract, now shared with the failure lane
/// [`hand_error_marker_to_desktop_user`]): the notes and logs name the
/// recipient by role, never by cleartext name (the cleartext-logging
/// law). With no recipient at all the pins stay root-owned and nothing
/// is relaxed — honest about that in the summary.
pub(super) fn hand_pins_to_desktop_user() -> String {
    match desktop_recipient() {
        Ok((entry, lane)) => hand_pins_to(&entry, lane),
        Err(note) => format!(" ({note})"),
    }
}

/// The resolved hand-over recipient, shared by the success lane
/// ([`hand_pins_to_desktop_user`]) and the failure lane
/// ([`hand_error_marker_to_desktop_user`]): the invoking sudo user
/// first (the attach ran under `sudo` — the human who asked for the
/// tap), then the first desktop runtime directory under
/// `/run/user/<uid>`, uid >= 1000, the lowest wins — the boot lane,
/// where the systemd oneshot ran before anyone logged in and the
/// hand-over units fire at the first login. A `$SUDO_USER` that is
/// set but unresolvable does NOT fall through: the invoking identity
/// was named and lost, and hiding that behind a scan would be a lie.
/// `Err` carries the honest no-recipient note verbatim (the caller
/// wraps it in the parenthesized summary shape).
fn desktop_recipient() -> Result<(nix::unistd::User, &'static str), String> {
    if let Ok(user) = std::env::var("SUDO_USER")
        && !user.is_empty()
        && user != "root"
    {
        return match nix::unistd::User::from_name(&user).ok().flatten() {
            Some(entry) => Ok((entry, "")),
            None => {
                Err("the invoking sudo user is not resolvable — pins stay root-owned".to_string())
            }
        };
    }
    match first_desktop_runtime_user() {
        Some((_, entry)) => Ok((entry, " — resolved from /run/user")),
        None => Err(
            "no desktop user to receive the pins — they stay root-owned; \
                      after logging in, `sudo zylaxion attach` hands them over, or the \
                      hand-over unit fires at the first login"
                .to_string(),
        ),
    }
}

/// The failure-lane hand-over (night-depth-hardening-gems-1): a failed
/// attach plants the classified-error marker for the doctor — and the
/// doctor is unprivileged. Before this lane the marker map stayed
/// root-owned behind a root-owned pin directory, so the module's own
/// promise ("the doctor can name the failure after the process is
/// gone") held only for root, exactly on the path the marker exists
/// for. The recipient resolution is the same
/// [`desktop_recipient`] contract the success lane trusts; what gets
/// handed over is the front door (the pin directory, so the marker is
/// reachable) and the marker itself. Honest on every arm: no
/// recipient, or a chown that fails, reads as a note that names it —
/// never as a silent pass.
pub(super) fn hand_error_marker_to_desktop_user() -> String {
    let (entry, lane) = match desktop_recipient() {
        Ok(pair) => pair,
        Err(note) => return format!(" ({note})"),
    };
    let mut handed = 0usize;
    for path in [pin::PIN_DIR, pin::PIN_MAP_ERROR] {
        if std::path::Path::new(path).exists()
            && std::os::unix::fs::chown(
                std::path::Path::new(path),
                Some(u32::from(entry.uid)),
                Some(u32::from(entry.gid)),
            )
            .is_ok()
        {
            handed += 1;
        }
    }
    if handed == 0 {
        return " (the attach-failure marker stays root-owned — the unprivileged doctor \
                 may not read it)"
            .to_string();
    }
    let mut note = format!(
        " (the attach-failure marker owned by the hand-over recipient{lane} — the \
         unprivileged doctor can name the failure)"
    );
    let reach = crate::session::kernel::bpffs_reach(u32::from(entry.uid), u32::from(entry.gid));
    if !reach.root_traversable {
        match relax_bpffs_traversal() {
            Ok(old) => {
                log::info!(
                    "bpffs front door: /sys/fs/bpf was mode {old:o} — set o+x so the \
                     recipient's doctor reaches the failure marker (undo: \
                     sudo chmod o-x /sys/fs/bpf)"
                );
                note.push_str(&format!(
                    " — bpffs mount relaxed o+x for the recipient (was mode {old:o})"
                ));
            }
            Err(e) => {
                log::warn!(
                    "bpffs front door stayed shut: /sys/fs/bpf is not traversable for \
                     the recipient's doctor and the chmod failed: {e} — fix by hand: \
                     sudo chmod o+x /sys/fs/bpf"
                );
            }
        }
    }
    note
}

/// The chown + relax workhorse behind [`hand_pins_to_desktop_user`]:
/// hand every present pin to `entry`, then — when that owner cannot
/// walk the bpffs mount — relax the front door by the one bit. `lane`
/// annotates the summary note with where the recipient came from.
fn hand_pins_to(entry: &nix::unistd::User, lane: &str) -> String {
    let mut handed = 0usize;
    // The pin directory FIRST (night-total-lts-2): unlink permission
    // lives on the containing directory, so a hand-over that stopped at
    // the pin files left the user able to OPEN the pins but never to
    // DETACH them — the unprivileged detach then failed dirty, after it
    // had already killed the player. Owning the directory grants the
    // user create/unlink rights inside it; the pin files stay 0600.
    if std::os::unix::fs::chown(
        std::path::Path::new(pin::PIN_DIR),
        Some(u32::from(entry.uid)),
        Some(u32::from(entry.gid)),
    )
    .is_ok()
    {
        handed += 1;
    }
    for path in pin::ALL_PINS {
        if std::path::Path::new(path).exists()
            && std::os::unix::fs::chown(
                path,
                Some(u32::from(entry.uid)),
                Some(u32::from(entry.gid)),
            )
            .is_ok()
        {
            handed += 1;
        }
    }
    if handed == 0 {
        return " (pin ownership unchanged — unprivileged surfaces may not open them)".to_string();
    }
    let mut note = format!(
        " (pins owned by the hand-over recipient{lane} — unprivileged surfaces can open them)"
    );
    let reach = crate::session::kernel::bpffs_reach(u32::from(entry.uid), u32::from(entry.gid));
    if !reach.root_traversable {
        match relax_bpffs_traversal() {
            Ok(old) => {
                log::info!(
                    "bpffs front door: /sys/fs/bpf was mode {old:o} — set o+x so the \
                     recipient reaches the pins (undo: sudo chmod o-x /sys/fs/bpf)"
                );
                note.push_str(&format!(
                    " — bpffs mount relaxed o+x for the recipient (was mode {old:o})"
                ));
            }
            Err(e) => {
                log::warn!(
                    "bpffs front door stayed shut: /sys/fs/bpf is not traversable for \
                     the recipient and the chmod failed: {e} — the unprivileged verbs will \
                     refuse; fix by hand: sudo chmod o+x /sys/fs/bpf"
                );
            }
        }
    }
    note
}

/// The boot-lane recipient: the first desktop runtime directory under
/// `/run/user` with uid >= 1000 (systemd-logind creates it at the
/// user's first login). Non-numeric entries and the system uid range
/// (the greeter, service accounts) are skipped; on a multi-seat host
/// the lowest uid wins — deterministic, and the common case is one
/// desktop user. A resolvable uid whose passwd entry vanished between
/// the scan and the lookup reads as no recipient: the caller's
/// root-owned note is the honest answer.
fn first_desktop_runtime_user() -> Option<(String, nix::unistd::User)> {
    let mut best: Option<u32> = None;
    for entry in std::fs::read_dir("/run/user").ok()?.flatten() {
        let Ok(uid) = entry.file_name().to_string_lossy().parse::<u32>() else {
            continue;
        };
        if uid < 1000 {
            continue;
        }
        if best.is_none_or(|current| uid < current) {
            best = Some(uid);
        }
    }
    let entry = nix::unistd::User::from_uid(nix::unistd::Uid::from_raw(best?))
        .ok()
        .flatten()?;
    Some((entry.name.clone(), entry))
}

/// Open the bpffs front door by one bit: add other-execute to
/// `/sys/fs/bpf` (night-dinner-3). Returns the previous permission
/// bits for the log. Runs inside attach — root, after the pins were
/// handed to the desktop user — so the relax IS the hand-over's last
/// step, never a standalone lane.
fn relax_bpffs_traversal() -> std::io::Result<u32> {
    use std::os::unix::fs::PermissionsExt;
    let meta = std::fs::metadata("/sys/fs/bpf")?;
    let old = meta.permissions().mode() & 0o7777;
    let mut perms = meta.permissions();
    perms.set_mode(old | 0o001);
    std::fs::set_permissions("/sys/fs/bpf", perms)?;
    Ok(old)
}
