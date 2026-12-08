// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

//! The narrow unprivileged-posture law (night-cyber-blade-4).
//!
//! The control-plane decision facts, and NOTHING else — the resident
//! player's door into the posture law. [`PostureFacts`] carries the
//! SAME decision bodies the full `kernel::probe()` report delegates
//! to ([`crate::session::kernel::KernelReport`]'s posture bridge feeds
//! the report's own fields into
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
//! The pure gate-era inputs stay in kernel.rs (std-only, the fuzz
//! include law); this file imports them and carries the narrow door —
//! one theme per file, the no-mercy split the tree's LOC cap asked
//! for.

// The pure inputs the law consumes stay in kernel.rs (std-only — the
// fuzz include law keeps every included file crate-import-free, and
// the full probe() reads them too). This file imports them; the
// player imports the door from here.
use super::kernel::{
    narrowed_unpriv_gate, parse_unpriv_bpf_disabled, unpriv_bpf_locked_by_boot_param,
};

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

/// The full report's door into the SAME law: the posture view of
/// [`crate::session::kernel::KernelReport`], the report's own fields fed into
/// [`PostureFacts`]' decision bodies. One law, two doors — this impl
/// lives HERE, not in kernel.rs, so the included-file law stays
/// honest (kernel.rs compiles standalone in the fuzz harnesses with
/// zero cross-module references; this file is crate-internal and
/// never path-included).
impl super::kernel::KernelReport {
    /// The posture view of this report: the decision facts copied
    /// from the report's own fields. Crate-visible so the session
    /// test tree can pin the door equivalence directly.
    pub(crate) fn posture(&self) -> PostureFacts {
        PostureFacts {
            parsed: self.parsed,
            unpriv_bpf_disabled: self.unpriv_bpf_disabled,
            unpriv_bpf_boot_locked: self.unpriv_bpf_boot_locked,
        }
    }

    /// The era-aware ops law: may THIS caller talk to the pinned
    /// control plane — a bpffs file open (`BPF_OBJ_GET`), element ops
    /// on that fd, the events ring consumed through its mmap? Root is
    /// never gated; the sysctl at 0 gates nothing
    /// ([`PostureFacts::unpriv_bpf_allowed`]); and from 5.19 the
    /// sysctl at 1 or 2 gates object CREATION only — the verbs create
    /// nothing, so the pinned-fd ops ride `map_get_sys_perms`, the
    /// pinned file's own permissions. On 5.15 through 5.18 the
    /// dispatch gate refuses every plain-user bpf() call, and the
    /// honest answer stays the refusal.
    pub fn unpriv_map_ops_allowed(&self, euid_is_root: bool) -> bool {
        self.posture().unpriv_map_ops_allowed(euid_is_root)
    }

    /// The doctor's posture line — a pure function of the raw value,
    /// the boot-param fact, and the gate era. Every arm carries the
    /// substring the E2E engine pins ("unprivileged bpf") — do not
    /// reword it away. The transition-law wording is the mainline
    /// handler's own (measured at 5.15, 5.18 and master:
    /// `locked_state` keys on 1 only — 1 is the permanent lock, a 2
    /// is root-writable to 0 on every era), which is why the old
    /// "boot-param 2 = unflippable" claim is gone: mainline honors no
    /// such parameter, and the verdict now tells the operator to run
    /// the write as the test instead of trusting a model.
    pub fn unpriv_bpf_verdict(&self) -> String {
        self.posture().unpriv_bpf_verdict()
    }

    /// The kernel-policy gate for every surface that must talk to the
    /// pinned control plane (night-badas-4 round 5, the era split
    /// night-ebpf-era-1): when the kernel refuses this caller's map
    /// ops ([`Self::unpriv_map_ops_allowed`]), the honest answer is
    /// the classified refusal, not the misleading "not attached"
    /// shape an EPERM surfaces as. The message carries the substring
    /// the E2E battery pins ("unprivileged bpf") — do not reword it
    /// without the engine's sm_audio.py.
    pub fn unpriv_map_ops_refusal(&self, euid_is_root: bool) -> Option<String> {
        self.posture().unpriv_map_ops_refusal(euid_is_root)
    }
}

/// Cap glibc's malloc at ONE arena (soft and hard, like the player's
/// coredump limit): `mallopt(M_ARENA_MAX, 1)`. Must run BEFORE any
/// thread exists — an arena cap set after arenas spawned does not
/// merge them back. Best-effort: a failure (a libc without the
/// tunable, an exotic sandbox) is logged, never fatal — the startup
/// continues on whatever arena posture the host provides.
///
/// The call is a glibc surface — musl's allocator carries no mallopt
/// tunable, so the musl shape would fail to compile the call outright
/// (the reproducible chain's static musl lane, night-ci-repair-1).
/// The house `target_env` gate (src/info/build.rs) splits the pair:
/// the gnu target compiles the call, the musl target logs the same
/// best-effort law at startup.
///
/// SAFETY: mallopt takes two plain C ints and carries no pointers;
/// the constants mirror glibc's malloc.h (M_ARENA_MAX = -8) so the
/// call needs no libc crate feature gate.
pub(crate) fn cap_malloc_at_one_arena() {
    #[cfg(target_env = "gnu")]
    {
        const M_ARENA_MAX: i32 = -8;
        // SAFETY: a pure configuration call — two ints in, an int out,
        // no memory ownership anywhere; the process-wide allocator state
        // is the documented subject of the tunable.
        let rc = unsafe { libc::mallopt(M_ARENA_MAX, 1) };
        if rc == 0 {
            log::warn!(
                "malloc single-arena posture refused by libc — the startup \
                    continues on the host's default arena law"
            );
        }
    }
    #[cfg(not(target_env = "gnu"))]
    {
        log::warn!(
            "malloc single-arena posture: no mallopt tunable on this libc — \
                    the startup continues on the host's default arena law"
        );
    }
}

#[cfg(test)]
#[path = "../../test/session/posture_tests.rs"]
mod tests;
