// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

//! The narrow unprivileged-posture law (night-cyber-blade-4).
//!
//! The control-plane decision facts, and NOTHING else — the resident
//! player's door into the posture law. [`PostureFacts`] carries the
//! SAME decision bodies the full `kernel::probe()` report delegates
//! to ([`KernelReport::posture`] feeds the report's own fields into
//! this law), so the two doors cannot drift; only the READING
//! differs:
//!
//! - the full probe (the one-shot verbs' door: doctor, attach
//!   preflight) streams the multi-megabyte vmlinux BTF through a
//!   bounded window, walks the kprobe blacklist, and reads lockdown —
//!   the BTF fact IS the product there;
//! - the narrow probe (the player's door) reads three bounded /proc
//!   files and never touches the BTF stream. The player is the ONE
//!   process that stays resident while sound plays; its startup sets
//!   the process's kernel high-water mark (VmHWM — the mark holds the
//!   maximum forever, even after the memory is freed), and the
//!   realtime resource contract gates that mark against the owner's
//!   realtime precision bar (< 5 MB). A whole-blob read here would
//!   spend the contract's entire budget on one one-shot allocation —
//!   the first CI round measured exactly that shape live (player RSS
//!   5384 kB steady, VmHWM 10912 kB, the gap the blob's size).
//!
//! The pure gate-era inputs live here too (the narrowed-gate law, the
//! sysctl parser, the boot-param lock parser) — one theme per file,
//! the no-mercy split the tree's LOC cap asked for; `kernel.rs`
//! re-exports them so every existing path stays stable.

/// The first kernel whose unprivileged-bpf sysctl gate covers object
/// creation only: 5.19 (measured from the mainline source — see
/// [`narrowed_unpriv_gate`]).
pub const NARROWED_UNPRIV_GATE: (u32, u32) = (5, 19);

/// The pure gate-era law: does this kernel narrow the
/// unprivileged-bpf sysctl gate to the object-creation commands?
///
/// Measured from the mainline source, not remembered (night-ebpf-era-1):
/// v5.15 through v5.18 put `if (sysctl_unprivileged_bpf_disabled &&
/// !bpf_capable()) return -EPERM;` at the head of `__sys_bpf` — every
/// plain-user bpf() call dies, element ops on an already-pinned map
/// included. v5.19 replaced it with `capable = bpf_capable() ||
/// !sysctl_unprivileged_bpf_disabled;` feeding the creation commands
/// only (the kernel's own intent comment names the shape), and v6.5
/// moved the two checks into `map_create` and `bpf_prog_load` — same
/// semantics, with pinned-fd element ops governed by
/// `map_get_sys_perms` (FMODE_CAN_READ / FMODE_CAN_WRITE) at every
/// era since. An unparsable release reads conservative (false):
/// never guess an era the kernel did not state.
pub fn narrowed_unpriv_gate(parsed: Option<(u32, u32)>) -> bool {
    match parsed {
        Some((major, minor)) => {
            major > NARROWED_UNPRIV_GATE.0
                || (major == NARROWED_UNPRIV_GATE.0 && minor >= NARROWED_UNPRIV_GATE.1)
        }
        None => false,
    }
}

/// The pure unprivileged-bpf law: parse the sysctl file's contents
/// into the raw posture value. Empty or malformed content reads as 0
/// (allowed) — a probe must never invent a lock it cannot witness,
/// and the gate's own bounds keep the real values at 0, 1 or 2.
pub fn parse_unpriv_bpf_disabled(raw: &str) -> u8 {
    raw.trim().parse::<u8>().unwrap_or(0)
}

/// The pure boot-param lock law (night-dinner-3): does the kernel
/// command line carry the one parameter shape that plants a value of
/// 2 the sysctl cannot undo this boot? An exact whole-token match —
/// `bpf.unprivileged_bpf_disabled=1` or a stray prefix must not read
/// as the lock. The runtime-default 2 (the Debian 13 shape the
/// doctor used to mislabel "locked") carries no such token, which is
/// exactly what the live session proved: the write of 0 took.
pub fn unpriv_bpf_locked_by_boot_param(cmdline: &str) -> bool {
    cmdline
        .split_whitespace()
        .any(|token| token == "bpf.unprivileged_bpf_disabled=2")
}

/// The narrow unprivileged-posture probe: the control-plane decision
/// facts, and NOTHING else — three bounded /proc reads.
#[derive(Debug, Clone, Copy)]
pub struct PostureFacts {
    /// The parsed kernel release (the gate-era input).
    pub parsed: Option<(u32, u32)>,
    /// The raw unprivileged-bpf sysctl value.
    pub unpriv_bpf_disabled: u8,
    /// The cmdline boot-param lock behind a raw 2 (night-dinner-3).
    pub unpriv_bpf_boot_locked: bool,
}

impl PostureFacts {
    /// The narrow probe: `/proc/sys/kernel/osrelease`,
    /// `/proc/sys/kernel/unprivileged_bpf_disabled`, `/proc/cmdline`
    /// — each a bounded read, each degrading to its honest default
    /// when absent (the same degradation contract the full probe
    /// keeps). Never the vmlinux BTF stream, never the blacklist,
    /// lockdown or bpffs walks.
    pub fn probe() -> Self {
        let release = std::fs::read_to_string("/proc/sys/kernel/osrelease")
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        let parsed = crate::session::kernel::parse_kernel_release(&release);
        let unpriv_bpf_disabled =
            std::fs::read_to_string("/proc/sys/kernel/unprivileged_bpf_disabled")
                .map(|s| parse_unpriv_bpf_disabled(&s))
                .unwrap_or(0);
        let cmdline = std::fs::read_to_string("/proc/cmdline").unwrap_or_default();
        Self {
            parsed,
            unpriv_bpf_disabled,
            unpriv_bpf_boot_locked: unpriv_bpf_locked_by_boot_param(&cmdline),
        }
    }

    /// The posture law's allowed half — the sysctl at 0 allows the
    /// plain user's bpf() calls; root is never gated here (the gate
    /// keys on capability, not the sysctl).
    pub fn unpriv_bpf_allowed(&self) -> bool {
        self.unpriv_bpf_disabled == 0
    }

    /// The posture law's ops half: may THIS caller talk to the
    /// pinned control plane? Root is never gated; the sysctl at 0
    /// gates nothing; and from 5.19 the sysctl at 1 or 2 gates object
    /// CREATION only — the verbs create nothing, so the pinned-fd ops
    /// ride `map_get_sys_perms`, the pinned file's own permissions.
    /// On 5.15 through 5.18 the dispatch gate refuses every
    /// plain-user bpf() call, and the honest answer stays the
    /// refusal.
    pub fn unpriv_map_ops_allowed(&self, euid_is_root: bool) -> bool {
        euid_is_root || self.unpriv_bpf_allowed() || narrowed_unpriv_gate(self.parsed)
    }

    /// The posture law's verdict half — the doctor's posture line, a
    /// pure function of the raw value, the boot-param fact, and the
    /// gate era. Every arm carries the substring the E2E engine pins
    /// ("unprivileged bpf") — do not reword it away. The
    /// transition-law wording is the mainline handler's own (measured
    /// at 5.15, 5.18 and master: `locked_state` keys on 1 only — 1 is
    /// the permanent lock, a 2 is root-writable to 0 on every era),
    /// which is why the old "boot-param 2 = unflippable" claim is
    /// gone: mainline honors no such parameter, and the verdict now
    /// tells the operator to run the write as the test instead of
    /// trusting a model.
    pub fn unpriv_bpf_verdict(&self) -> String {
        // The verb consequence each era owes the plain user: the
        // narrowed gate leaves the pinned-fd ops to the file
        // permissions; the dispatch era refuses every plain-user
        // call outright.
        let verb_line = if narrowed_unpriv_gate(self.parsed) {
            "the narrowed gate (5.19+) leaves the pinned-map ops to file \
             permissions: the verbs still run as a plain user"
        } else {
            "this kernel's gate covers every plain-user bpf() call: the verbs \
             cannot run as a plain user"
        };
        match self.unpriv_bpf_disabled {
            0 => "unprivileged bpf: allowed — the control-plane verbs run as a plain user"
                .to_string(),
            1 => format!(
                "unprivileged bpf: disabled (1) — the permanent lock (the handler accepts \
                 no transition back to 0); {verb_line}"
            ),
            2 => {
                let boot_note = if self.unpriv_bpf_boot_locked {
                    " — the cmdline carries bpf.unprivileged_bpf_disabled=2; mainline \
                     honors no such parameter and the handler locks only at 1, so the \
                     write of 0 is still the test"
                } else {
                    ""
                };
                format!(
                    "unprivileged bpf: disabled (2) — the distro's default posture\
                     {boot_note}; root may write 0 over it this boot: sudo sysctl -w \
                     kernel.unprivileged_bpf_disabled=0; {verb_line}"
                )
            }
            other => format!(
                "unprivileged bpf: disabled ({other}) — the kernel refuses unprivileged bpf()"
            ),
        }
    }

    /// The posture law's refusal half — the classified refusal the
    /// control-plane surfaces print, not the misleading "not
    /// attached" shape an EPERM surfaces as. The message carries the
    /// substring the E2E battery pins ("unprivileged bpf") — do not
    /// reword it without the engine's sm_audio.py.
    pub fn unpriv_map_ops_refusal(&self, euid_is_root: bool) -> Option<String> {
        if self.unpriv_map_ops_allowed(euid_is_root) {
            return None;
        }
        Some(format!(
            "{}\n  tip: the pins stay readable after `sudo zylaxion attach`, but this \
             kernel's dispatch-era gate refuses every plain-user map op while the \
             sysctl sits at 1 or 2 — root can open it: sudo sysctl -w \
             kernel.unprivileged_bpf_disabled=0 (or see `zylaxion doctor`)",
            self.unpriv_bpf_verdict()
        ))
    }
}

#[cfg(test)]
#[path = "../../test/session/posture_tests.rs"]
mod tests;
