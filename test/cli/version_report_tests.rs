// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

// version_report_tests.rs — the cli/mod.rs test pins, relocated from the inline module (night-improve-18,
// the zelynic Pattern C test tree: every *.rs test file lives
// under the crate's test/ directory, wired via #[path]).
// The module position is unchanged, so super::* still resolves.

use super::*;

/// Test-local minimal strip for the only escape shapes this crate
/// emits: ESC ... m spans. The header pin rides the de-spanned text so
/// the equality holds on both sides of the color gate.
fn strip_brand_spans(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut in_span = false;
    for ch in line.chars() {
        if ch == '\x1b' {
            in_span = true;
        } else if in_span {
            if ch == 'm' {
                in_span = false;
            }
        } else {
            out.push(ch);
        }
    }
    out
}

/// night-improve-13 contract: the version report carries every
/// documented line exactly once, in the zelynic reference order —
/// Build, then Build-time directly after it, then the Signature, then
/// the Depth-matrix (night-signature-advanced-1), then Copyright,
/// License, Source. The Copyright and License lines are the
/// masterclass literals (night-ux-orion-2): no colon after the
/// Copyright word, the dual-license OR expression on the License line.
#[test]
fn version_report_carries_the_zelynic_line_contract() {
    let body = version_body();
    for line in [
        "Signature: Pure eBPF builtin — Official Build by rezky_nightky (oxyzenQ)",
        "Depth-matrix: fp=",
        "layers=d0:masked-words,d1:masked-words,d2:dual-fingerprint,d3:blake3-anchor",
        "Copyright (c) 2025-2026 rezky_nightky (oxyzenQ)",
        "License: AGPL-3.0-only OR Commercial",
        "Source: https://github.com/oxyzenQ-systems/zylaxion",
    ] {
        let count = body.lines().filter(|l| l.contains(line)).count();
        assert_eq!(count, 1, "line must appear exactly once: {line}");
    }
    // Ordering: Build-time sits directly after the Build line, the
    // Signature directly after Build-time (the zelynic reference
    // shape), the Depth-matrix directly after the Signature
    // (night-signature-advanced-1), Copyright directly after that.
    let lines: Vec<&str> = body.lines().collect();
    let build_idx = lines
        .iter()
        .position(|l| l.starts_with("Build: "))
        .expect("Build: line present");
    assert!(
        lines[build_idx + 1].starts_with("Build-time: "),
        "Build-time must directly follow Build: {lines:?}"
    );
    assert!(
        lines[build_idx + 2].starts_with("Signature: "),
        "Signature must directly follow Build-time: {lines:?}"
    );
    assert!(
        lines[build_idx + 3].starts_with("Depth-matrix: "),
        "Depth-matrix must directly follow Signature: {lines:?}"
    );
    assert!(
        lines[build_idx + 4].starts_with("Copyright (c) "),
        "Copyright must directly follow Depth-matrix: {lines:?}"
    );
}

/// night-ux-orion-2: the license line exists as ONE contiguous
/// literal (LICENSE_LINE) — the release lane greps exactly those
/// bytes out of `strings` on shipped artifacts, so the literal is
/// pinned verbatim here and a drift (a split format! capture, a
/// dropped door) fails in the unit run, not on a release day.
#[test]
fn license_line_is_the_contiguous_bytes_the_release_probe_greps() {
    assert_eq!(LICENSE_LINE, "License: AGPL-3.0-only OR Commercial");
}

/// night-ux-orion-2: the copyright line is the owner's masterclass
/// form — ONE contiguous literal, no colon after the Copyright word
/// (the Linux kernel / Rust compiler convention), the year range
/// 2025-2026, the holder the manifest names. Pinned verbatim so a
/// drift (a reintroduced colon, a year drop) fails in the unit run.
#[test]
fn copyright_line_is_the_masterclass_form() {
    assert_eq!(
        COPYRIGHT_LINE,
        "Copyright (c) 2025-2026 rezky_nightky (oxyzenQ)"
    );
    assert!(
        !COPYRIGHT_LINE.starts_with("Copyright:"),
        "the masterclass form carries no colon after the Copyright word"
    );
}

/// night-signature-advanced-1: the Signature line materializes the
/// masked manifest verbatim — the full manifest as ONE contiguous
/// line (never a join artifact), the Depth-matrix line carries the
/// verified status and the layers token, and the license bytes stay
/// contiguous for the release probe. The identity no longer exists in
/// the artifact at rest (the strings-invisibility pin lives in
/// test/info/signature_tests.rs); the release verification legs grep
/// the materialized `-V` output instead of the artifact bytes.
#[test]
fn signature_surface_materializes_the_masked_layers() {
    let body = version_body();
    assert!(
        body.contains("Signature: Pure eBPF builtin — Official Build by rezky_nightky (oxyzenQ)"),
        "the materialized manifest renders after the Signature: prefix"
    );
    assert!(
        !body.contains(" (oxyzenQ) 2026"),
        "night-ux-orion-3: no claim year suffix anywhere on the -V body"
    );
    assert!(
        body.contains(" status=verified "),
        "the pristine body reports verified"
    );
    assert!(
        body.contains(
            "layers=d0:masked-words,d1:masked-words,d2:dual-fingerprint,d3:blake3-anchor"
        ),
        "the layers token describes the masked + anchored scheme"
    );
    // night-dragon-fly-1 (the zelynic night-dragon-fly-4 shape): the
    // line names its own coverage — the runtime depths live on `sig`
    // — and the hint appends AFTER the layers token so fingerprint
    // parsers splitting on layers= stay byte-stable.
    assert!(
        body.contains(" (runtime depths; d4/d5 ride zylaxion sig)"),
        "the Depth-matrix line carries the runtime-depths hint:\n{body}"
    );
    assert!(
        body.contains("License: AGPL-3.0-only OR Commercial"),
        "the release probe's license bytes stay contiguous (both doors, one line)"
    );
}

/// night-dragon-maintenance-T1: the estate-parity law (the zelynic
/// version_report_body_is_plain_estate_parity shape) — the -V body
/// rides the DEFAULT terminal color by construction: the payload
/// carries no ANSI escape bytes, ever. The color law lives at the
/// print site, never in the payload: print_version_report wraps the
/// header lines in brand purple and — the night-signature-advanced-1
/// exception — the Depth-matrix line in status green, only on a
/// color-capable stdout; piped output stays byte-identical plain.
#[test]
fn version_report_body_is_plain_estate_parity() {
    let (_header, body) = version_report_payload();
    assert!(
        !body.contains('\x1b'),
        "the -V payload must print plain — color wraps are the print \
         site's decision, never the payload's"
    );
}

/// The header payload is exactly the two brand lines — name+version,
/// then the tagline — and each line carries at most ONE brand span
/// (the single-line law: a multi-line span paints every line after
/// the first with it). The equality rides the DE-SPANNED text: the
/// gate is environment law (night-dragon-maintenance-T1, the red-Miri
/// incident — Miri's isatty answer is nightly-dependent), so the
/// spans are stripped before the plain-shape comparison and pinned
/// separately: zero under a captured harness, exactly the one
/// open/reset pair under a TTY probe, never anything else.
#[test]
fn version_report_header_is_two_single_brand_lines() {
    let (header, _body) = version_report_payload();
    let mut lines = header.lines();
    let first = lines.next().expect("the name+version line");
    let second = lines.next().expect("the tagline line");
    assert!(lines.next().is_none(), "the header is exactly two lines");
    for line in [first, second] {
        let spans = line.matches('\x1b').count();
        assert!(
            spans == 0 || spans == 2,
            "one brand span per line, never a multi-line span: {line:?}"
        );
    }
    assert_eq!(
        strip_brand_spans(first),
        format!("zylaxion: v{}", crate::info::build::VERSION)
    );
    assert_eq!(strip_brand_spans(second), ABOUT);
}

/// The Build-time stamp carries the Hinnant ISO 8601 shape
/// `YYYY-MM-DD HH:MMZ` (night-pro-1, the estate-wide format; or the
/// documented "unknown" fallback) — never an empty string or a
/// foreign format.
#[test]
fn build_time_stamp_shape_is_iso8601_yyyy_mm_dd_hh_mm_z() {
    let line = version_body()
        .lines()
        .find(|l| l.starts_with("Build-time: "))
        .expect("Build-time line present")
        .trim_start_matches("Build-time: ")
        .to_string();
    if line == "unknown" {
        return; // degraded path, documented
    }
    assert!(line.ends_with('Z'), "shape: {line}");
    let body = line.trim_end_matches('Z');
    let (date, time) = body.split_once(' ').expect("YYYY-MM-DD HH:MM split");
    let parts: Vec<&str> = date.split('-').collect();
    assert_eq!(parts.len(), 3, "YYYY-MM-DD shape: {date}");
    assert_eq!(parts[0].len(), 4, "YYYY shape: {date}");
    assert_eq!(parts[1].len(), 2, "MM shape: {date}");
    assert_eq!(parts[2].len(), 2, "DD shape: {date}");
    assert_eq!(time.matches(':').count(), 1, "HH:MM shape: {time}");
}

/// The clap surface and the intercepted surface share ONE body —
/// both carry the Build facts, so the two paths can never disagree
/// about provenance.
#[test]
fn long_version_embeds_the_shared_body() {
    let body = version_body();
    for line in body.lines() {
        assert!(
            long_version().contains(line),
            "clap surface must embed the shared body line: {line}"
        );
    }
}
