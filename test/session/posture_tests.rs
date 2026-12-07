// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

// posture_tests.rs — the session/posture.rs pins (night-cyber-blade-4,
// the narrow unprivileged-posture law). Wired via #[path] (the
// zelynic Pattern C test tree). The resident player's door and the
// full report's door share the decision bodies by construction; this
// tree pins the equivalence so a drift is a test failure, not a
// behavior change.

use super::*;

/// One posture shape: (parsed release, sysctl value, boot-param lock).
type PostureShape = (Option<(u32, u32)>, u8, bool);

fn narrow(parsed: Option<(u32, u32)>, disabled: u8, boot_locked: bool) -> PostureFacts {
    PostureFacts {
        parsed,
        unpriv_bpf_disabled: disabled,
        unpriv_bpf_boot_locked: boot_locked,
    }
}

fn full(
    parsed: Option<(u32, u32)>,
    disabled: u8,
    boot_locked: bool,
) -> super::super::kernel::KernelReport {
    super::super::kernel::KernelReport {
        release: String::new(),
        parsed,
        btf: false,
        bpffs: false,
        input_tap: String::new(),
        lockdown_readable: false,
        lockdown_blocks_bpf: false,
        unpriv_bpf_disabled: disabled,
        unpriv_bpf_boot_locked: boot_locked,
    }
}

#[test]
fn posture_two_doors_agree_on_every_shape() {
    let shapes: &[PostureShape] = &[
        (Some((5, 15)), 0, false),
        (Some((5, 15)), 1, false),
        (Some((5, 15)), 2, false),
        (Some((5, 15)), 2, true),
        (Some((5, 18)), 2, false),
        (Some((5, 19)), 1, false),
        (Some((6, 8)), 2, true),
        (Some((7, 0)), 0, false),
        (None, 0, false),
        (None, 2, false),
    ];
    for &(parsed, disabled, boot_locked) in shapes {
        let a = narrow(parsed, disabled, boot_locked);
        let b = full(parsed, disabled, boot_locked);
        for root in [false, true] {
            assert_eq!(
                a.unpriv_map_ops_allowed(root),
                b.unpriv_map_ops_allowed(root),
                "ops law drifted (parsed={parsed:?}, disabled={disabled}, root={root})"
            );
            assert_eq!(
                a.unpriv_map_ops_refusal(root),
                b.unpriv_map_ops_refusal(root),
                "refusal law drifted (parsed={parsed:?}, disabled={disabled}, root={root})"
            );
        }
        assert_eq!(
            a.unpriv_bpf_verdict(),
            b.unpriv_bpf_verdict(),
            "verdict law drifted (parsed={parsed:?}, disabled={disabled}, locked={boot_locked})"
        );
        // The allowed law is the sysctl at zero, door-independent.
        assert_eq!(a.unpriv_bpf_allowed(), disabled == 0);
    }
}

#[test]
fn posture_refusal_carries_the_pinned_substring() {
    // The E2E battery pins "unprivileged bpf" inside the refusal —
    // the narrow door must carry the same substring the full door
    // does (sm_audio.py's contract, one law, two doors).
    let locked = narrow(Some((5, 15)), 2, false);
    let refusal = locked
        .unpriv_map_ops_refusal(false)
        .expect("a 5.15 @ 2 refusal");
    assert!(refusal.contains("unprivileged bpf"), "{refusal}");
    // Root is never gated (the gate keys on capability).
    assert!(locked.unpriv_map_ops_refusal(true).is_none());
}

#[test]
fn posture_narrow_probe_reads_only_bounded_facts() {
    // The narrow probe on this machine: whatever the sysctl says, the
    // probe must produce a verdict WITHOUT touching the vmlinux BTF
    // stream (the VmHWM law) — the honest smoke over the live /proc
    // reads. The verdict is whatever the host's facts render; the
    // pin is that the probe returns at all and the law's shape holds.
    let p = PostureFacts::probe();
    let allowed = p.unpriv_bpf_allowed();
    assert_eq!(allowed, p.unpriv_bpf_disabled == 0);
    let _ = p.unpriv_bpf_verdict();
}
