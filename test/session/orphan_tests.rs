// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR Commercial

// orphan_tests.rs — the orphaned-player lifecycle pins (night-improve-27):
// the exact cmdline matcher, the detach-side identity gate
// (night-total-lts-1), the escalation decision table, and the
// live stub reap (the cfg(not(miri)) integration leg).

use super::*;

// The two live-process tests share one mutex (both are cfg(not(miri))
// — they touch the real process namespace — so the lock carries the
// same gate; Miri would otherwise warn it never used): the stub test plants a
// real matching process in the shared /proc namespace, and the
// clean-host test asserts the scan finds nothing — under the test
// harness's parallel threads the stub would be exactly what the clean
// scan finds. Serialized, the two legs are deterministic (the
// ENV_LOCK precedent in preset_tests).
#[cfg(not(miri))]
static LIVE_PROCESS_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The exact match: a binary path followed by the player verb,
/// NUL-terminated the way /proc renders it. A synthetic path — the
/// matcher is pure, and current_exe's readlink is a Miri-isolated
/// operation this test does not need.
#[test]
fn the_exact_player_cmdline_matches() {
    let exe = std::path::Path::new("/usr/bin/zylaxion");
    let mut raw = exe.as_os_str().as_bytes().to_vec();
    raw.push(0);
    raw.extend_from_slice(b"_play");
    raw.push(0);
    assert!(cmdline_matches_player(&raw, exe.as_os_str()));
}

/// Near miss: a different binary path never matches.
#[test]
fn a_different_binary_path_never_matches() {
    let mut raw = b"/usr/bin/other-binary\0_play\0".to_vec();
    assert!(!cmdline_matches_player(
        &raw,
        std::path::Path::new("/usr/bin/zylaxion").as_os_str()
    ));
    raw = b"/usr/bin/zylaxionX\0_play\0".to_vec();
    assert!(!cmdline_matches_player(
        &raw,
        std::path::Path::new("/usr/bin/zylaxion").as_os_str()
    ));
}

/// Near miss: a different argument never matches (a plain `zylaxion
/// attach`, a `zylaxion _playx`, a subshell) — and extra arguments
/// never match either.
#[test]
fn near_miss_arguments_never_match() {
    let exe = std::path::Path::new("/usr/bin/zylaxion");
    for raw in [
        &b"/usr/bin/zylaxion\0attach\0"[..],
        b"/usr/bin/zylaxion\0_playx\0".as_slice(),
        b"/usr/bin/zylaxion\0_play\0extra\0".as_slice(),
        b"/usr/bin/zylaxion\0-c\0sh -c _play\0".as_slice(),
        b"".as_slice(),
        b"\0\0".as_slice(),
    ] {
        assert!(
            !cmdline_matches_player(raw, exe.as_os_str()),
            "near miss must not match: {raw:?}"
        );
    }
}

/// night-depth-hardening-4's manual NUL-scan equivalence pins: the
/// flat walk must yield the SAME verdicts the split-and-filter
/// iterator yielded on the shapes where the two could drift — a
/// missing trailing NUL (the last token still ends), empty tokens
/// between real ones (skipped, not counted), a third real token
/// after skipped empties (still a refusal), and an empty head before
/// the path token (one real token, never a match).
#[test]
fn the_matcher_walks_untampered_nul_shapes_like_split() {
    let exe = std::path::Path::new("/usr/bin/zylaxion");
    // No trailing NUL: the trailing segment is still the verb token.
    let mut raw = exe.as_os_str().as_bytes().to_vec();
    raw.push(0);
    raw.extend_from_slice(b"_play");
    assert!(cmdline_matches_player(&raw, exe.as_os_str()));
    // Empty tokens between the real ones are skipped, not counted.
    assert!(cmdline_matches_player(
        b"/usr/bin/zylaxion\0\0_play\0",
        exe.as_os_str()
    ));
    // A third real token after skipped empties is still a refusal.
    assert!(!cmdline_matches_player(
        b"/usr/bin/zylaxion\0\0_play\0\0extra\0",
        exe.as_os_str()
    ));
    // A lone token plus an empty head: single-token, never a match.
    assert!(!cmdline_matches_player(
        b"\0/usr/bin/zylaxion\0",
        exe.as_os_str()
    ));
}

/// The detach-side identity gate (night-total-lts-1): the exact
/// player shape passes; unreadable cmdlines, foreign processes, wrong
/// verbs, extra arguments, and a failed current_exe are all refusals
/// — the root reaper only ever signals a provably-ours player.
#[test]
fn the_map_pid_gate_admits_only_the_player_shape() {
    let exe = std::path::Path::new("/usr/bin/zylaxion");
    let mut player = exe.as_os_str().as_bytes().to_vec();
    player.push(0);
    player.extend_from_slice(b"_play");
    player.push(0);
    // The honest shape passes.
    assert!(pid_is_our_player(Some(&player), Some(exe.as_os_str())));
    // A foreign process's cmdline is refused — the root-mediated
    // SIGKILL-by-map-data attack this gate closes.
    assert!(!pid_is_our_player(
        Some(b"/sbin/init\0".as_slice()),
        Some(exe.as_os_str())
    ));
    // A player from a different install path is refused — the cleared
    // gate remains its stop signal.
    assert!(!pid_is_our_player(
        Some(b"/home/u/target/debug/zylaxion\0_play\0".as_slice()),
        Some(exe.as_os_str())
    ));
    // Near misses of every class the matcher rejects.
    for raw in [
        &b"/usr/bin/zylaxion\0attach\0"[..],
        b"/usr/bin/zylaxion\0_play\0extra\0".as_slice(),
        b"".as_slice(),
    ] {
        assert!(
            !pid_is_our_player(Some(raw), Some(exe.as_os_str())),
            "near miss must not pass the gate: {raw:?}"
        );
    }
    // Unverifiable candidates are refusals by construction: no
    // cmdline (dead between the liveness probe and the read, zombie,
    // kernel thread), a failed current_exe, both.
    assert!(!pid_is_our_player(None, Some(exe.as_os_str())));
    assert!(!pid_is_our_player(Some(&player), None));
    assert!(!pid_is_our_player(None::<&[u8]>, None));
}

/// The escalation decision table, walked as the runtime walks it.
#[test]
fn the_escalation_ladder_is_the_decision_table() {
    use LadderStep::*;
    // Stage 0 (the gate is cleared): alive and inside the budget —
    // observe; past the budget — SIGTERM.
    assert_eq!(ladder_next(0, true, false), Observe);
    assert_eq!(ladder_next(0, true, true), SendTerm);
    // Stage 1: alive inside the budget — observe; past it — SIGKILL.
    assert_eq!(ladder_next(1, true, false), Observe);
    assert_eq!(ladder_next(1, true, true), SendKill);
    // Stage 2: alive past the budget — survived; nothing else exists.
    assert_eq!(ladder_next(2, true, false), Observe);
    assert_eq!(ladder_next(2, true, true), ConcludeSurvived);
    // A dead pid concludes from every stage, signal or gate.
    for stage in 0..=2 {
        assert_eq!(ladder_next(stage, false, false), ConcludeGone);
        assert_eq!(ladder_next(stage, false, true), ConcludeGone);
    }
}

// ── night-hardening-2: the exhaustive ladder table ────────────────────

/// The ladder over its WHOLE stage domain. The runtime only produces
/// stages 0..=2, but the table's contract for any later stage is
/// pinned too — a dead pid is always ConcludeGone, an alive pid
/// inside the budget is always Observe, and an alive pid past the
/// budget escalates exactly once per stage and then concludes
/// survived. Totality plus monotonicity over all 1024 cells: no
/// input the reaper can ever construct is left unspecified.
#[test]
fn the_ladder_is_total_over_the_whole_stage_domain() {
    use LadderStep::*;
    for stage in 0..=255u8 {
        for alive in [false, true] {
            for budget in [false, true] {
                let expected = if !alive {
                    ConcludeGone
                } else if !budget {
                    Observe
                } else if stage == 0 {
                    SendTerm
                } else if stage == 1 {
                    SendKill
                } else {
                    ConcludeSurvived
                };
                assert_eq!(
                    ladder_next(stage, alive, budget),
                    expected,
                    "ladder({stage}, {alive}, {budget}) drifted"
                );
            }
        }
    }
}

/// The live reap leg: a stub process whose cmdline is exactly this
/// binary + `_play` (grep blocking on stdin, with argv[0] rewritten to
/// the test binary's path) is found by the scan and terminated by the
/// sweep.
#[cfg(not(miri))]
#[test]
fn the_sweep_finds_and_terminates_a_stubbed_player() {
    use std::os::unix::process::CommandExt as _;
    use std::process::{Command, Stdio};

    let _guard = LIVE_PROCESS_LOCK.lock().expect("live-process lock");
    let exe = std::env::current_exe().expect("test binary path");
    // The stub: argv = [the test binary's path, "_play"] — the exact
    // player shape. arg0 rewrites argv[0]; grep with a pattern and no
    // file operand blocks on stdin forever. No shell, no exec -a (a
    // POSIX sh has no argv[0] rewrite — this is a bashism).
    let mut stub = Command::new("grep")
        .arg0(exe.as_os_str())
        .arg("_play")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("stub spawn");
    let stub_pid = stub.id() as i32;

    // The scan must find it (retry a few poll steps for the exec to
    // replace the shell image).
    let mut found = false;
    for _ in 0..20 {
        if scan_orphans(exe.as_os_str(), nix::unistd::getpid().as_raw()).contains(&stub_pid) {
            found = true;
            break;
        }
        std::thread::sleep(SETTLE_STEP);
    }
    assert!(found, "the scan must find the stubbed player");

    // The reap must terminate it inside the escalation ladder.
    let (outcome, steps) = reap_player(stub_pid);
    for step in &steps {
        println!("{step}");
    }
    assert_eq!(outcome, ReapOutcome::Gone { term_used: true });
    let _ = stub.wait(); // the SIGTERMed grep's exit code is its own business
}

/// night-depth-hardening-gems-1: the per-signal identity
/// re-verification. A live pid whose cmdline is NOT the player shape
/// (a plain `sleep`, the shape a recycled pid number would carry)
/// reaches the SendTerm deadline — and the gate must REFUSE the
/// signal: the escalation ends with [`ReapOutcome::Refused`], the
/// process is still alive (nothing was aimed at it), and the caller's
/// only honest move is the withheld-signal note. This is the
/// pid-recycle leg of the root-mediated-kill threat: the original
/// night-total-lts-1 gate proves identity once, the re-verification
/// proves it again at the instant each signal would fly.
#[cfg(not(miri))]
#[test]
fn a_foreign_pid_reaches_the_ladder_and_is_refused_not_signaled() {
    use std::process::{Command, Stdio};

    let _guard = LIVE_PROCESS_LOCK.lock().expect("live-process lock");
    let mut foreign = Command::new("sleep")
        .arg("30")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("foreign stub spawn");
    let foreign_pid = foreign.id() as i32;

    let (outcome, steps) = reap_player(foreign_pid);
    for step in &steps {
        println!("{step}");
    }
    assert_eq!(outcome, ReapOutcome::Refused);
    // The signal was withheld: the foreign process is still alive to
    // prove it (then reaped by us — the test cleans up its own stub).
    assert!(
        foreign.try_wait().expect("try_wait").is_none(),
        "a refused pid must survive the refused escalation"
    );
    let _ = foreign.kill();
    let _ = foreign.wait();
}

/// night-depth-hardening-gems-1: the non-positive guard on the
/// liveness probe. The pid reaching the probe is map data in the
/// detach and wake paths (writable by the pin-owning user), and
/// `kill` reads a negative argument as a PROCESS GROUP target — so a
/// planted u32 wrapping through i32 would turn the probe into a
/// group probe. Zero and every negative value are dead by definition,
/// before any syscall.
#[test]
fn a_non_positive_pid_is_never_alive() {
    assert!(!pid_alive(0));
    assert!(!pid_alive(-1));
    assert!(!pid_alive(-42));
    assert!(!pid_alive(i32::MIN));
}

/// A scan against an empty match set is an Ok — the idempotent shape
/// the attach/`on` surfaces rely on from any state.
#[cfg(not(miri))]
#[test]
fn a_clean_host_scans_empty_and_reaps_nothing() {
    let _guard = LIVE_PROCESS_LOCK.lock().expect("live-process lock");
    // This test binary's own argv is the test harness's, not the
    // player shape, and the stub test is serialized behind the lock,
    // so the scan finds nothing.
    assert!(
        scan_orphans(
            std::env::current_exe()
                .expect("test binary path")
                .as_os_str(),
            nix::unistd::getpid().as_raw(),
        )
        .is_empty()
    );
}
