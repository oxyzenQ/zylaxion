// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

//! The build-script modules' dormant-test fix (night-zen-lts-Z-3).
//!
//! `build.rs` pulls `build/*.rs` in through `#[path]` modules — and
//! cargo never runs test targets for a build script, so every
//! `#[cfg(test)]` tree under `build/` was dead weight: compiled by
//! nobody, run by nobody. This integration target compiles the SAME
//! files as one closed crate root — their `crate::` references
//! resolve among themselves and nowhere else (the Z-3 audit verified
//! the closure: ebpf -> prebuilt/tapstamp/blake3, prebuilt ->
//! ebpf/blake3, tapstamp -> prebuilt/blake3, stamp and blake3 pure
//! std) — so `cargo test` finally executes them on every push, the
//! same files, not copies.

// The runtime arms of these modules are exercised by every real
// build (the build script's main calls them); this target exists to
// wake their test trees, so the never-called entry points read as
// dead code to the linter here. One allow, one reason, at the root.
#![allow(dead_code)]

#[path = "../build/blake3.rs"]
mod blake3;

#[path = "../build/ebpf.rs"]
mod ebpf;

#[path = "../build/prebuilt.rs"]
mod prebuilt;

#[path = "../build/stamp.rs"]
mod stamp;

#[path = "../build/tapstamp.rs"]
mod tapstamp;
