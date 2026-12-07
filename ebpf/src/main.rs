// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

// night-depth-hardening-3 (the zelynic lineage): every unsafe block
// names its own safety argument — the audit's score law, wired as a
// gate so the discipline cannot rot back.
#![deny(clippy::undocumented_unsafe_blocks)]
// night-arc-gems.2: the zero-warning law is UNCONDITIONAL — every
// build of the kernel-side tap fails on the first warning. The gate
// now lives in the crate root, not in the environment
// (night-strict-warnings-1's env-gated cfg is gone).
#![deny(warnings)]
//
// zylaxion eBPF tap, the pure-Rust BPF source (night-improve-23;
// night-improve-25 restores the approved plan: a passive kernel-side
// probe on the exported input_event() function — there is no C twin,
// the aya-ebpf program IS the production source, the zelynic lineage
// precedent).
//
// One body, two attach programs, one job: watch the kernel's input
// core deliver keyboard events and — ONLY while the sound is enabled
// and the key is mapped — publish a 16-byte record to a ring buffer
// the stateless player drains. Everything the old daemon did in
// userspace (config watching, PID files, IPC, seat capture) is
// replaced by three pinned maps and this tap:
//
//   control  (Array<u32>)   — the control plane: enabled flag,
//                             preset id, volume percent, player pid,
//                             player state, tap kind. The kernel reads
//                             slot enabled; the player and the CLI
//                             read/write the rest. Introspectable
//                             with stock bpftool.
//   keymap   (HashMap<u32,u32>) — the sound intent: keycode → sound
//                             class, written by the CLI at preset
//                             load. Unmapped keys (mouse buttons,
//                             everything the preset does not sound)
//                             die HERE, in the kernel — the player
//                             is never woken for them.
//   events   (RingBuf)      — the event stream: press and release
//                             records the player drains via epoll.
//   stats    (Array<AtomicU64>) — per-keycode press counters plus a
//                             total slot, accumulated in the kernel
//                             at zero userspace cost (the typing
//                             telemetry lane).
//
// The tap is PASSIVE by construction: a probe on the exported
// input_event() function takes nothing away from the input path — no
// evdev grab, no /dev/input access, no udev rules, no interference
// with libinput or the compositor, and device hotplug/suspend/resume
// never matter because no device fd exists.
//
// The two programs (the loader picks, in order — see
// src/ebpf/loader/, the attach chain):
//
//   fentry/input_event   BPF_PROG_TYPE_TRACING on input_event() via
//                        the BTF trampoline. Zero-overhead. Requires
//                        CONFIG_DEBUG_INFO_BTF=y and input_event
//                        present in vmlinux BTF (aya resolves the
//                        attach_btf_id at load time from
//                        /sys/kernel/btf/vmlinux).
//   kprobe/input_event   BPF_PROG_TYPE_KPROBE on the same symbol via
//                        pt_regs. Works without BTF. The same program
//                        also serves the kprobe/input_handle_event
//                        fallback (the loader passes the symbol at
//                        attach time).
//
// Both wrappers read the same four arguments through the one shim
// (src/ebpf/args.rs, included below via #[path] — single source,
// userspace-tested) and funnel into the one tap() body. The argument
// ABI is the function's own prototype, drivers/input/input.c, stable
// across the verified 5.15 floor and every kernel since:
//
//   void input_event(struct input_dev *dev, unsigned int type,
//                    unsigned int code, int value)
//
// Deliberate behavioral deltas versus the old libinput capture
// (documented, not accidents):
//   1. Autorepeat (value 2) never sounds. libinput suppressed
//      kernel repeats for clients too, so the audible behavior is
//      identical — the tap now enforces it in the kernel.
//   2. Mouse buttons (BTN_* keycodes, >= 0x100) never sound. The
//      keymap carries keyboard keys only; a keyboard sound tool not
//      sounding on mouse clicks is the correct posture, and the
//      filter runs in the kernel for free.
//
// Map update discipline: the stats counters ride 64-bit BPF_ATOMIC
// fetch-add (the zelynic NIGHT-improve-29 lost-update lesson — the
// BPF ISA has RMW atomics but no atomic load/store, so the counters
// are core AtomicU64 and the program performs no plain shared-field
// access on its update path). The atomic RMW instructions require
// cpu v3 bytecode (see .cargo/config.toml) — Linux 5.12+, under the
// verified 5.15 floor.
//
// Build: cd ebpf && cargo build --release
#![no_std]
#![no_main]

use core::sync::atomic::{AtomicU64, Ordering};

use aya_ebpf::{
    helpers::bpf_ktime_get_ns,
    macros::{fentry, kprobe, map, socket_filter},
    maps::{Array, HashMap, RingBuf},
    programs::{FEntryContext, ProbeContext, SkBuffContext},
};

// The argument shim, single-sourced: the userspace crate owns the
// file (so its tests run in every gate lane) and this crate compiles
// the very same bytes via #[path]. See src/ebpf/args.rs for the
// contract and the discipline.
#[path = "../../src/ebpf/args.rs"]
mod args;

use args::InputEventArgs;

// The notice schema, single-sourced the same way: the userspace crate
// owns the file and this crate compiles the same bytes. See
// src/ebpf/notice.rs for the contract and the kernel-produces law.
#[path = "../../src/ebpf/notice.rs"]
mod notice;

/// EV_KEY from linux/input-event-codes.h — the only event type that
/// sounds.
const EV_KEY: u32 = 0x01;

/// Control map slots (the index contract with the userspace loader
/// — src/ebpf/loader/ reads and writes the same slots; keep both
/// sides in lockstep).
pub mod control_slots {
    /// 1 while the sound is on. The kernel gate reads ONLY this slot.
    pub const ENABLED: u32 = 0;
    /// Registry index of the active preset (userspace-resolved).
    pub const PRESET_ID: u32 = 1;
    /// Master volume, percent of the compiled default gain.
    pub const VOLUME_PCT: u32 = 2;
    /// The player process pid (the "pidfile" lives in the kernel now).
    pub const PLAYER_PID: u32 = 3;
    /// Player lifecycle: 0 idle, 1 starting, 2 running, 3 failed.
    pub const STATE: u32 = 4;
    /// Which attach-chain step owns the live tap (night-improve-25):
    /// 0 fentry:input_event, 1 kprobe:input_event,
    /// 2 kprobe:input_handle_event. Written once by the loader at
    /// attach; the kernel never reads it (userspace-only slot, the
    /// same posture as PRESET_ID and VOLUME_PCT).
    pub const TAP_KIND: u32 = 5;
    /// The notice relay's argument channel (night-frontier-Z2 B1):
    /// the writer writes kind then value here, then drives the relay
    /// once. These two slots are the RELAY's arguments, not state —
    /// the truth remains slots 0..=5; a foreign or stale pair
    /// produces a notice whose kind the relay's sanity gate refuses.
    pub const REQUEST_KIND: u32 = 6;
    /// The relay's second argument (see REQUEST_KIND).
    pub const REQUEST_VALUE: u32 = 7;
}

/// The stats slot that counts every press (per-keycode counters ride
/// slots 0..=255).
pub const STATS_TOTAL: u32 = 256;

/// The ring buffer record — layout contract with the userspace
/// player (src/ebpf/loader/mod.rs KeyRingEvent). 24 bytes, 8-aligned:
/// repr(C) puts ts_us at 0 and the three u32s at 8/12/16, with four
/// trailing pad bytes — the identical shape on both sides is the
/// contract (same repr, same field order, same Rust ABI).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyRingEvent {
    /// CLOCK_MONOTONIC microseconds (bpf_ktime_get_ns / 1000) — the
    /// same clock and unit the old libinput path stamped.
    pub ts_us: u64,
    /// The evdev keycode (e.g. KEY_A = 30).
    pub keycode: u32,
    /// 1 = press, 0 = release (autorepeat is filtered in-kernel).
    pub value: u32,
    /// The keymap sound class (0 = the default class for now — the
    /// per-key tuning lane is reserved, not wired).
    pub slot: u32,
}

// The static names ARE the userspace contract (the loader opens each
// map by name), so they stay lowercase exactly like the object's
// symbols; the allow attribute suppresses the non-upper-case globals
// lint for that reason.

#[allow(non_upper_case_globals)]
#[map]
static control: Array<u32> = Array::with_max_entries(8, 0);

#[allow(non_upper_case_globals)]
#[map]
static keymap: HashMap<u32, u32> = HashMap::with_max_entries(512, 0);

#[allow(non_upper_case_globals)]
#[map]
// night-cyber-blade-4: 32768 bytes — the resource contract's smaps
// decomposition measured the player's ring mmap footprint at 152 kB
// (both ringbufs plus the touched data pages the active window
// writes), and the owner's 5 MB precision bar pays that too. Half
// the size still holds 1300+ records of burst headroom at the
// LTS storm's peak rate (the player drains continuously; the
// realistic occupancy need is milliseconds), and the kernel-side
// allocation halves with it.
static events: RingBuf = RingBuf::with_byte_size(32768, 0);

#[allow(non_upper_case_globals)]
#[map]
static stats: Array<AtomicU64> = Array::with_max_entries(257, 0);

/// The notice ring (night-frontier-Z2 B1): the control plane's
/// second ringbuf, pinned at attach beside the others. The producer
/// is the notice relay (the ONLY producer a ringbuf has — the
/// producer pages are read-only to userspace on every kernel); the
/// watcher polls the fd and re-reads the control map as authority.
/// night-strict-warnings-1: the map name is EXPLICIT here — the
/// loader takes the map by the literal "notices" (chain.rs's
/// take_map), so the static's Rust name answers to the lint law
/// while the ELF map name stays the pinned contract.
#[map(name = "notices")]
static NOTICES: RingBuf = RingBuf::with_byte_size(4096, 0);

/// The fentry program (the chain's primary step): the BTF trampoline
/// calls this at input_event()'s entry with the arguments exposed as
/// register-width slots. Section `fentry/input_event` — the loader
/// resolves the attach_btf_id from vmlinux BTF at load time.
#[fentry(function = "input_event")]
fn fentry_input_event(ctx: FEntryContext) -> i32 {
    // The one unsafe block lives inside `tap` — see its contract
    // note. The verifier re-proves the whole body at load time.
    tap(fentry_args(&ctx))
}

/// The kprobe program (the chain's fallback steps): the kernel calls
/// this at the probe point with a pt_regs carrying the same four
/// arguments in PARM1..PARM4. Section `kprobe/input_event` — the
/// attach symbol is a loader-side parameter, so the same program
/// also serves the kprobe:input_handle_event alternate.
#[kprobe(function = "input_event")]
fn kprobe_input_event(ctx: ProbeContext) -> i32 {
    // Extraction failure (a pt_regs with fewer than 4 argument
    // registers — impossible on every supported arch, but the read
    // is an Option) drops the event: never fail the input path.
    match kprobe_args(&ctx) {
        Some(a) => tap(a),
        None => 0,
    }
}

/// The notice relay (night-frontier-Z2 B1): the control plane's
/// kernel-side producer. A CLI verb writes kind and value into the
/// control map's two request slots, then drives this program with
/// ONE BPF_PROG_TEST_RUN; it reads the slots, sanity-gates the kind,
/// stamps bpf_ktime_get_ns, and publishes the 16-byte record into
/// the pinned notices ring — the wake the watcher polls for.
///
/// The transport is the MAP, not the packet, and the reason is
/// evidence-first: the first CI leg rejected the packet-reading
/// shape at the verifier with the reason beyond the captured log
/// tail, while the helpers this shape uses are the BASE set (map
/// lookup, ktime, ringbuf — every one read back from the 5.15
/// source, `bpf_base_func_proto`) the tap itself already proves.
/// The program never touches the skb context at all, so the
/// verifier's whole job here is the three helpers plus one stack
/// write. It is a socket filter for the same honest reason as
/// before: aya loads the `socket` section natively and every floor
/// kernel (5.15+) answers TEST_RUN for the type.
///
/// The tap body is untouched; this program never runs on the input
/// path (it only ever runs when a verb explicitly drives it),
/// publishes ONLY sound-setting fields, and returns 0 (the filter
/// verdict nobody consumes — the record is the result, not the
/// code). The context binding stays in the signature (aya's
/// socket_filter contract) and takes the `_` prefix honestly —
/// night-strict-warnings-1: the zero-warning law flags the binding
/// this program provably never touches.
#[socket_filter]
fn notice_relay(_ctx: SkBuffContext) -> i64 {
    // The one unsafe block, the same contract as `tap`: aya-ebpf's
    // helper calls are unsafe fns; every operation is bounds-checked
    // (the lookups return Options, the reservation returns an
    // Option) and the verifier re-proves the body at load time.
    // SAFETY: every aya-ebpf helper call inside is the API's own
    // unsafe surface, driven only on Option-checked values (map
    // lookups, the ringbuf reservation); the verifier re-proves the
    // whole body at load time before it can ever run.
    unsafe {
        let Some(kind_ref) = control.get(control_slots::REQUEST_KIND) else {
            return 0;
        };
        let kind = *kind_ref;
        let Some(value_ref) = control.get(control_slots::REQUEST_VALUE) else {
            return 0;
        };
        let value = *value_ref;
        // The sanity gate: only the three sound-setting kinds ring.
        // A foreign or stale pair dies here — the ring never carries
        // a kind the watcher's contract does not name.
        if kind == 0 || kind > notice::KIND_VOLUME {
            return 0;
        }
        // A failed reservation (the watcher stalled longer than 4 KiB
        // of control changes) drops the notice silently: the next
        // heartbeat re-reads the map anyway, so a lost wake degrades
        // the latency, never the correctness.
        if let Some(mut entry) = NOTICES.reserve::<notice::ControlNotice>(0) {
            entry.write(notice::ControlNotice {
                ns: bpf_ktime_get_ns(),
                kind,
                value,
            });
            entry.submit(0);
        }
        0
    }
}

/// The fentry lane's extraction: the trampoline's typed argument
/// slots, read through the same shim the kprobe lane uses. The reads
/// are the aya-ebpf API contract (slot array in, value out — the
/// trampoline guarantees the slot count matches the function's
/// prototype, which the BTF that loaded this program vouches for).
fn fentry_args(ctx: &FEntryContext) -> InputEventArgs {
    InputEventArgs::from_btf_slots(ctx.arg(0), ctx.arg(1), ctx.arg(2), ctx.arg(3))
}

/// The kprobe lane's extraction: PT_REGS_PARM1..PARM4, read through
/// the same shim. `None` means the register bank was short (a
/// contract violation this program cannot recover from — drop the
/// event, return 0).
fn kprobe_args(ctx: &ProbeContext) -> Option<InputEventArgs> {
    Some(InputEventArgs::from_pt_regs(
        ctx.arg::<u64>(0)?,
        ctx.arg::<u64>(1)?,
        ctx.arg::<u64>(2)?,
        ctx.arg::<u64>(3)?,
    ))
}

/// The tap body — written once, called by both programs. Every
/// aya-ebpf call inside (map reads, the ktime helper) is an `unsafe
/// fn` — the unsafe block below is that API contract, nothing more:
/// every operation is bounds-checked (map lookups return Option) and
/// the verifier re-proves the whole thing at load time anyway.
fn tap(a: InputEventArgs) -> i32 {
    // SAFETY: the tap body's helper calls are aya-ebpf's own unsafe
    // surface, driven only on bounds-checked reads (the args shim
    // returns Options); the verifier re-proves the body at load time.
    unsafe {
        // EV_KEY (0x01) is the only event type that sounds; the
        // shim already narrowed the register values to the C
        // argument widths.
        if a.kind != EV_KEY {
            return 0;
        }

        // Press (1) and release (0) sound; autorepeat (2) never did —
        // the libinput parity rule, now enforced in the kernel.
        if a.value > 1 {
            return 0;
        }

        // The kernel-side gate: with the switch off, NOTHING wakes
        // the player — no ringbuf reservation, no wakeup, no stats.
        // The whole cost is this branch.
        let Some(enabled) = control.get(control_slots::ENABLED) else {
            return 0;
        };
        if *enabled != 1 {
            return 0;
        }

        // The keymap is the sound intent: only mapped keycodes
        // produce events (keyboard keys are written at preset load;
        // mouse buttons and everything else die here).
        let Some(&slot) = keymap.get(&a.code) else {
            return 0;
        };

        if a.value == 1 {
            // Press counters — 64-bit BPF_ATOMIC fetch-add (SMP-safe;
            // the repo-local target spec enables atomic-cas at cpu
            // v3). Array::get bounds-checks, so a keycode past the
            // table is simply uncounted, never a fault.
            if let Some(counter) = stats.get(a.code) {
                counter.fetch_add(1, Ordering::Relaxed);
            }
            if let Some(counter) = stats.get(STATS_TOTAL) {
                counter.fetch_add(1, Ordering::Relaxed);
            }
        }

        // Publish to the ring buffer. A failed reservation (buffer
        // full — the player stalled longer than 64 KiB of keystrokes)
        // drops the event silently: a missed click sound is always
        // preferable to blocking the input path. The reservation
        // derefs to MaybeUninit — write() completes the record before
        // submit().
        if let Some(mut entry) = events.reserve::<KeyRingEvent>(0) {
            entry.write(KeyRingEvent {
                ts_us: bpf_ktime_get_ns() / 1000,
                keycode: a.code,
                value: a.value as u32,
                slot,
            });
            entry.submit(0);
        }

        0
    }
}

#[cfg(not(test))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

// The license section must stay the literal string "GPL": the kernel
// verifier's gpl-only helper gate matches that family of strings, and
// an "AGPL" spelling is not on its list — a mismatch here would fail
// the program at load time on a real host. This is the kernel's
// naming convention for helper access, not the project's license:
// zylaxion's source carries both doors (AGPL-3.0-only, or the
// Commercial License for closed-source use), and the string below is
// the knob that unlocks the gpl-only helpers the tap needs.
#[unsafe(no_mangle)]
#[unsafe(link_section = "license")]
static LICENSE: [u8; 4] = *b"GPL\0";
