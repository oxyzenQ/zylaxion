// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

//! CLI definitions: argument parsing, version output, flag wiring.
//!
//! The version report (night-improve-13) follows the zelynic reference
//! contract: brand header (`zylaxion: v<ver>` + the one-line tagline,
//! each line its own brand-purple wrap on a TTY), then the plain
//! build-facts body — `Build:`, `Build-time:`, `Signature:`,
//! `Depth-matrix:`, `Copyright`, `License:`, `Source:`. The build
//! facts come from [`crate::info::build`] (the Hinnant clock stamps
//! them, no time crate) and the Signature/Depth-matrix identity lines
//! materialize from [`crate::info::signature`], the masked provenance
//! depth matrix (night-signature-advanced-1); the Copyright and
//! License lines are the masterclass literals [`COPYRIGHT_LINE`] and
//! [`LICENSE_LINE`] (night-ux-orion-2). Two
//! surfaces share ONE body so they cannot drift:
//! `-V` / `--version` intercepted in `main.rs` renders the brand header
//! in purple on a TTY via [`print_version_report`], and clap's own
//! version rendering (every other path) carries the same lines through
//! [`long_version`].
//!
//! The help surface is the zelynic single-tier law (night-improve-15):
//! clap's auto help and its `help` subcommand are disabled — the only
//! help surface is the curated reference in [`crate::commands::help`],
//! dispatched from the [`Cli::help`] field. Subcommand-level `--help`
//! is an unknown-argument error, never a second help wall.
//!
//! Fatal parse errors render through [`ux`] (night-improve-19, the
//! zelynic UX bridge lineage): brand-styled, one canonical footer,
//! the case-insensitive typo rescue behind clap's own engine.

use clap::{Parser, Subcommand};
use std::sync::OnceLock;

pub mod styles;
pub mod suggestion;
pub mod ux;

/// The one-line tagline under the version header — the Cargo.toml
/// `description` itself, pulled through the compile-time environment
/// (night-hunter-2, the zelynic family contract: `about =
/// env!("CARGO_PKG_DESCRIPTION")`). One string, two consumers — the
/// version report and the help banner — and neither can drift from
/// the registry-facing description a `cargo search` shows.
pub(crate) const ABOUT: &str = env!("CARGO_PKG_DESCRIPTION");

/// The `License:` line as ONE contiguous literal (night-ux-orion-2,
/// the masterclass disclosure). Release lanes verify artifacts WITHOUT
/// executing them by grepping `strings` output, so a line the
/// pipeline greps must never ride a format! inline capture — the
/// template would keep the prefix and the bare id would land
/// elsewhere in rodata. This const IS the whole line, so the bytes
/// stay contiguous by construction. The dual-license SPDX OR
/// expression names both doors in the same bytes: AGPL-3.0-only, or
/// the Commercial License for closed-source use — the exact string
/// the manifest's license field and every file header carry.
/// night-arc-gems.3: the help reference prints this same const (the
/// reference is a human surface, never pipeline-grepped, so it may
/// format! the line with its URL tail — but the license bytes
/// themselves stay single-sourced here; no second copy can drift).
pub(crate) const LICENSE_LINE: &str = "License: AGPL-3.0-only OR Commercial";

/// The `Copyright` line as ONE contiguous literal (night-ux-orion-2,
/// the owner's masterclass form): no colon after the Copyright word
/// (the Linux kernel and Rust compiler convention — the universal
/// shape every auditor recognizes), the year range naming the first
/// and the current year of the holder's claim, and the holder the
/// Signature manifest names. One place to update: the trailing year
/// moves when a release lands in a new calendar year (2025-2027 for a
/// 2027 release) and freezes the day the claim changes hands — the
/// range never loses its first year. The owner's name rides plain
/// here by the sibling's precedent: every source header already
/// carries it, and the masking law (night-signature-advanced-1)
/// protects the Signature manifest's claim wording, not the owner
/// credit.
const COPYRIGHT_LINE: &str = "Copyright (c) 2025-2026 rezky_nightky (oxyzenQ)";

/// The plain-text body of the version report (everything after the
/// brand header). Separated from [`long_version`] /
/// [`print_version_report`] so tests can assert the full line set
/// without capturing output.
///
/// `Build-time:` is stamped by `build.rs` via Howard Hinnant's
/// civil_from_days algorithm — `YYYY-MM-DD HH:MMZ` (ISO 8601, UTC;
/// night-pro-1, the estate-wide format) — so no time
/// crate is needed anywhere in the dependency tree (night-improve-13).
///
/// The `Signature:` line and the `Depth-matrix:` line come from
/// [`crate::info::signature`] — the masked provenance depth matrix
/// (night-signature-advanced-1). The ownership claim does NOT exist
/// as plaintext in the binary: it rides masked u64 words and
/// materializes at runtime, so a thief's `strings(1)`/`rg` sweep over
/// the artifact finds nothing to strip. The line label `Signature:`
/// stays a static prefix so scripts keep their grep handle
/// (`zylaxion -V | grep Signature`); the release verification legs
/// grep the materialized `-V` output, not the artifact bytes (see
/// release.yml). The `Copyright` and `License:` lines are the
/// masterclass literals above (night-ux-orion-2).
fn version_body() -> String {
    let provenance = crate::info::signature::provenance_view();
    format!(
        "Build: {} ({})\n\
         Build-time: {}\n\
         Signature: {}\n\
         {}\n\
         {COPYRIGHT_LINE}\n\
         {LICENSE_LINE}\n\
         Source: https://github.com/oxyzenQ-systems/zylaxion",
        crate::info::build::build_label(),
        crate::info::build::build_hash(),
        crate::info::build::build_time(),
        provenance.manifest,
        provenance.depth_line,
    )
}

/// The full multi-line version string clap renders for its own version
/// path (e.g. a `--verbose -V` fallthrough): the brand header plus the
/// shared body. Plain text — clap paints it through its own engine.
///
/// Built lazily at first access because clap's `version` attribute wants
/// a `&'static str` (clap's `Str` type optimizes for static strings and
/// does not take an owned `String` here), while the body needs runtime
/// `format!`.
static LONG_VERSION_CELL: OnceLock<String> = OnceLock::new();

fn long_version() -> &'static str {
    LONG_VERSION_CELL
        .get_or_init(|| {
            format!(
                "zylaxion: v{}\n{}\n{}",
                crate::info::build::VERSION,
                ABOUT,
                version_body()
            )
        })
        .as_str()
}

/// Print the full version report for `-V` / `--version`.
///
/// zelynic masterclass layout: brand header (name + version, then the
/// one-line tagline), followed by the plain build-facts body. Each
/// header line carries its OWN brand-purple `#A855F7` regular-weight
/// wrap on a TTY — the single-line law ([`crate::output::brand`]; the
/// former one-wrap-around-two-lines shape painted both lines with one
/// span and rode the bold section-banner weight). The one body-line
/// exception (night-signature-advanced-1): the `Depth-matrix:` line
/// rides the status-green tier on a color-capable stdout — it is the
/// affirmative verdict of the embedded provenance, not a build fact.
/// When piped (non-TTY) everything is plain text so ANSI codes never
/// leak into scripts or log files. The remaining body stays on plain
/// lines so it is easy to grep from scripts
/// (`zylaxion -V | grep Build-time`, `| grep Signature`).
pub fn print_version_report() {
    let (header, body) = version_report_payload();
    crate::output::print_stdout_line(&header);
    for line in body.lines() {
        if line.starts_with("Depth-matrix: ") {
            crate::output::print_stdout_line(&crate::output::ok_line(line));
        } else {
            crate::output::print_stdout_line(line);
        }
    }
}

/// The `-V` payload in its two terminal shapes, separated so the color
/// law is testable without capturing stdout (the zelynic precedent):
/// the brand-wrapped header lines and the PLAIN build-facts body. Each
/// header line carries its own brand wrap — the single-line law — and
/// the body carries no color wrap by construction, so the
/// estate-parity law (default terminal color below the description)
/// cannot regress at the print site.
fn version_report_payload() -> (String, String) {
    (
        format!(
            "{}\n{}",
            crate::output::brand(&format!("zylaxion: v{}", crate::info::build::VERSION)),
            crate::output::brand(ABOUT),
        ),
        version_body(),
    )
}

#[cfg(test)]
#[path = "../../test/cli/version_report_tests.rs"]
mod tests;
/// zylaxion — real-time mechanical keyboard acoustic synthesizer for Linux.
///
/// The `styles` attribute wires the brand palette (purple headings,
/// grey grammar tier for every flag spelling and command synopsis) into
/// every surface clap renders — see `cli_styles` for the contract.
/// The help flag is disabled here and redeclared as the [`Cli::help`]
/// field below: one curated reference, the zelynic single-tier law.
#[derive(Parser)]
#[command(
    name = "zylaxion",
    version = long_version(),
    about = ABOUT,
    long_about = None,
    disable_help_flag = true,
    disable_help_subcommand = true,
    styles = crate::cli::styles::styles()
)]
pub struct Cli {
    /// Print the end-to-end reference (commands, examples, flags)
    ///
    /// Single-tier help surface (night-improve-15): the former clap
    /// auto-help and its `help` subcommand are disabled; this field is
    /// the only help surface, intercepted in `main` to print the
    /// curated reference from `commands::help`. At subcommand level
    /// (`zylaxion on --help`) there is no help flag at all — clap
    /// answers unknown-argument with a suggestion, exit 2.
    #[arg(short = 'h', long = "help", global = false)]
    pub help: bool,

    /// Check the latest upstream GitHub release
    ///
    /// Network surface (night-improve-16): the check shells out to
    /// curl, so it must never ride root privileges — `update::
    /// run_check_update` refuses euid 0 with a "do not use sudo" tip
    /// before any network I/O happens. Top-level only: under a
    /// subcommand this spelling is an unknown-argument error, which is
    /// the honest reading of `zylaxion on --check-update`.
    #[arg(long = "check-update", global = false)]
    pub check_update: bool,

    /// Without a subcommand: print the quick overview (kernel
    /// verdict, tap residency, active posture, audio device) — a
    /// static print-once render; the deep read is `status --verbose`.
    /// With a subcommand: run that subcommand. (v10.2.0+ — user
    /// feedback; night-improve-24: the `--live` refresh loop is
    /// deleted — live output was the wrong shape for a status
    /// surface).
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Turn the keyboard sound on (spawns the stateless player).
    ///
    /// Requires the tap attached (`sudo zylaxion attach`, once per
    /// boot). The preset resolves from this flag, the ZYLAXION_PRESET
    /// environment variable, then the compiled default (night-improve-22,
    /// the no-config law).
    On {
        /// Select the acoustic preset by name (from the compiled
        /// registry). If omitted, the ZYLAXION_PRESET environment
        /// variable is used, then the compiled default.
        #[arg(long)]
        preset: Option<String>,
    },

    /// Turn the keyboard sound off — the player self-exits, zero
    /// processes remain (the tap stays attached; `detach` removes it).
    Off,

    /// Switch the acoustic preset live (one map write against the
    /// pinned control plane).
    Preset {
        /// The preset name to switch to (see `zylaxion list-presets`).
        /// night-improve-24: renamed from `--name` — the verb switches,
        /// the flag should say so.
        #[arg(long, short)]
        switch: String,
    },

    /// Set the master volume as a percent of the compiled default
    /// (100 = the laptop-speaker-tuned 5.5x gain).
    Volume {
        /// Volume percent, 0 (silence) to 200 (the night-improve-27
        /// safety cap). Above 200 the session gate refuses — values
        /// that loud can damage speakers — unless `--force-this`
        /// rides along, which lifts the ceiling to 10000 (the force
        /// cap; anything past it is refused outright).
        #[arg(long, short)]
        percent: u32,
        /// Override the 200% safety cap, up to the 10000 force
        /// ceiling (night-improve-27). Above 10000 nothing passes.
        #[arg(long)]
        force_this: bool,
    },

    /// Show the one-screen truth: kernel verdict, tap residency,
    /// player state, active posture — the master status report
    /// (night-improve-24: the former `stats` verb merged in; the
    /// deep read is `--verbose`).
    Status {
        /// Also print the kernel-side typing telemetry — the per-key
        /// counters the tap accumulated since attach, at zero
        /// userspace cost (the merged `stats` surface). Static by
        /// design: prints once and exits, never a live refresh.
        #[arg(short, long)]
        verbose: bool,
    },

    /// Print system health diagnostic
    Doctor,

    /// Render the provenance depth-matrix report
    /// (night-signature-advanced-1): the four verification depths over
    /// the masked signature layers — runtime identity, layer binding,
    /// the blake3 anchor recompute, and the running image's own
    /// self-hash fingerprint. Exit 2 when any depth fails, so release
    /// lanes and scripts can gate on the verdict.
    Sig,

    /// Load and pin the eBPF tap (the kernel-side control plane).
    /// Run under sudo — the one privileged surface; the pins are handed
    /// to your user afterwards (night-improve-23).
    Attach,

    /// Unpin everything — after this, nothing of zylaxion remains in
    /// the kernel (night-improve-23).
    Detach,

    /// The internal stateless player (night-improve-23). Hidden: users
    /// start sound with `on`; this verb is the process `on` execs. It
    /// reads every byte of state from the pinned maps and stops itself
    /// when the control map clears the enabled flag.
    ///
    /// The explicit `name = "_play"` is load-bearing (night-improve-25,
    /// the hunt find under the Pro mode work): clap derives `play` from
    /// the bare variant, but every call site spells the verb with the
    /// underscore — sound/lifecycle.rs spawns `.arg("_play")`, its
    /// startup-error
    /// strings teach `zylaxion _play`, and player.rs names it the same.
    /// Before the pin the spawn was a verb clap rejects ("unrecognized
    /// subcommand '_play'"), so `zylaxion on` could never start the
    /// player — masked until now because the broken attach path sat
    /// upstream of the spawn. The underscore prefix is the internal-verb
    /// convention; the parse pin in test/cli/ux_tests.rs holds it shut.
    #[command(hide = true, name = "_play")]
    Play,

    /// List available acoustic presets from the compiled registry
    /// (night-improve-22: no config file — the registry is the source).
    ListPresets,

    /// List available audio backends
    ListBackends,
}
