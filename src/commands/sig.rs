// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

//! The `sig` command surface — the six-depth signature report
//! (night-signature-advanced-1, the cosmostrix reference port;
//! night-depth-hardening-Z1 D2 adds the fifth depth, the zejtron
//! night-frontier-Z5 shape; night-netrunner-Z1 adds the sixth, the
//! zelynic night-solid-defense-2 shape).
//!
//! The owner runs sibling tools across the fleet (zejtron and zelynic
//! render the same ladder over their own provenance layers), so
//! `zylaxion sig` renders the same verdict ladder over zylaxion's own
//! provenance layers:
//!
//!   D0  runtime-identity — the masked manifest materializes, carries
//!       the marker and the identity shape.
//!   D1  embedded-marker — the masked authors layer materializes and
//!       binds to the manifest identity (coherent pair).
//!   D2  anchor-integrity — the embedded blake3 anchor recomputes from
//!       the materialized payload (the cryptographic seal).
//!   D3  binary-self-hash — blake3 over the running executable image.
//!   D4  tap-object — the embedded eBPF object re-hashes to the
//!       build-time stamp (night-depth-hardening-Z1 D2): the ring-0
//!       asset joins the self-verification circle.
//!   D5  commit-signature — the commit the binary claims is GPG-signed
//!       by the PINNED maintainer key, verified at build time against
//!       the repo's own pinned public key in an isolated keyring
//!       (night-netrunner-Z1; the policy lives in
//!       [`crate::ebpf::attest`]). This is the row that binds the
//!       provenance claim to the release channel: with the maintainer
//!       key verified out-of-band and releases cut from signed tags,
//!       D5 closes the key → tag → commit → binary chain — the binary
//!       swapped on the wire can no longer replay its claims
//!       unanswered.
//!
//! Numbering note: these D0-D3 are the four VERIFICATION depths
//! (family-parity labels, the owner's cross-tool contract). The `-V`
//! Depth-matrix line's d0:-d3: tokens are the four STORAGE layers
//! (masked manifest, masked authors, FNV fingerprints, blake3 anchor)
//! — a different axis, established in `info::signature` and unchanged.
//! The two numbering systems are documented here so a reader never has
//! to guess which axis a `D2` refers to.
//!
//! # night-independent-9 — the zejtron family-law port
//!
//! The rows and the verdict now speak the sibling estate's exact
//! vocabulary (zejtron's night-hit-2 law): a row reads `pass`,
//! `unavailable` (the check cannot run here — named, never guessed,
//! never counted as a refusal), or `refused` (the check ran and
//! contradicted the claim, or the fail-closed law fired). The binary
//! FAIL vocabulary this surface carried before conflated "cannot run"
//! with "contradicted"; the family law keeps them apart so the verdict
//! never claims more than it proved. The verdict line names the first
//! refusing depth on the TAMPERED class, and the exit law is the
//! family's any-failed-depth contract: only AUTHENTIC exits 0 —
//! UNSIGNED and TAMPERED both exit 1 with the labeled error line
//! (usage errors keep this tree's exit 2), so a fleet script gating
//! "signature failure" reads the same code from every sibling. The
//! row's first three depths reuse `provenance_view()`'s single pass
//! (the invariant documented there — the report shows exactly the
//! bytes the integrity folds verify). D3, D4 and D5 are exclusive to
//! this command: D3 reads the whole image, D4 re-hashes the embedded
//! object, D5 reports the build-time commit-signature verdict, and
//! none of the three belongs on the `-V` path.
//!
//! # Honest limits of D3
//!
//! A self-hash cannot embed its own digest (the chicken-and-egg law of
//! hashing), so D3 is a FINGERPRINT, not a self-verifying seal: it is
//! the value to compare against a published release hash (or a
//! previously recorded local hash) to prove the exact image running.
//! `pass` means the image was read in full and hashed; the comparison
//! is the caller's. The docs and the report text below say this
//! plainly — no fake "verified against itself" claim anywhere.
//!
//! # D4 closes D3's gap for the one asset that matters most
//!
//! The chicken-and-egg law applies to the IMAGE, not to the assets it
//! carries: the tap object's digest CAN be embedded, because the build
//! stamps it over the staged object before the bytes are compiled in
//! (build/tapstamp.rs). D4 is therefore a true self-verify, not a
//! fingerprint: the binary re-hashes the object it carries and refuses
//! a post-build patch by name — the ring-0 asset is proven to be the
//! object the build staged (and on the registry lane, the object the
//! manifest pins).
//!
//! # D5 closes the channel gap the artifact's own bytes cannot
//!
//! D4 seals the object INSIDE the binary; D5 binds the binary to the
//! SOURCE CHANNEL it claims. The row reports the BUILD's own verified
//! verdict (not a runtime re-verification — the keyring is a build-time
//! fact), so a tree on an unsigned HEAD reads `refused` "no GPG
//! signature" and the ladder reads UNSIGNED (5/6) — a missing
//! provenance link, not a modification, exit 1 (night-dragon-fly-1,
//! the zelynic night-dragon-fly-4 shape) — and a tree whose HEAD is
//! signed by the pinned maintainer key reads AUTHENTIC 6/6, exit 0.
//! Both are the pristine truth for their build, and the report never
//! claims otherwise (the honesty law the tests pin). TAMPERED stays
//! reserved for the tampering classes: any integrity-depth refusal
//! (D0-D4), a foreign signer, or a failed cryptographic check — exit
//! 1, the family's any-failed-depth code (usage errors keep exit 2).
//! An AGPL fork built from its own (differently-signed or unsigned)
//! commits refuses D5 by name: that is the verdict working, not a
//! false positive — the fork is honestly not the maintainer's build,
//! and its own sig report says so under its own identity layers.

use std::io::Read;

use super::super::info::signature::provenance_view;
use crate::ebpf::attest::DepthStatus;

/// Verdict of the depth ladder.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub(crate) enum SigVerdict {
    /// Every depth that could run here passed (unavailable depths
    /// named in the verdict line, never counted as refusals).
    Authentic,
    /// The ONLY refusal is the D5 commit-signature depth in its
    /// `unsigned` state: a missing provenance link, not a modification
    /// (night-dragon-fly-1, the zelynic night-dragon-fly-4 shape).
    Unsigned,
    /// At least one depth refused for a tampering-class reason; the
    /// verdict names the first refusing depth.
    Tampered,
}

/// One rendered depth row: `D{n} <name>  {pass|unavailable|refused} — {detail}`.
struct DepthRow {
    name: &'static str,
    status: DepthStatus,
    detail: String,
}

/// The collected ladder — the data every renderer speaks (one pass,
/// no drift between the report, the verdict line, the error line and
/// the exit law; the zejtron SigMatrix shape). The field block's
/// display facts ride the SAME provenance pass the rows verified —
/// the single-pass invariant: whatever bytes the report shows are
/// exactly the bytes the integrity folds verified. pub(crate) for the
/// test seam's signature (the seam hands the ladder across the
/// module boundary; the fields stay reachable only inside).
pub(crate) struct SigLadder {
    rows: [DepthRow; 6],
    /// `(row id, row name, reason)` of the FIRST refused row — the
    /// TAMPERED verdict names it in the line and the error lane.
    refused_first: Option<(&'static str, &'static str, String)>,
    /// The unavailable row ids, in row order (named in the AUTHENTIC
    /// verdict line — a named absence, never tampering evidence).
    unavailable: Vec<&'static str>,
    /// How many of the six depths verified (`pass`).
    verified: usize,
    /// The holder identity the manifest materialized ("unknown" when
    /// the shape did not materialize — the honest absence).
    identity_display: String,
    /// The contact the authors layer carries, the bracket form
    /// stripped — empty renders absent, never guessed.
    contact: String,
    /// The runtime-recomputed anchor hex (the field block's `anchor`
    /// line and the D2 row's pass detail share one pass).
    anchor_hex: String,
    verdict: SigVerdict,
}

/// The transparency log's field line (night-netrunner-Z1), as a pure
/// function over the replay verdict so all three shapes are pinnable
/// without a log file at the root-owned path: absent (the honest
/// "attach has not run here"), tampered history (the break named by
/// line), and the intact chain with its head. Host state, not
/// artifact integrity — the field block carries it, never the
/// ladder.
fn attest_log_line(verdict: &crate::ebpf::attest::log::ChainVerdict) -> String {
    if verdict.records == 0 {
        format!("attest-log  absent — {}\n", verdict.reason)
    } else if !verdict.intact {
        format!(
            "attest-log  {} records, head b3:{} — TAMPERED HISTORY at line {}: {}\n",
            verdict.records,
            verdict.head,
            verdict.break_line.unwrap_or(0),
            verdict.reason
        )
    } else {
        format!(
            "attest-log  {} records, head b3:{} — {}\n",
            verdict.records, verdict.head, verdict.reason
        )
    }
}

/// blake3 over the running executable image, read in chunks (the
/// release artifact is megabytes; streaming keeps the allocation flat).
/// `Err` names the failure honestly (unreadable image, mid-read error)
/// and the row renders `unavailable` instead of guessing.
fn binary_self_hash() -> Result<String, String> {
    let path =
        std::env::current_exe().map_err(|e| format!("cannot locate the running image: {e}"))?;
    let mut file =
        std::fs::File::open(&path).map_err(|e| format!("cannot open {}: {e}", path.display()))?;
    let mut hasher = blake3::Hasher::new();
    let mut buf = [0u8; 64 * 1024];
    let mut total = 0usize;
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("read error on {}: {e}", path.display()))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total += n;
    }
    if total == 0 {
        return Err("image is empty".to_string());
    }
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for byte in digest.as_bytes() {
        hex.push_str(&format!("{byte:02x}"));
    }
    Ok(hex)
}

/// Collect the six depths from this running binary. One unmask pass
/// (inside the provenance view) feeds D0, D1 and D2; one image read
/// feeds D3; the build-time tap stamp and the embedded object feed D4;
/// the build-time commit-signature stamp feeds D5.
fn collect_ladder() -> SigLadder {
    let view = provenance_view();

    // D0: the manifest materialized and carries the identity shape.
    let identity = view
        .manifest
        .split_once("Official Build by ")
        .map(|(_, tail)| tail.to_string())
        .unwrap_or_default();

    // D5: the commit-signature binding (night-netrunner-Z1). The
    // stamp is the build's own verified verdict over the claimed
    // commit; the policy (pinned fingerprint, honest sentences for
    // every state) lives in ebpf/attest/ — the same module the
    // loader's attestation record binds through, one policy for the
    // row that reports and the lane that loads. The stamp's STATE
    // name rides beside the verdict pair: the unsigned class needs
    // the state, not the sentence (night-dragon-fly-1).
    let sig_stamp = crate::info::build::vcs_commit_sig();
    let (d5_status, d5_detail) =
        crate::ebpf::attest::commit_signature_verdict(sig_stamp, crate::info::build::build_hash());
    let sig_state = crate::ebpf::attest::commit_signature_state(sig_stamp);

    // night-ux-orion-3 (completing the night-ux-orion-2 form): the
    // manifest itself no longer carries the claim year, so the holder
    // renders year-free verbatim — a year belongs to the front of the
    // Copyright line, never as a suffix after the identity. A tampered
    // manifest renders whatever it materializes: the honest evidence
    // stays visible.
    let identity_clean = identity.clone();

    // D3: the running image's own blake3 fingerprint — a PASS is the
    // honest "read in full and hashed"; an Err is the named
    // unavailability (never a refusal: an unreadable image contradicts
    // nothing).
    let self_hash = binary_self_hash();

    // D4: the embedded tap object against the build-time stamp
    // (night-depth-hardening-Z1 D2) — the verification now covers the
    // bytes that execute at ring 0, not only the identity claim.
    let tap_object = crate::info::signature::tap_object_digest_check();

    let rows = [
        DepthRow {
            name: "runtime-identity",
            status: if identity.is_empty() {
                DepthStatus::Refused
            } else {
                DepthStatus::Pass
            },
            // night-depth-infra-1: a D0 refusal renders a NAMED reason,
            // never an empty detail — an empty one leaves the row line
            // ending in a trailing space after the em-dash.
            detail: if identity.is_empty() {
                "the manifest no longer carries the identity shape - tampered".to_string()
            } else {
                identity_clean.clone()
            },
        },
        DepthRow {
            name: "embedded-marker",
            status: if view.binding_ok {
                DepthStatus::Pass
            } else {
                DepthStatus::Refused
            },
            detail: if view.binding_ok {
                "the masked authors layer binds to the manifest identity".to_string()
            } else {
                "the authors layer does not bind to the manifest identity - incoherent rebrand"
                    .to_string()
            },
        },
        DepthRow {
            name: "anchor-integrity",
            status: if view.anchor_ok {
                DepthStatus::Pass
            } else {
                DepthStatus::Refused
            },
            // Two refusal arms, both named (the zejtron shape): an
            // intact fingerprint fold over a broken anchor is the
            // anchor's own break; a broken fold indicts the masked
            // layers themselves.
            detail: if view.anchor_ok {
                format!("b3:{} recomputes from the masked payload", view.anchor_hex)
            } else if view.fingerprints_ok {
                "the masked payload does not recompute the anchor - tampered or fake build"
                    .to_string()
            } else {
                "the fingerprint fold disagrees with the compile-time digests - the masked \
                 layers are tampered"
                    .to_string()
            },
        },
        DepthRow {
            name: "binary-self-hash",
            status: match &self_hash {
                Ok(_) => DepthStatus::Pass,
                Err(_) => DepthStatus::Unavailable,
            },
            detail: match &self_hash {
                Ok(hex) => format!("b3:{hex}"),
                Err(e) => format!("unavailable: {e}"),
            },
        },
        DepthRow {
            // night-depth-hardening-Z1 D2: the embedded tap object
            // re-hashes to the build-time stamp - the ring-0 asset
            // joins the self-verification circle, and a post-build
            // patch of the object is refused by name (both digests in
            // the detail, the exit code hard non-zero below).
            name: "tap-object",
            status: tap_object.0,
            detail: tap_object.1,
        },
        DepthRow {
            // night-netrunner-Z1: the commit-signature binding. The
            // row reports the BUILD's own verified verdict over the
            // claimed commit — an unsigned HEAD honestly refuses here
            // (the chain stops at an unbound commit), a HEAD signed by
            // the pinned maintainer key reads pass, and a foreign
            // signer is named by fingerprint (the MITM shape).
            name: "commit-signature",
            status: d5_status,
            detail: d5_detail,
        },
    ];

    let refused_first = rows.iter().find_map(|row| {
        (row.status == DepthStatus::Refused)
            .then_some(row.name)
            .map(|name| (row_depth_id(name), name, row.detail.clone()))
    });
    let unavailable = rows
        .iter()
        .filter(|row| row.status == DepthStatus::Unavailable)
        .map(|row| row_depth_id(row.name))
        .collect::<Vec<_>>();
    let verified = rows
        .iter()
        .filter(|row| row.status == DepthStatus::Pass)
        .count();

    // night-dragon-fly-1: the verdict splits the unsigned class out of
    // TAMPERED — an unsigned commit is a missing provenance link, not
    // a modification (the zelynic night-dragon-fly-4 shape; a pristine
    // local build without GPG read "SIGNATURE: TAMPERED" for a plain
    // no-GPG commit). UNSIGNED fires only when the commit-signature
    // depth is the ONE refusal and the stamp state says `unsigned`;
    // any integrity-depth refusal, a foreign key, or a failed
    // cryptographic check stays TAMPERED — those are tampering-class,
    // not absent-provenance-class. An unavailable row is a named
    // absence, never tampering evidence (night-independent-9).
    let refusal_count = rows
        .iter()
        .filter(|row| row.status == DepthStatus::Refused)
        .count();
    let d5_refused = rows[5].status == DepthStatus::Refused;
    let verdict = if refusal_count == 0 {
        SigVerdict::Authentic
    } else if refusal_count == 1 && d5_refused && sig_state == "unsigned" {
        SigVerdict::Unsigned
    } else {
        SigVerdict::Tampered
    };

    SigLadder {
        rows,
        refused_first,
        unavailable,
        verified,
        identity_display: if identity.is_empty() {
            "unknown".to_string()
        } else {
            identity_clean.clone()
        },
        contact: view
            .authors
            .split_once('<')
            .and_then(|(_, tail)| tail.strip_suffix('>'))
            .unwrap_or_default()
            .to_string(),
        anchor_hex: view.anchor_hex.clone(),
        verdict,
    }
}

/// The row's depth id from its name (D0..D5 by position contract —
/// the names are unique and row-ordered).
fn row_depth_id(name: &str) -> &'static str {
    match name {
        "runtime-identity" => "D0",
        "embedded-marker" => "D1",
        "anchor-integrity" => "D2",
        "binary-self-hash" => "D3",
        "tap-object" => "D4",
        _ => "D5",
    }
}

impl SigLadder {
    /// The verdict line's body: AUTHENTIC with the verified count
    /// (naming the unavailable depths when a lane cannot run here),
    /// UNSIGNED for the lone-unsigned-D5 shape, or TAMPERED naming
    /// the first refusing depth and its reason (the zejtron shapes).
    fn verdict_text(&self) -> String {
        match self.verdict {
            SigVerdict::Authentic => {
                let mut line = format!("SIGNATURE: AUTHENTIC ({}/6 depths verified", self.verified);
                if !self.unavailable.is_empty() {
                    line.push_str(&format!(
                        "; {} unavailable on this host",
                        self.unavailable.join(", ")
                    ));
                }
                line.push(')');
                line
            }
            SigVerdict::Unsigned => {
                format!("SIGNATURE: UNSIGNED ({}/6 depths verified)", self.verified)
            }
            SigVerdict::Tampered => match &self.refused_first {
                Some((id, name, reason)) => {
                    format!("SIGNATURE: TAMPERED ({id} {name} — {reason})")
                }
                None => "SIGNATURE: TAMPERED (no depth named - report the shape)".to_owned(),
            },
        }
    }

    /// The error lane's body (the zejtron run() match): the unsigned
    /// class names the missing link; the tamper class names the first
    /// refusing depth and its reason. Both ride the labeled error
    /// lane before the exit — the verdict IS the error surface.
    fn error_line(&self) -> String {
        match self.verdict {
            SigVerdict::Authentic => "SIGNATURE: AUTHENTIC reached the error surface".to_owned(),
            SigVerdict::Unsigned => format!(
                "SIGNATURE: UNSIGNED ({}/6 depths verified) - a missing provenance link, \
                 not a modification; releases still bind to signed commits/tags",
                self.verified
            ),
            SigVerdict::Tampered => match &self.refused_first {
                Some((id, _, reason)) => format!("SIGNATURE: TAMPERED ({id}: {reason})"),
                None => "SIGNATURE: TAMPERED (no depth named - report the shape)".to_owned(),
            },
        }
    }
}

/// Run the six-depth ladder and render the full report block.
///
/// The text is stable by contract (tests pin its shape, like the `-V`
/// report): the purple banner header, six depth rows, an identity
/// field block, then the verdict. Exit code is the dispatcher's job
/// (`print_sig_report` exits 1 on both non-authentic classes — the
/// family's any-failed-depth contract), so the report itself stays
/// side-effect free.
fn render_report(ladder: &SigLadder) -> String {
    let mut text = String::new();
    text.push_str(&crate::output::section("zylaxion signature — depth matrix"));
    text.push('\n');
    // The family's row frame (the zejtron byte shape): the depth id
    // and name pad to column 21, the status word follows, then the
    // em-dash and the detail — `D5 commit-signature  refused — ...`.
    for (i, row) in ladder.rows.iter().enumerate() {
        text.push_str(&format!("{:<21}", format!("D{i} {}", row.name)));
        text.push_str(&format!("{} — {}\n", row.status.word(), row.detail));
    }
    text.push('\n');
    // night-ux-orion-2: the field block carries the holder (the year-
    // free claim above) and the contact line extracted from the
    // materialized authors layer's bracketed address. The extraction
    // fails soft and honestly: a tampered authors layer renders
    // "unknown" or omits the contact line, and the depth rows above
    // already name the failure. The address exists at rest only as
    // masked u64 words (night-remake-1), so the artifact's strings(1)
    // sweep still finds no claim to strip. Every fact here rode the
    // SAME provenance pass the rows verified (the single-pass
    // invariant — no second unmask in the render path).
    text.push_str(&format!("identity    {}\n", ladder.identity_display));
    if !ladder.contact.is_empty() {
        text.push_str(&format!("contact     {}\n", ladder.contact));
    }
    text.push_str(&format!(
        "fingerprint fp={:016x} (fnv1a64, dual-layer)\n",
        super::super::info::signature::manifest_fingerprint()
    ));
    text.push_str(&format!("anchor      b3:{}\n", ladder.anchor_hex));
    let commit = crate::info::build::build_hash();
    if commit == "unknown" {
        text.push_str("commit      unknown\n");
    } else {
        text.push_str(&format!("commit      {commit}\n"));
    }
    text.push_str(&format!(
        "build-time  {}\n",
        crate::info::build::build_time()
    ));
    // night-netrunner-Z1: the transparency log's replay verdict —
    // HOST state, not artifact integrity, so it rides the field
    // block instead of the ladder (an absent log is the honest
    // "attach has not run on this host", never a failed depth; a
    // BROKEN chain is named by line — someone edited the history).
    let chain = crate::ebpf::attest::log::verify_chain(std::path::Path::new(
        crate::ebpf::attest::log::ATTEST_LOG_PATH,
    ));
    text.push_str(&attest_log_line(&chain));
    text.push('\n');
    text.push_str(&format!("verdict: {}\n", ladder.verdict_text()));
    // night-dragon-fly-1: the unsigned class carries its own note —
    // the verdict names the missing link honestly, and the self-hash
    // note below stays the closing line for every verdict.
    if ladder.verdict == SigVerdict::Unsigned {
        text.push_str(
            "note: an unsigned commit is a missing provenance link, not a\n\
             modification — every integrity depth above verifies; releases\n\
             still bind to signed commits/tags.\n",
        );
    }
    // The tail carries NO trailing newline (night-sig-tail-1): the
    // terminator is print_stdout_line's to own, the same convention
    // the -V report rides — sig_report's text ending in '\n' made the
    // printer add a second one, and the report closed with two blank
    // lines where -V closes with none.
    text.push_str("note: the self-hash is a fingerprint to compare against a\n");
    text.push_str("published release hash; it cannot embed its own digest.");

    text
}

/// The stable test seam: the report text and the verdict, rendered
/// from one collected ladder — the printer and the seam share the
/// same pass (the printer collects, the seam renders), so the seam
/// never re-collects and the printer never orphans it.
#[must_use]
pub(crate) fn sig_report(ladder: &SigLadder) -> (String, SigVerdict) {
    (render_report(ladder), ladder.verdict)
}

/// Print the report and gate the exit code on the verdict (scripts
/// and release lanes read the code, not the prose): only AUTHENTIC
/// exits 0 — UNSIGNED and TAMPERED both exit 1 as a runtime failure
/// with the labeled error line (night-independent-9, the zejtron
/// night-hit-2 family law; usage errors keep this tree's exit 2, so
/// a fleet script reads "signature failure" as 1 from every
/// sibling).
pub(crate) fn print_sig_report() {
    let ladder = collect_ladder();
    let (text, verdict) = sig_report(&ladder);
    crate::output::print_stdout_line(&text);
    if verdict != SigVerdict::Authentic {
        // Flush the report before the hard exit: the verdict IS the
        // error surface, and a swallowed buffer would hide it.
        use std::io::Write;
        let _ = std::io::stdout().flush();
        crate::output::error(ladder.error_line());
        std::process::exit(1);
    }
}

/// The `zylaxion sig` verb: render the depth-matrix report and exit
/// 1 on any non-authentic class (unsigned or tampered), so scripts
/// and release lanes gate on the class, not the prose.
pub fn cmd_sig() {
    print_sig_report();
}

#[cfg(test)]
#[path = "../../test/commands/sig_tests.rs"]
mod tests;
