// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

// sig_tests.rs — the commands/sig.rs test pins (the Pattern C test
// tree: every *.rs test file lives under the crate's test/ directory,
// wired via #[path]). The module position is unchanged, so super::*
// still resolves.

use super::*;
use crate::ebpf::attest::DepthStatus;

#[test]
#[cfg_attr(
    miri,
    ignore = "sig_report runs the D3 probe (current_exe/readlink) which Miri isolation refuses - the native CI lane owns it"
)]
fn pristine_build_reports_the_stamped_signature_truth() {
    let (text, verdict) = sig_report(&collect_ladder());
    // The ladder's honesty law (night-netrunner-Z1, the zelynic
    // night-solid-defense-2 shape): the D5 row reports the BUILD's
    // own verified verdict, so a tree on an unsigned HEAD reads
    // `refused` "no GPG signature" (5/6) and a tree whose HEAD is
    // signed by the pinned maintainer key reads AUTHENTIC 6/6 — both
    // are the pristine truth for their build, and the report must
    // never claim otherwise.
    let stamp = crate::info::build::vcs_commit_sig();
    let sig_verified = stamp
        .strip_prefix("verified:")
        .is_some_and(|fpr| fpr == crate::ebpf::attest::PINNED_MAINTAINER_KEY_FPR);
    if sig_verified {
        assert_eq!(verdict, SigVerdict::Authentic, "{text}");
        assert!(
            text.contains("SIGNATURE: AUTHENTIC (6/6 depths verified)"),
            "{text}"
        );
    } else {
        // night-dragon-fly-1: the unsigned class is its own verdict —
        // a missing provenance link, not a modification. The pristine
        // truth mapping: stamp state `unsigned` with every integrity
        // depth passing reads UNSIGNED (5/6) with its own note; every
        // other refusing state (foreign key, bad signature, no-vcs,
        // unstamped) stays TAMPERED — tampering-class or fail-closed,
        // with the verdict line naming the refusing depth and its
        // reason (night-independent-9, the zejtron family shape).
        if crate::ebpf::attest::commit_signature_state(stamp) == "unsigned" {
            assert_eq!(verdict, SigVerdict::Unsigned, "{text}");
            assert!(
                text.contains("SIGNATURE: UNSIGNED (5/6 depths verified)"),
                "an unsigned-commit build reads UNSIGNED, not TAMPERED:\n{text}"
            );
            assert!(
                text.contains("note: an unsigned commit is a missing provenance link, not a"),
                "the unsigned verdict carries its own note:\n{text}"
            );
        } else {
            assert_eq!(verdict, SigVerdict::Tampered, "{text}");
            assert!(
                text.contains("verdict: SIGNATURE: TAMPERED (D5 commit-signature — "),
                "the tampered verdict names the refusing depth (the zejtron \
                 family shape):\n{text}"
            );
        }
        let d5 = text
            .lines()
            .find(|line| line.starts_with("D5 commit-signature"))
            .unwrap_or_else(|| panic!("the D5 row must exist:\n{text}"));
        assert!(
            d5.contains(" refused "),
            "an unstamped-truth build must refuse D5 by name (the family \
             vocabulary — never a bare FAIL):\n{text}"
        );
    }
    for row in [
        "D0 runtime-identity",
        "D1 embedded-marker",
        "D2 anchor-integrity",
        "D3 binary-self-hash",
        "D4 tap-object",
        "D5 commit-signature",
    ] {
        assert!(text.contains(row), "missing depth row {row}:\n{text}");
    }
}

#[test]
#[cfg_attr(
    miri,
    ignore = "sig_report runs the D3 probe (current_exe/readlink) which Miri isolation refuses - the native CI lane owns it"
)]
fn report_names_the_owner_identity() {
    let (text, _) = sig_report(&collect_ladder());
    // night-ux-orion-3: the manifest itself is year-free, so the
    // identity renders year-free verbatim and the contact line
    // materializes the authors layer's bracketed address.
    assert!(
        text.contains("identity    rezky_nightky (oxyzenQ)"),
        "identity field must materialize the masked layers without the claim year:\n{text}"
    );
    assert!(
        !text.contains("(oxyzenQ) 2026"),
        "no line of the report may carry the claim year suffix:\n{text}"
    );
    assert!(
        text.contains("contact     oxyzenQ@proton.me"),
        "contact field must materialize the authors layer's address:\n{text}"
    );
    assert!(
        text.contains("anchor      b3:"),
        "anchor field present:\n{text}"
    );
}

#[test]
#[cfg_attr(
    miri,
    ignore = "UB-poor whole-image file I/O plus a megabyte-scale hash \
        over the harness binary — the native CI lane owns the D3 probe"
)]
fn self_hash_hashes_the_test_image() {
    // In the test build the "running image" is the test harness
    // binary; the only honest invariant available here is that the
    // hash succeeds and is 64 lowercase hex chars (or fails with a
    // named error on exotic hosts — both are honest outcomes).
    match binary_self_hash() {
        Ok(hex) => {
            assert_eq!(hex.len(), 64);
            assert!(
                hex.chars()
                    .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
            );
        }
        Err(e) => assert!(!e.is_empty(), "failure must name a reason"),
    }
}

#[test]
#[cfg_attr(
    miri,
    ignore = "sig_report runs the D3 probe (current_exe/readlink) which Miri isolation refuses - the native CI lane owns it"
)]
fn report_shape_is_stable() {
    let (text, verdict) = sig_report(&collect_ladder());
    assert!(
        text.starts_with("━━━ zylaxion signature — depth matrix ━━━"),
        "the report opens with the family banner frame:\n{text}"
    );
    // The family's row frame (night-independent-9, the zejtron byte
    // shape): the id+name label pads to column 21, the status word
    // follows — `D5 commit-signature  refused` with exactly the
    // sibling's spacing.
    let d5 = text
        .lines()
        .find(|line| line.starts_with("D5 commit-signature"))
        .expect("the D5 row must exist");
    assert!(
        d5.starts_with("D5 commit-signature  "),
        "the row label pads to the family's column shape:\n{d5}"
    );
    assert!(text.contains("verdict: SIGNATURE: "));
    assert!(text.contains("note: the self-hash is a fingerprint"));
    // The tail law (night-sig-tail-1): the text ends AT the digest
    // sentence — no trailing newline of its own, the terminator is
    // print_stdout_line's to add (the -V parity: one '\n' total, not
    // two).
    assert!(
        text.ends_with("it cannot embed its own digest."),
        "the report tail must not carry a bare trailing newline:\n{text:?}"
    );
    assert!(matches!(
        verdict,
        SigVerdict::Authentic | SigVerdict::Unsigned | SigVerdict::Tampered
    ));
}

/// night-netrunner-Z1: the attest-log field line's three render
/// shapes, pinned over constructed verdicts (the pure renderer, no
/// log file needed at the root-owned path).
#[test]
fn attest_log_line_renders_its_three_honest_shapes() {
    use crate::ebpf::attest::log::ChainVerdict;
    // Absent: the honest "attach has not run on this host".
    let absent = ChainVerdict {
        records: 0,
        head: "0".repeat(64),
        intact: true,
        break_line: None,
        reason: "no attestation log on this host (attach has not run)".to_string(),
    };
    let line = attest_log_line(&absent);
    assert!(
        line.starts_with("attest-log  absent — "),
        "the absent shape:\n{line}"
    );
    // Intact: records, head, the reason.
    let intact = ChainVerdict {
        records: 3,
        head: "a".repeat(64),
        intact: true,
        break_line: None,
        reason: "chain intact".to_string(),
    };
    let line = attest_log_line(&intact);
    assert!(
        line.contains("3 records") && line.contains("chain intact"),
        "the intact shape:\n{line}"
    );
    // Broken: the tamper named by line number.
    let broken = ChainVerdict {
        records: 2,
        head: "b".repeat(64),
        intact: false,
        break_line: Some(3),
        reason: "chain broken at line 3: the record's digest does not recompute".to_string(),
    };
    let line = attest_log_line(&broken);
    assert!(
        line.contains("TAMPERED HISTORY at line 3"),
        "the broken shape names the line:\n{line}"
    );
}

// ── the render arms (night-independent-9, the zejtron night-hit-2
// family law): verdict_text and error_line pinned over constructed
// ladders — every class pinnable without a keyring or a patched
// binary. ─────────────────────────────────────────────────────────

/// The honest-partial arm: unavailable depths are named in the
/// AUTHENTIC verdict line, the verified count drops, and the verdict
/// class stays Authentic — an unavailable lane is named, never faked,
/// never refused (the family's no-silent-fallback law).
#[test]
fn verdict_text_names_the_unavailable_depths() {
    let ladder = ladder_with_rows(
        &[
            (
                "embedded-marker",
                DepthStatus::Unavailable,
                "non-linux host",
            ),
            (
                "binary-self-hash",
                DepthStatus::Unavailable,
                "the running image could not be read",
            ),
        ],
        SigVerdict::Authentic,
    );
    assert_eq!(
        ladder.verdict_text(),
        "SIGNATURE: AUTHENTIC (4/6 depths verified; D1, D3 unavailable on this host)"
    );
}

/// The tamper arm: an integrity depth refused, so the verdict names
/// the first refusing depth AND its reason, and the error line names
/// the depth id with the reason (the two zejtron shapes).
#[test]
fn the_tamper_arms_name_the_refusing_depth() {
    let reason = "the masked payload does not recompute the anchor - tampered or fake build";
    let ladder = ladder_with_rows(
        &[("anchor-integrity", DepthStatus::Refused, reason)],
        SigVerdict::Tampered,
    );
    assert_eq!(ladder.verdict, SigVerdict::Tampered);
    assert_eq!(
        ladder.verdict_text(),
        format!("SIGNATURE: TAMPERED (D2 anchor-integrity — {reason})")
    );
    assert_eq!(
        ladder.error_line(),
        format!("SIGNATURE: TAMPERED (D2: {reason})")
    );
}

/// The unsigned arm: the lone D5 refusal with the `unsigned` state
/// reads UNSIGNED with the verified count and its own error sentence
/// naming the missing provenance link — exit 1's message, the exact
/// zejtron bytes.
#[test]
fn the_unsigned_arm_carries_its_own_error_sentence() {
    let ladder = ladder_with_rows(
        &[(
            "commit-signature",
            DepthStatus::Refused,
            "commit 6e0e3dd carries NO GPG signature - the provenance chain stops",
        )],
        SigVerdict::Unsigned,
    );
    assert_eq!(
        ladder.verdict_text(),
        "SIGNATURE: UNSIGNED (5/6 depths verified)"
    );
    assert_eq!(
        ladder.error_line(),
        "SIGNATURE: UNSIGNED (5/6 depths verified) - a missing provenance link, \
         not a modification; releases still bind to signed commits/tags"
    );
}

/// The fail-closed D5 refusal (no-vcs, the snapshot-build shape): a
/// lone refusal whose state is NOT `unsigned` stays TAMPERED — the
/// tool refuses to say AUTHENTIC without VCS evidence, exactly the
/// zejtron behavior the owner's analysis named ("no silent
/// fallback").
#[test]
fn a_no_vcs_snapshot_build_reads_tampered_by_name() {
    let reason = "built from a source snapshot without VCS evidence - the commit \
                  signature cannot be verified here";
    let ladder = ladder_with_rows(
        &[("commit-signature", DepthStatus::Refused, reason)],
        SigVerdict::Tampered,
    );
    assert_eq!(ladder.verdict, SigVerdict::Tampered);
    assert_eq!(
        ladder.verdict_text(),
        format!("SIGNATURE: TAMPERED (D5 commit-signature — {reason})")
    );
    assert_eq!(
        ladder.error_line(),
        format!("SIGNATURE: TAMPERED (D5: {reason})")
    );
}

/// A foreign-signer D5 refusal (the MITM shape) is TAMPERED, never
/// UNSIGNED — the tampering class, named by fingerprint in the
/// reason.
#[test]
fn a_foreign_signer_stays_tampered() {
    let ladder = ladder_with_rows(
        &[(
            "commit-signature",
            DepthStatus::Refused,
            "commit 089badd is signed by 89abcdef01234567 - NOT the pinned maintainer \
             key 9877FF11433117A3",
        )],
        SigVerdict::Tampered,
    );
    assert_eq!(ladder.verdict, SigVerdict::Tampered);
}

/// The test ladder constructor: the six-row ladder with per-name
/// overrides (a pristine-Pass default per row) and an EXPLICIT
/// verdict class (the class is the stamp state's to decide — the
/// renderer tests pin the renderers, the class law itself is pinned
/// by the pristine-build and policy tests). Every fact is
/// name-based, so a constructed ladder obeys the same laws as the
/// real one (the zejtron hand-built-matrix pattern).
fn ladder_with_rows(
    overrides: &[(&'static str, DepthStatus, &str)],
    verdict: SigVerdict,
) -> SigLadder {
    let mut rows = [
        row(
            "runtime-identity",
            DepthStatus::Pass,
            "rezky_nightky (oxyzenQ)",
        ),
        row(
            "embedded-marker",
            DepthStatus::Pass,
            "the masked authors layer binds to the manifest identity",
        ),
        row(
            "anchor-integrity",
            DepthStatus::Pass,
            "b3:00 recomputes from the masked payload",
        ),
        row("binary-self-hash", DepthStatus::Pass, "b3:9f8e7d6c"),
        row(
            "tap-object",
            DepthStatus::Pass,
            "b3:00 recomputes from the embedded tap object",
        ),
        row("commit-signature", DepthStatus::Pass, "verified"),
    ];
    for (name, status, detail) in overrides {
        if let Some(r) = rows.iter_mut().find(|r| r.name == *name) {
            *r = row(name, *status, detail);
        }
    }
    let refused_first = rows
        .iter()
        .find(|r| r.status == DepthStatus::Refused)
        .map(|r| (row_depth_id(r.name), r.name, r.detail.clone()));
    let unavailable = rows
        .iter()
        .filter(|r| r.status == DepthStatus::Unavailable)
        .map(|r| row_depth_id(r.name))
        .collect::<Vec<_>>();
    let verified = rows
        .iter()
        .filter(|r| r.status == DepthStatus::Pass)
        .count();
    SigLadder {
        rows,
        refused_first,
        unavailable,
        verified,
        identity_display: "rezky_nightky (oxyzenQ)".to_string(),
        contact: "oxyzenQ@proton.me".to_string(),
        anchor_hex: "0".repeat(64),
        verdict,
    }
}

fn row(name: &'static str, status: DepthStatus, detail: &str) -> DepthRow {
    DepthRow {
        name,
        status,
        detail: detail.to_string(),
    }
}
