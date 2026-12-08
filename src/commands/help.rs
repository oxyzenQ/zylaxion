// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

//! The single help authority for `zylaxion -h` / `--help`
//! (night-improve-15, the zelynic NIGHT-improve-3 single-tier lineage:
//! clap's auto help and its `help` subcommand are disabled — this
//! curated reference is the only help surface, and subcommand-level
//! `--help` is an unknown-argument error, never a second help wall).
//!
//! The integration-pin discipline is the zelynic one: every subcommand
//! the CLI exposes must appear in the reference, and the group
//! headings must hold, so adding a command or reshuffling a group
//! without updating this module fails the suite (the tests below).
//!
//! Tier law (the zelynic help contract, one palette — see
//! [`crate::cli::styles`] and BRANDING.md): the banner and every
//! section heading ride brand purple bold; every command synopsis and
//! every flag spelling rides calm grey (grammar, not content); every
//! runnable example rides status green (the "this is what you type"
//! tier); prose stays default. Under a pipe or `NO_COLOR` everything
//! degrades to byte-exact plain text (the stdout capability gate).
//! The Pro mode section (night-improve-25, the zelynic
//! NIGHT-improve-45 lineage) extends the same law to the hidden
//! estate: one computed description column, flag spellings grey,
//! environment rows default prose (an environment variable is not a
//! flag), examples green.

use crate::cli::{ABOUT, LICENSE_LINE};
use crate::output::{BRAND_OPEN, GREY_OPEN, OK_OPEN, RESET};

/// Greedy word-wrap at `width` columns (night-hunter-2): the banner's
/// subtitle IS the Cargo.toml description, wrapped at render time —
/// the prose cannot drift from the registry-facing description because
/// there is no second copy of it anywhere in the tree.
fn wrap_prose(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        if !current.is_empty() && current.chars().count() + 1 + word.chars().count() > width {
            lines.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

/// Render the end-to-end reference: usage, examples, commands grouped
/// by role, the global options, the Pro mode estate (short aliases,
/// the environment law, the hidden verb), and the no-subcommand
/// contract.
///
/// Pure function of the color decision so tests can pin the plain
/// text byte-for-byte ([`print_reference`] computes the gate from the
/// real stdout capability).
pub(crate) fn render_reference(color: bool) -> String {
    let mut out = String::new();
    let mut push = |line: String| {
        out.push_str(&line);
        out.push('\n');
    };

    // One span painter so a tier can never drift per line.
    fn span(open: &str, text: &str, on: bool) -> String {
        if on {
            format!("{open}{text}{RESET}")
        } else {
            text.to_string()
        }
    }
    let brand = |t: &str| span(BRAND_OPEN, t, color);
    let grey = |t: &str| span(GREY_OPEN, t, color);
    let ok = |t: &str| span(OK_OPEN, t, color);

    push(brand(
        "━━━ zylaxion — keyboard sound, decided in the kernel, synthesized in pure math ━━━",
    ));
    push(String::new());
    // night-hunter-2: the subtitle is the Cargo.toml description,
    // word-wrapped — the drift pin in the test tree holds it against
    // any hand-edited second copy.
    for line in wrap_prose(ABOUT, 72) {
        push(line);
    }
    push(String::new());

    // The masterclass usage block (the zelynic help lineage): every
    // reference opens with the one usage line and three runnable
    // examples, so the quick-start lives above the full command tour.
    // The grammar mirrors clap's own error footer byte for byte
    // (night-dragon-perch-1): one usage grammar on every surface,
    // never a curated second spelling.
    push(brand("Usage:"));
    push(String::new());
    push(grey("  zylaxion [OPTIONS] [COMMAND]"));
    push(String::new());
    push(brand("Examples:"));
    push(String::new());
    push("  # hear it right now (the compiled default preset)".into());
    push(ok("  zylaxion on"));
    push("  # the deep read appends the kernel-side typing telemetry".into());
    push(ok("  zylaxion status --verbose"));
    push("  # the first stop when audio is silent".into());
    push(ok("  zylaxion doctor"));
    push(String::new());

    push(brand("Run:"));
    push(String::new());
    push(grey("  sudo zylaxion attach"));
    push("      Plant the kernel-side tap + pinned control plane (once per boot).".into());
    push("      The ONE privileged surface; every other verb stays unprivileged.".into());
    push(ok("      sudo zylaxion attach"));
    push(String::new());
    push(grey("  zylaxion on [--preset <NAME>]"));
    push("      Turn the sound on — spawns the stateless player, no daemon.".into());
    push("      # hear it right now".into());
    push(ok("      zylaxion on"));
    push("      # a specific preset from the compiled registry".into());
    push(ok("      zylaxion on --preset cherryMX"));
    push(String::new());
    push(grey("  zylaxion preset --switch <NAME>"));
    push("      Switch the acoustic preset live while playing.".into());
    push(ok("      zylaxion preset --switch topre"));
    push(String::new());
    push(grey("  zylaxion volume --percent <0-200>"));
    push(
        "      Retune the master volume live (100 = the compiled default; 200 = the \
         safety cap; --force-this overrides up to 10000)."
            .into(),
    );
    push(ok("      zylaxion volume --percent 60"));
    push(String::new());
    push(grey("  zylaxion off"));
    push("      Turn the sound off — the player self-exits, zero processes remain.".into());
    push(ok("      zylaxion off"));
    push(String::new());
    push(grey("  sudo zylaxion detach"));
    push("      Unpin everything — nothing of zylaxion remains in the kernel.".into());
    push(String::new());
    push(grey("  zylaxion status [--verbose]"));
    push("      The one-screen truth: kernel verdict, tap residency, player state.".into());
    push("      # the deep read appends the kernel-side typing telemetry".into());
    push(ok("      zylaxion status --verbose"));
    push(String::new());

    push(brand("Diagnostics:"));
    push(String::new());
    push(grey("  zylaxion doctor"));
    push("      System health report: build facts, kernel/eBPF verdict, audio.".into());
    push("      # the first stop when audio is silent".into());
    push(ok("      zylaxion doctor"));
    push(String::new());

    push(brand("Discover:"));
    push(String::new());
    push(grey("  zylaxion list-presets"));
    push("      List the acoustic presets compiled into this binary.".into());
    push(String::new());
    push(grey("  zylaxion list-backends"));
    push("      List available audio backends.".into());
    push(String::new());
    push(grey("  zylaxion sig"));
    push("      Provenance depth-matrix report: the embedded masked".into());
    push("      signature, verified layer by layer (exit 2 on tamper,".into());
    push("      1 on an unsigned commit).".into());
    push(String::new());

    push(brand("Global options:"));
    push(String::new());
    for (spelling, desc) in [
        (
            "-V, --version",
            "Print complete version and build information",
        ),
        (
            "    --check-update",
            "Check the latest upstream GitHub release",
        ),
        ("-h, --help", "Print this reference"),
    ] {
        let pad = 19usize.saturating_sub(spelling.len()).max(1);
        push(format!("  {}{}{}", grey(spelling), " ".repeat(pad), desc));
    }
    push(String::new());

    // night-improve-25 (the zelynic NIGHT-improve-45 lineage): the
    // Pro mode estate — every hidden and advanced spelling documented
    // COMPLETELY on the one reference surface, grouped by the lane
    // that owns it. Geometry (the hunt-35 law, adapted): ONE
    // description column across every group and its continuations,
    // COMPUTED from the estate's longest spelling so it cannot drift
    // per row. Tier law: flag spellings and the verb synopsis ride
    // grey (grammar); the environment rows ride default prose — an
    // environment variable is not a flag (the hunt-39 boundary);
    // runnable examples ride green, and every example spelling is new
    // to the surface (the no-duplicate law — the Run section owns the
    // long spellings, Pro mode owns the short ones).
    let aliases: &[(&str, &str)] = &[
        (
            "-s, --switch <NAME>",
            "preset's live switch, the short spelling",
        ),
        (
            "-p, --percent <0-200>",
            "volume's live retune, the short spelling",
        ),
        ("-v, --verbose", "status's deep read, the short spelling"),
    ];
    let environment: &[(&str, &str)] = &[
        (
            "ZYLAXION_PRESET=<name>",
            "the preset `zylaxion on` starts from when set\n— it overrides the stored slot; the CLI flag\nwins over both",
        ),
        (
            "ZYLAXION_VOLUME=<gain>",
            "the persistent output gain, linear — 5.5 laptop\nspeakers, 1.5 headphones; a different scale\nthan the percent lane: gain 5.5 = percent 100\n(the compiled default), the 10.0 cap ≈ percent\n182; no force escape lives on the env lane",
        ),
        ("NO_COLOR=1", "plain bytes on every surface, always"),
        (
            "RUST_LOG=<filter>",
            "the log lane: info on attach, warn on the\nplayer and the rest; the detached player\nwrites no terminal bytes — run _play in\nthe foreground for its log",
        ),
    ];
    let hidden_verbs: &[(&str, &str)] = &[(
        "zylaxion _play",
        "the internal stateless player behind the\non verb; it owns no options of its own —\nrun it in the foreground for the full\nerror when it dies at startup",
    )];
    // night-hunter-2: the volume verb's escape flag was taught only in
    // the Run section's prose — the Pro mode estate documents it as a
    // first-class row so the advanced vocabulary is complete.
    let advanced_flags: &[(&str, &str)] = &[(
        "--force-this",
        "volume's 200% safety-cap override, up to the 10000 force ceiling",
    )];
    let pro_col = aliases
        .iter()
        .chain(environment)
        .chain(advanced_flags)
        .chain(hidden_verbs)
        .map(|(spelling, _)| spelling.len())
        .max()
        .unwrap_or(0)
        + 2;
    // A plain fn over `push` (the span precedent — no closure
    // captures, so the section's direct pushes interleave freely).
    fn pro_row(
        push: &mut dyn FnMut(String),
        pro_col: usize,
        painted: &str,
        spelling: &str,
        desc: &str,
    ) {
        let pad = pro_col.saturating_sub(spelling.len()).max(1);
        let mut lines = desc.split('\n');
        let first = lines.next().unwrap_or("");
        push(format!("    {painted}{}{}", " ".repeat(pad), first));
        let cont = " ".repeat(4 + pro_col);
        for line in lines {
            push(format!("{cont}{line}"));
        }
    }
    push(brand("Pro mode:"));
    push(String::new());
    push("  The hidden and advanced vocabulary, complete — grouped by".into());
    push("  the lane that owns it.".into());
    push(String::new());
    push("  Short aliases:".into());
    push(String::new());
    for (spelling, desc) in aliases {
        pro_row(&mut push, pro_col, &grey(spelling), spelling, desc);
    }
    push(String::new());
    push("      # the short spellings in action".into());
    push(ok("      zylaxion preset -s topre"));
    push(ok("      zylaxion volume -p 60"));
    push(ok("      zylaxion status -v"));
    push(String::new());
    push("  Advanced options:".into());
    push(String::new());
    for (spelling, desc) in advanced_flags {
        pro_row(&mut push, pro_col, &grey(spelling), spelling, desc);
    }
    push(String::new());
    push("      # the forced loudness, stated in writing".into());
    push(ok("      zylaxion volume -p 250 --force-this"));
    push(String::new());
    push("  Environment (the no-config law):".into());
    push(String::new());
    for (spelling, desc) in environment {
        pro_row(&mut push, pro_col, spelling, spelling, desc);
    }
    push(String::new());
    push("      # the headphones gain, every start".into());
    push(ok("      ZYLAXION_VOLUME=1.5 zylaxion on"));
    push(String::new());
    push("  The hidden verb:".into());
    push(String::new());
    for (spelling, desc) in hidden_verbs {
        pro_row(&mut push, pro_col, &grey(spelling), spelling, desc);
    }
    push(String::new());
    push("Without a subcommand: a quick status overview.".into());
    push(String::new());
    // night-arc-gems.3: the reference names BOTH license doors — the
    // stale single-door line here was the exact rot the shared const
    // exists to prevent; it rides `cli::LICENSE_LINE` now, no second
    // copy in the tree.
    push(format!(
        "{LICENSE_LINE} | https://github.com/oxyzenQ-systems/zylaxion"
    ));
    out
}

/// Print the reference broken-pipe-safe (`zylaxion -h | head` must
/// truncate, never panic).
pub(crate) fn print_reference() {
    let text = render_reference(crate::output::stdout_color_enabled());
    for line in text.lines() {
        crate::output::print_stdout_line(line);
    }
}

#[cfg(test)]
#[path = "../../test/commands/help_tests.rs"]
mod tests;
